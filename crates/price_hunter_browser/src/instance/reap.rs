//! Reaping of orphaned browser processes holding the profile lock.

use std::path::PathBuf;
use std::time::Duration;

/// Kills leftover Chrome processes using the project profile dir and any
/// chromedriver launched by thirtyfour. Best-effort and scoped enough not to
/// touch unrelated browsers.
pub(crate) fn pkill_profile_browser() {
    let profile = PathBuf::from("profiles").join("chrome");
    let _ = std::process::Command::new("pkill")
        .args(["-f", profile.to_str().unwrap_or("profiles/chrome")])
        .stderr(std::process::Stdio::null())
        .status();
    let _ = std::process::Command::new("pkill")
        .args(["-f", "thirtyfour/drivers/chromedriver"])
        .stderr(std::process::Stdio::null())
        .status();
}

/// Polls until no process is holding the project profile dir anymore (up to
/// ~5s), giving a freshly killed Chrome time to release its lock.
pub(crate) fn wait_for_profile_release() {
    let profile = PathBuf::from("profiles").join("chrome");
    let pattern = profile.to_str().unwrap_or("profiles/chrome");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        let held = std::process::Command::new("pgrep")
            .args(["-f", pattern])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !held {
            return;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}
