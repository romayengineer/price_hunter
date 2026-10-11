//! Ensures a PocketBase server is reachable before the store connects,
//! auto-starting one in the background when it is down.
//!
//! Ownership rule: a server that was already running (started manually or
//! owned by a live sibling run) is left alone; a server this process starts
//! is killed when the returned [`OwnedPb`] guard is dropped at exit. A
//! `pb.pid` owner file next to the browser lock records `(server_pid,
//! owner_pid)` so a server orphaned by a hard kill is reaped on the next
//! run instead of being mistaken for a manual one.
//!
//! One reason to change: how the binary reaches a live PocketBase (health
//! check, spawn flags, ownership lifetime). Command orchestration stays in
//! [`crate::commands`]; dispatch in [`crate::run`].

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use price_hunter_config::Config;

/// Set to a non-empty value to disable auto-start: `connect` then fails
/// fast when PocketBase is down instead of spawning it.
const NO_AUTO_PB_ENV: &str = "PRICE_HUNTER_NO_AUTO_PB";
/// Overrides the migrations dir passed to `pocketbase serve`.
const MIGRATIONS_DIR_ENV: &str = "POCKETBASE_MIGRATIONS_DIR";
/// Overrides where the auto-started server's stdout/stderr are appended.
const LOG_FILE_ENV: &str = "POCKETBASE_LOG_FILE";
/// Default `--http` listen address when the configured URL carries no port.
const DEFAULT_HTTP: &str = "127.0.0.1:8090";
/// How long to wait for a freshly spawned server to answer the health check.
const START_TIMEOUT: Duration = Duration::from_secs(20);
/// How long to wait for a reaped stale server to release the port.
const REAP_TIMEOUT: Duration = Duration::from_secs(5);

/// Lifetime handle for the PocketBase server [`ensure_running`] found or
/// started. [`OwnedPb::Owned`] kills its child on drop; [`OwnedPb::External`]
/// does nothing, leaving a pre-existing server running.
pub enum OwnedPb {
    /// Server spawned by this process: killed (TERM, then KILL) on drop and
    /// its owner file removed.
    Owned(OwnedServer),
    /// Server was already running before this process: left alone on drop.
    External,
}

/// The child handle plus the owner file contents of an auto-started server.
pub struct OwnedServer {
    child: Child,
    owner_path: PathBuf,
    owner_content: String,
}

impl Drop for OwnedPb {
    fn drop(&mut self) {
        if let OwnedPb::Owned(server) = self {
            let _ = server.child.kill();
            let _ = server.child.wait();
            // Only remove the file if it still records us: a newer run may
            // have reaped our orphan and taken over ownership already.
            if std::fs::read_to_string(&server.owner_path)
                .is_ok_and(|contents| contents == server.owner_content)
            {
                let _ = std::fs::remove_file(&server.owner_path);
            }
        }
    }
}

/// Returns a live PocketBase server for `config`: the running one when the
/// health check passes, otherwise a freshly spawned background server.
///
/// Prints one line when it starts a server (pid + log path). Errors fail
/// fast with the manual-start command when auto-start is disabled, the
/// `pocketbase` binary is missing, or the server never becomes healthy.
pub fn ensure_running(config: &Config) -> Result<OwnedPb> {
    let base_url = config.pocketbase.url.clone();
    if env_set(NO_AUTO_PB_ENV) {
        if health(&base_url) {
            return Ok(OwnedPb::External);
        }
        anyhow::bail!(
            "PocketBase is not running at {base_url} (auto-start disabled via {NO_AUTO_PB_ENV}) — start it with: bash pocketbase/scripts/run_pocketbase.sh"
        );
    }
    if health(&base_url) {
        if reap_stale_owner() {
            // We just reaped a server orphaned by a dead owner. If the port
            // goes quiet it was ours — start fresh. If something still
            // answers, a manual server owns the port now — leave it alone.
            if wait_unhealthy(&base_url, REAP_TIMEOUT) {
                return start_owned(&base_url);
            }
        }
        return Ok(OwnedPb::External);
    }
    clear_owner_file();
    start_owned(&base_url)
}

/// Whether `name` holds a non-empty value in the environment.
fn env_set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

/// Whether PocketBase answers at `base_url`. Any HTTP response (including
/// an error status) counts as up; only transport failures count as down.
fn health(base_url: &str) -> bool {
    let url = format!("{}/api/health", base_url.trim_end_matches('/'));
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(1))
        .timeout_read(Duration::from_secs(1))
        .build();
    match agent.get(&url).call() {
        Ok(_) => true,
        Err(ureq::Error::Status(..)) => true,
        Err(_) => false,
    }
}

/// Keeps polling until `base_url` stops answering or `timeout` elapses.
/// Returns whether the port went quiet.
fn wait_unhealthy(base_url: &str, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if !health(base_url) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    !health(base_url)
}

/// Location of the owner file. Honors `$XDG_CONFIG_HOME` like the browser
/// lock, otherwise `~/.config/price_hunter/pb.pid`.
fn owner_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".config"));
    base.join("price_hunter").join("pb.pid")
}

/// Parses `(server_pid, owner_pid)` from the owner file.
fn read_owner(path: &Path) -> Option<(u32, u32)> {
    let contents = std::fs::read_to_string(path).ok()?;
    let mut parts = contents.split_whitespace();
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// Removes a leftover owner file (server already known to be down).
fn clear_owner_file() {
    let _ = std::fs::remove_file(owner_path());
}

/// Reaps a server orphaned by a dead owner (hard kill / Ctrl+C): kills it
/// and removes the owner file. Returns whether anything was reaped, i.e.
/// the caller should start a fresh server (or confirm the port went quiet).
///
/// A live owner (or ourselves) means a sibling run is in charge — leave it
/// alone. The `pocketbase` identity check guards against killing an
/// unrelated process that reused the PID.
fn reap_stale_owner() -> bool {
    let path = owner_path();
    let Some((server_pid, owner_pid)) = read_owner(&path) else {
        return false;
    };
    if owner_pid == std::process::id() || process_alive(owner_pid) {
        return false;
    }
    if process_alive(server_pid) && is_pocketbase(server_pid) {
        kill(server_pid, "TERM");
        let deadline = Instant::now() + REAP_TIMEOUT;
        while process_alive(server_pid) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
        }
        if process_alive(server_pid) {
            kill(server_pid, "KILL");
        }
    }
    let _ = std::fs::remove_file(&path);
    true
}

/// Whether a process with `pid` currently exists (Unix `kill -0`).
fn process_alive(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Whether the process with `pid` is a `pocketbase` server (guards against
/// killing an unrelated process that reused the PID).
fn is_pocketbase(pid: u32) -> bool {
    Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .is_some_and(|comm| comm == "pocketbase" || comm.contains("pocketbase"))
}

/// Sends `signal` ("TERM"/"KILL") to `pid`. Best-effort: failures ignored.
fn kill(pid: u32, signal: &str) {
    let _ = Command::new("kill")
        .args([format!("-{signal}"), pid.to_string()])
        .stderr(Stdio::null())
        .status();
}

/// Whether the `pocketbase` binary runs (`--version` exits 0).
fn pocketbase_installed() -> bool {
    Command::new("pocketbase")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// PocketBase data dir: `$POCKETBASE_DATA_DIR`, else the shared dir outside
/// the repo (mirrors `run_pocketbase.sh`).
fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("POCKETBASE_DATA_DIR").filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    let home = dirs::home_dir()
        .context("could not resolve home directory for PocketBase data dir (set POCKETBASE_DATA_DIR)")?;
    Ok(home.join(".local/share/price_hunter/pb_data"))
}

/// Migrations dir for `pocketbase serve --migrationsDir`: explicit env
/// override, else `pocketbase/migrations` found by walking up from the
/// current directory (works when run from the workspace checkout).
fn migrations_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os(MIGRATIONS_DIR_ENV).filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    let cwd = std::env::current_dir().context("could not read current directory")?;
    find_migrations(&cwd).with_context(|| {
        format!(
            "could not locate pocketbase/migrations above {} — run from the workspace checkout, set {MIGRATIONS_DIR_ENV}, or start PocketBase manually: bash pocketbase/scripts/run_pocketbase.sh",
            cwd.display()
        )
    })
}

/// Searches `anchor` and its ancestors for `pocketbase/migrations`.
fn find_migrations(anchor: &Path) -> Option<PathBuf> {
    anchor
        .ancestors()
        .map(|dir| dir.join("pocketbase/migrations"))
        .find(|dir| dir.is_dir())
}

/// `--http` listen address derived from the configured base URL, so a custom
/// `POCKETBASE_URL` port is honored instead of PocketBase's default 8090.
fn listen_addr(base_url: &str) -> String {
    let authority = base_url
        .split("://")
        .nth(1)
        .unwrap_or(base_url)
        .split('/')
        .next()
        .unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or("");
    if authority.is_empty() {
        return DEFAULT_HTTP.to_string();
    }
    if let Some(rest) = authority.strip_prefix('[')
        && let Some(end) = rest.find(']')
    {
        let host = &rest[..end];
        let port = rest[end + 1..].strip_prefix(':').unwrap_or("8090");
        return format!("[{host}]:{port}");
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => {
            let host = if host.is_empty() { "127.0.0.1" } else { host };
            format!("{host}:{port}")
        }
        _ => format!("{authority}:8090"),
    }
}

/// Spawns `pocketbase serve` in the background (stdio to the log file),
/// waits until the health check passes, and returns the owning guard.
fn start_owned(base_url: &str) -> Result<OwnedPb> {
    if !pocketbase_installed() {
        anyhow::bail!(
            "PocketBase is not running at {base_url} and `pocketbase` was not found — install it with `brew install pocketbase` (or run bash pocketbase/scripts/setup_pocketbase.sh once), then retry"
        );
    }
    let data_dir = data_dir()?;
    std::fs::create_dir_all(&data_dir)
        .with_context(|| format!("could not create {}", data_dir.display()))?;
    let migrations = migrations_dir()?;
    let addr = listen_addr(base_url);
    let log_path = std::env::var_os(LOG_FILE_ENV)
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| data_dir.join("pb.log"));
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .with_context(|| format!("could not open log {}", log_path.display()))?;
    let stdout = log
        .try_clone()
        .with_context(|| format!("could not duplicate log {}", log_path.display()))?;
    let mut child = Command::new("pocketbase")
        .args([
            "serve",
            "--dir",
            &data_dir.to_string_lossy(),
            "--migrationsDir",
            &migrations.to_string_lossy(),
            "--http",
            &addr,
        ])
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(log)
        .spawn()
        .context("could not launch `pocketbase serve`")?;
    let server_pid = child.id();
    let path = owner_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("could not create {}", parent.display()))?;
    }
    let owner_content = format!("{server_pid} {}\n", std::process::id());
    std::fs::write(&path, &owner_content)
        .with_context(|| format!("could not write owner file {}", path.display()))?;
    let deadline = Instant::now() + START_TIMEOUT;
    while Instant::now() < deadline {
        if health(base_url) {
            println!(
                "PocketBase was not running — started it (pid {server_pid}, log {}); it will stop when price_hunter exits.",
                log_path.display()
            );
            return Ok(OwnedPb::Owned(OwnedServer {
                child,
                owner_path: path,
                owner_content,
            }));
        }
        match child.try_wait().context("could not poll `pocketbase serve`")? {
            Some(status) => {
                let _ = std::fs::remove_file(&path);
                anyhow::bail!(
                    "`pocketbase serve` exited with {status} before becoming healthy — see {}",
                    log_path.display()
                );
            }
            None => std::thread::sleep(Duration::from_millis(200)),
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_file(&path);
    anyhow::bail!(
        "PocketBase did not become healthy at {base_url} within {}s — see {} or start it manually: bash pocketbase/scripts/run_pocketbase.sh",
        START_TIMEOUT.as_secs(),
        log_path.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listen_addr_uses_default_port_when_absent() {
        assert_eq!(listen_addr("http://127.0.0.1:8090"), "127.0.0.1:8090");
        assert_eq!(listen_addr("http://localhost"), "localhost:8090");
        assert_eq!(
            listen_addr("http://127.0.0.1:8090/"),
            "127.0.0.1:8090"
        );
    }

    #[test]
    fn listen_addr_honors_custom_port_and_host() {
        assert_eq!(listen_addr("http://pb:8091"), "pb:8091");
        assert_eq!(
            listen_addr("https://example.com:9000/prefix"),
            "example.com:9000"
        );
    }

    #[test]
    fn listen_addr_falls_back_for_empty_authority() {
        assert_eq!(listen_addr(""), DEFAULT_HTTP);
        assert_eq!(listen_addr("http://"), DEFAULT_HTTP);
    }

    #[test]
    fn find_migrations_walks_up_from_anchor() {
        let root = std::env::temp_dir().join(format!("ph-pb-test-{}", std::process::id()));
        let anchor = root.join("a").join("b");
        let migrations = root.join("pocketbase").join("migrations");
        std::fs::create_dir_all(&migrations).unwrap();
        assert_eq!(find_migrations(&anchor), Some(migrations));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn find_migrations_returns_none_when_absent() {
        let root = std::env::temp_dir().join(format!("ph-pb-missing-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert_eq!(find_migrations(&root), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn health_is_false_for_closed_port() {
        // Port 9 (discard) should refuse immediately — no server, no waiting.
        assert!(!health("http://127.0.0.1:9"));
    }

    #[test]
    fn read_owner_parses_pid_pair() {
        let path = std::env::temp_dir().join(format!("ph-pb-owner-{}", std::process::id()));
        std::fs::write(&path, "123 456\n").unwrap();
        assert_eq!(read_owner(&path), Some((123, 456)));
        std::fs::write(&path, "garbage").unwrap();
        assert_eq!(read_owner(&path), None);
        let _ = std::fs::remove_file(&path);
        assert_eq!(read_owner(&path), None);
    }
}
