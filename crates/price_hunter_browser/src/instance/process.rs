//! Process helpers: PID file reading, liveness checks and kill logic.

use std::time::Duration;

use super::reap::{pkill_profile_browser, wait_for_profile_release};

/// Kills the process recorded in the PID file (if it is still alive and is a
/// `pricehunter` process) together with any orphaned Chrome/chromedriver that
/// could be holding the profile lock. Best-effort: failures are ignored.
pub(crate) fn kill_previous(pid_file: &std::path::Path) {
    let Some(pid) = read_pid(pid_file) else {
        return;
    };
    if process_alive(pid) && is_pricehunter(pid) {
        kill(pid, "TERM");
        std::thread::sleep(Duration::from_millis(1500));
        if process_alive(pid) {
            kill(pid, "KILL");
        }
    }
    // Even when the recorded PID is gone (a hard kill or Ctrl+C), a leftover
    // Chrome/chromedriver may still be holding `profiles/chrome`. Clean those
    // up and wait for the profile lock to be released so the next launch does
    // not fail with "Chrome instance exited".
    pkill_profile_browser();
    wait_for_profile_release();
}

/// Reads and parses the PID from the lock file.
pub(crate) fn read_pid(pid_file: &std::path::Path) -> Option<u32> {
    let contents = std::fs::read_to_string(pid_file).ok()?;
    contents.trim().parse::<u32>().ok()
}

/// Whether a process with `pid` currently exists (Unix `kill -0`).
pub(crate) fn process_alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Whether the process with `pid` is a `pricehunter` binary (guards against
/// killing an unrelated process that reused the PID).
pub(crate) fn is_pricehunter(pid: u32) -> bool {
    std::process::Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .is_some_and(|comm| {
            comm == "pricehunter" || comm.contains("price_hunter") || comm.ends_with("pricehunter")
        })
}

/// Sends `signal` ("TERM"/"KILL") to `pid`.
pub(crate) fn kill(pid: u32, signal: &str) {
    let _ = std::process::Command::new("kill")
        .args([format!("-{signal}"), pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_own_pid_is_alive_and_a_pricehunter() {
        let pid = std::process::id();
        assert!(process_alive(pid));
        assert!(is_pricehunter(pid));
    }

    #[test]
    fn impossible_pid_is_not_alive() {
        assert!(!process_alive(u32::MAX));
    }
}
