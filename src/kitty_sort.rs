//! Open kitty, pin the new window to the active workspace and monitor, then sort.
//!
//! GNOME runs this through `~/.local/bin/open-kitty-and-sort.sh`, a link to the
//! installed `hwt-tools`. Every step after launching kitty is best effort: without
//! xdotool (for example on Wayland) kitty still opens and the sort is skipped.

use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use crate::{logging, tiling};

/// Name of the installed link that selects this command without arguments.
pub const SCRIPT_NAME: &str = "open-kitty-and-sort.sh";

const ENV_SORT_DELAY: &str = "HWT_OPEN_KITTY_SORT_DELAY";
const DEFAULT_SORT_DELAY: &str = "2";
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// Time for the window manager to finish placing the window before it is moved to a monitor.
const PLACEMENT_SETTLE: Duration = Duration::from_millis(300);

/// Read the leading number of a delay such as `1.5` or `2s`.
///
/// Parameters: value - delay text from the environment.
/// Returns: non-negative seconds, or 0 when the text has no usable number.
fn parse_delay(value: &str) -> f64 {
    logging::debug(format!("parse_delay value={value:?}"));
    let value = value.trim_start();
    let end = value
        .find(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .unwrap_or(value.len());
    // One day bounds the wait, so a huge number cannot overflow the duration.
    let seconds = value[..end].parse::<f64>().unwrap_or(0.0).min(86_400.0);
    logging::debug(format!("parse_delay -> {seconds}"));
    seconds
}

/// Run xdotool and collect its output, ignoring failures.
///
/// Parameters: args - xdotool arguments.
/// Returns: trimmed standard output, empty when xdotool could not run.
fn xdotool(args: &[&str]) -> String {
    logging::debug(format!("xdotool args={args:?}"));
    let output = Command::new("xdotool")
        .args(args)
        .stderr(Stdio::null())
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default();
    logging::debug(format!("xdotool -> {output:?}"));
    output
}

/// List the mapped kitty windows in a stable order.
///
/// Parameters: none.
/// Returns: sorted X11 window IDs.
fn kitty_windows() -> Vec<String> {
    logging::debug("kitty_windows parameters=none");
    let mut windows: Vec<String> = xdotool(&["search", "--class", "kitty"])
        .lines()
        .map(str::to_string)
        .collect();
    windows.sort();
    logging::debug(format!("kitty_windows -> {windows:?}"));
    windows
}

/// Poll until the kitty window list changes or the delay has passed.
///
/// Parameters: existing - window IDs present before the launch; delay - longest wait in seconds.
/// Returns: the first new window ID, or `None`.
fn wait_for_new_window(existing: &[String], delay: f64) -> Option<String> {
    logging::debug(format!(
        "wait_for_new_window existing={existing:?} delay={delay}"
    ));
    let attempts = ((delay * 10.0) as u64).max(1);
    let mut found = None;
    for _ in 0..attempts {
        let current = kitty_windows();
        if current != existing {
            found = current.into_iter().find(|id| !existing.contains(id));
            break;
        }
        sleep(POLL_INTERVAL);
    }
    logging::debug(format!("wait_for_new_window -> {found:?}"));
    found
}

/// Move a window to the workspace that was active when the hotkey fired and focus it.
///
/// Parameters: window - X11 window ID; workspace - EWMH desktop number.
/// Returns: None.
fn pin_to_workspace(window: &str, workspace: &str) {
    logging::debug(format!(
        "pin_to_workspace window={window} workspace={workspace}"
    ));
    xdotool(&["set_desktop_for_window", window, workspace]);
    xdotool(&["set_desktop", workspace]);
    xdotool(&["windowactivate", window]);
    // Let GNOME Shell finish the move and focus change before the tiler runs.
    sleep(POLL_INTERVAL);
    logging::debug("pin_to_workspace -> None");
}

/// Move a window to the pointer's monitor when the optional helper is installed.
///
/// Parameters: window - X11 window ID.
/// Returns: None.
fn pin_to_active_monitor(window: &str) {
    logging::debug(format!("pin_to_active_monitor window={window}"));
    let helper = PathBuf::from(env::var_os("HOME").unwrap_or_default())
        .join(".local/bin/pin-window-to-active-monitor.sh");
    if tiling::is_executable(&helper) {
        sleep(PLACEMENT_SETTLE);
        if let Err(error) = Command::new(&helper)
            .arg(window)
            .stderr(Stdio::null())
            .status()
        {
            logging::warn(format!("could not run {}: {error}", helper.display()));
        }
    }
    logging::debug("pin_to_active_monitor -> None");
}

/// CLI: `open-kitty-sort`, also run through the installed `open-kitty-and-sort.sh` link.
///
/// Parameters: none.
/// Returns: exit status 0; a missing kitty or sort is reported on standard error.
pub fn run() -> i32 {
    logging::debug("open-kitty-sort parameters=none");
    let has_xdotool = tiling::which("xdotool").is_some();
    // Read both before launching, while the hotkey's workspace is still active.
    let (workspace, existing) = if has_xdotool {
        (xdotool(&["get_desktop"]), kitty_windows())
    } else {
        (String::new(), Vec::new())
    };

    // Null streams keep kitty from holding the caller's pipes open.
    let launched = Command::new("kitty")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Err(error) = launched {
        logging::warn(format!("kitty not started: {error}"));
        eprintln!("open-kitty-and-sort: kitty not found on PATH; nothing to sort.");
        return 0;
    }

    let delay = env::var(ENV_SORT_DELAY)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_SORT_DELAY.to_string());
    let delay = parse_delay(&delay);
    if has_xdotool {
        if let Some(window) = wait_for_new_window(&existing, delay) {
            if !workspace.is_empty() {
                pin_to_workspace(&window, &workspace);
            }
            pin_to_active_monitor(&window);
        }
    } else {
        sleep(Duration::from_secs_f64(delay));
    }

    if !tiling::trigger() {
        eprintln!(
            "open-kitty-and-sort: automatic window tiling trigger failed (accel={}).",
            tiling::resolve_sort_accelerator()
        );
    }
    logging::debug("open-kitty-sort -> 0");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Check accepted delay forms and the zero fallback.
    ///
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn delay_uses_the_leading_number() {
        println!("parameters=none");
        for (text, seconds) in [
            ("2", 2.0),
            ("1.5", 1.5),
            ("2s", 2.0),
            ("soon", 0.0),
            ("-1", 0.0),
        ] {
            assert_eq!(parse_delay(text), seconds, "{text}");
        }
        println!("None");
    }
}
