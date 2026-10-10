//! Single-instance PID lock: path resolution and guard lifetime.

use std::path::PathBuf;

use anyhow::{Context, Result};

use super::process::kill_previous;

/// Default base config dir (`~/.config`).
fn default_config_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(".config")
}

/// Location of the PID file. Honors `$XDG_CONFIG_HOME` when set, otherwise
/// defaults to `~/.config/price_hunter/price_hunter.pid`.
pub fn pid_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(default_config_dir);
    base.join("price_hunter").join("price_hunter.pid")
}

/// Holds the single-instance lock for the browser session. Dropping it (when
/// `main` returns after the window is closed) releases the lock by removing
/// the PID file.
#[derive(Debug)]
pub struct InstanceGuard {
    path: PathBuf,
    pid: u32,
}

impl InstanceGuard {
    /// Takes the single-instance lock: kills any previously running
    /// instance (and orphaned browser processes), then writes our PID to
    /// the PID file. Creates the config directory when missing.
    pub fn acquire() -> Result<Self> {
        let path = pid_path();
        kill_previous(&path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("could not create {}", parent.display()))?;
        }
        let pid = std::process::id();
        std::fs::write(&path, format!("{pid}\n"))
            .with_context(|| format!("could not write PID file {}", path.display()))?;
        Ok(Self { path, pid })
    }

    /// The PID written to the lock file.
    pub fn pid(&self) -> u32 {
        self.pid
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        // Only remove the file if it still belongs to us: a newer instance
        // may have already taken over the lock.
        if let Ok(contents) = std::fs::read_to_string(&self.path)
            && contents.trim() == self.pid.to_string()
        {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serializes the env-mutating tests: they read/write the process-global
    /// `XDG_CONFIG_HOME` and would race when the harness runs them in parallel.
    /// Also guards the acquire test, which reads the same env var via
    /// [`pid_path`].
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn pid_path_defaults_to_dot_config() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::remove_var("XDG_CONFIG_HOME");
        }
        let home = dirs::home_dir().unwrap();
        assert_eq!(
            pid_path(),
            home.join(".config")
                .join("price_hunter")
                .join("price_hunter.pid")
        );
    }

    #[test]
    fn pid_path_honors_xdg_config_home() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("XDG_CONFIG_HOME", "/tmp/ph-config");
        }
        assert_eq!(
            pid_path(),
            PathBuf::from("/tmp/ph-config")
                .join("price_hunter")
                .join("price_hunter.pid")
        );
        unsafe {
            std::env::remove_var("XDG_CONFIG_HOME");
        }
    }

    #[test]
    fn acquire_writes_and_drop_releases_lock() {
        let _guard = ENV_LOCK.lock().unwrap();
        // Fresh path: ensure no leftover file from a previous test run.
        let path = pid_path();
        let _ = std::fs::remove_file(&path);
        let guard = InstanceGuard::acquire().expect("acquire should succeed");
        let pid = guard.pid();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap().trim(),
            pid.to_string()
        );
        drop(guard);
        assert!(
            !path.exists(),
            "PID file should be removed when the guard is dropped"
        );
        let _ = std::fs::remove_file(&path);
    }
}
