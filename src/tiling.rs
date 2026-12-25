//! Resolve and trigger the automatic-window-tiling Super+T hotkey.
//!
//! The tiling extension registers Alt variants as legacy cycling combos, so
//! resolution prefers the first configured accelerator without Alt/Mod1: the
//! plain combo that always sorts windows by their ID.

use crate::logging;
use std::env;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT_SORT_ACCELERATOR: &str = "<Super>t";
const AWT_EXTENSION_ID: &str = "automatic-window-tiling@local";
const AWT_SCHEMA: &str = "org.gnome.shell.extensions.automatic-window-tiling";
const AWT_KEY: &str = "tile-focused-application-windows";
const ENV_SORT_HOTKEY: &str = "HWT_OPEN_KITTY_SORT_HOTKEY";

fn schema_dir() -> PathBuf {
    dirs_home()
        .join(".local/share/gnome-shell/extensions")
        .join(AWT_EXTENSION_ID)
        .join("schemas")
}

fn dirs_home() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Extract every quoted entry of a GVariant string-array literal.
///
/// Parameters: raw - raw `gsettings get` output such as `['<Super>t', ...]`.
/// Returns: the quoted values in order, empty when none are present.
fn quoted_gsettings_values(raw: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut rest = raw;
    while let Some(start) = rest.find('\'') {
        rest = &rest[start + 1..];
        match rest.find('\'') {
            Some(end) => {
                values.push(rest[..end].trim().to_string());
                rest = &rest[end + 1..];
            }
            None => break,
        }
    }
    values
}

/// Pick the plain sort combo from a GVariant accelerator array.
///
/// The tiling extension registers Alt variants as the legacy cycling combos,
/// so the sort trigger must be the first entry without Alt/Mod1; when every
/// entry has Alt, fall back to the first entry.
///
/// Parameters: raw - raw `gsettings get` output of the tiling key.
/// Returns: the selected accelerator, empty when the array has no entries.
fn select_sort_accelerator(raw: &str) -> String {
    let values = quoted_gsettings_values(raw);
    values
        .iter()
        .find(|value| {
            let lower = value.to_lowercase();
            !lower.contains("<alt>") && !lower.contains("<mod1>")
        })
        .or_else(|| values.first())
        .cloned()
        .unwrap_or_default()
}

/// Return the GTK accelerator for the automatic-window-tiling sort action.
///
/// Prefers the first configured combo without Alt, because Alt combos select
/// the extension's legacy cycling order instead of the plain ID sort.
pub fn resolve_sort_accelerator() -> String {
    let override_accel = env::var(ENV_SORT_HOTKEY).unwrap_or_default();
    let override_accel = override_accel.trim();
    if !override_accel.is_empty() {
        return override_accel.to_string();
    }
    let schema_path = schema_dir();
    if schema_path.is_dir() {
        let output = Command::new("gsettings")
            .args([
                "--schemadir",
                &schema_path.to_string_lossy(),
                "get",
                AWT_SCHEMA,
                AWT_KEY,
            ])
            .output();
        if let Ok(output) = output {
            let raw = String::from_utf8_lossy(&output.stdout);
            let first = select_sort_accelerator(raw.trim());
            if !first.is_empty() {
                return first;
            }
        } else {
            logging::warn("gsettings read failed");
        }
    }
    DEFAULT_SORT_ACCELERATOR.to_string()
}

/// Convert a GTK accelerator to an xdotool key spec.
pub fn gtk_to_xdotool(accelerator: &str) -> String {
    accelerator
        .replace("<Primary>", "ctrl+")
        .replace("<Control>", "ctrl+")
        .replace("<Alt>", "alt+")
        .replace("<Meta>", "alt+")
        .replace("<Super>", "super+")
        .replace("<Shift>", "shift+")
}

/// Press the configured automatic-window-tiling hotkey through xdotool.
///
/// Parameters: none.
/// Returns: whether xdotool accepted the key.
pub fn trigger() -> bool {
    let xdotool = match which("xdotool") {
        Some(path) => path,
        None => {
            logging::warn("xdotool not available; automatic window tiling skipped");
            return false;
        }
    };
    let accel = resolve_sort_accelerator();
    let spec = gtk_to_xdotool(&accel);
    let status = Command::new(xdotool)
        .args(["key", &spec])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(st) if st.success() => {
            logging::info(format!(
                "triggered automatic window tiling accel={accel} spec={spec}"
            ));
            true
        }
        _ => {
            logging::warn(format!("xdotool key rejected accel={accel} spec={spec}"));
            false
        }
    }
}

/// Check that a path is a file someone may execute.
///
/// Parameters: path - candidate program.
/// Returns: whether the file exists with an execute bit.
pub fn is_executable(path: &Path) -> bool {
    logging::debug(format!("is_executable path={}", path.display()));
    let executable = path
        .metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0);
    logging::debug(format!("is_executable -> {executable}"));
    executable
}

/// Find a program on `PATH`.
///
/// Parameters: name - program name.
/// Returns: the first executable match, or `None`.
pub fn which(name: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths).find_map(|dir| {
            let candidate = dir.join(name);
            is_executable(&candidate).then_some(candidate)
        })
    })
}

/// CLI: `tiling resolve|xdotool-spec|convert <accel>|trigger`.
pub fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("Usage: hwt-tools tiling resolve|xdotool-spec|convert <accel>|trigger");
        return 2;
    }
    match args[0].as_str() {
        "resolve" => {
            println!("{}", resolve_sort_accelerator());
            0
        }
        "xdotool-spec" => {
            println!("{}", gtk_to_xdotool(&resolve_sort_accelerator()));
            0
        }
        "convert" => {
            if args.len() != 2 {
                eprintln!("Usage: hwt-tools tiling convert <gtk-accelerator>");
                return 2;
            }
            println!("{}", gtk_to_xdotool(&args[1]));
            0
        }
        "trigger" => {
            if trigger() {
                0
            } else {
                1
            }
        }
        other => {
            eprintln!("Unknown command: {other}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gtk_to_xdotool_normalizes_modifiers() {
        assert_eq!(gtk_to_xdotool("<Super>t"), "super+t");
        assert_eq!(gtk_to_xdotool("<Control><Alt>t"), "ctrl+alt+t");
    }

    #[test]
    fn select_sort_skips_alt_legacy_combos() {
        assert_eq!(
            select_sort_accelerator(
                "['<Super>t', '<Control><Super>t', '<Super><Alt>t', '<Control><Super><Alt>t']"
            ),
            "<Super>t"
        );
        assert_eq!(
            select_sort_accelerator("['<Super><Alt>t', '<Control><Mod1>t']"),
            "<Super><Alt>t"
        );
        assert_eq!(select_sort_accelerator("[]"), "");
    }
}
