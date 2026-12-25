//! Installer hotkey functions against a stub GNOME settings store and a temporary home.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LIST: &str = "org.gnome.settings-daemon.plugins.media-keys custom-keybindings";
const SORT_PATH: &str =
    "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/open-kitty-sort/";

/// Stub gsettings: one file per `schema key` in $HOME/db; $GS_FAIL names a key whose set fails.
const GSETTINGS: &str = r#"#!/bin/bash
[ "$1" = --schemadir ] && shift 2
file="$HOME/db/${2//\//%} $3"
case "$1" in
get) [ -f "$file" ] && cat "$file" ;;
set) [ "$3" != "$GS_FAIL" ] && printf '%s\n' "$4" > "$file" ;;
reset) rm -f "$file" ;;
list-recursively)
  for row in "$HOME/db/$2 "*; do
    [ -f "$row" ] && echo "${row##*/} $(cat "$row")"
  done ;;
esac
"#;

/// The installer's own loading order, with the framework helpers it needs replaced.
const PRELUDE: &str = r#"set -euo pipefail
source lib/bash_logging.sh
source .installer-support/bootstrap.sh
isc_load_helpers
source lib/hwt_bin.sh
source lib/hotkey_tools.sh
run_as_target() { "$@"; }
is_root() { return 1; }
"#;

/// Create a home with stub desktop commands and some GNOME default shortcuts.
///
/// Parameters: name - unique case name.
/// Returns: the home directory.
fn fixture(name: &str) -> PathBuf {
    println!("name={name}");
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("settings-{name}"));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(home.join("bin")).unwrap();
    fs::create_dir_all(home.join("db")).unwrap();
    for (program, body) in [
        ("gsettings", GSETTINGS),
        ("gnome-extensions", "#!/bin/sh\nexit 0\n"),
    ] {
        let path = home.join("bin").join(program);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    store(&home, "org.gnome.shell enabled-extensions", "['other@x']");
    store(&home, LIST, "@as []");
    store(
        &home,
        "org.gnome.desktop.wm.keybindings activate-window-menu",
        "['<Super><Alt>w', '<Alt>space']",
    );
    println!("{}", home.display());
    home
}

/// Write one stored setting.
///
/// Parameters: home - fixture home; row - `schema key`; value - GVariant text.
/// Returns: None.
fn store(home: &Path, row: &str, value: &str) {
    println!("row={row} value={value}");
    fs::write(home.join("db").join(row), format!("{value}\n")).unwrap();
    println!("None");
}

/// Read one stored setting.
///
/// Parameters: home - fixture home; row - `schema key`.
/// Returns: the stored text, empty when unset.
fn stored(home: &Path, row: &str) -> String {
    println!("row={row}");
    let path = home.join("db").join(row.replace('/', "%"));
    let value = fs::read_to_string(path).unwrap_or_default();
    println!("{value}");
    value.trim().to_string()
}

/// Run installer functions in the fixture.
///
/// Parameters: home - fixture home; script - shell lines; env - extra variables.
/// Returns: the completed process.
fn install(home: &Path, script: &str, env: &[(&str, &str)]) -> Output {
    println!("home={} script={script} env={env:?}", home.display());
    let output = Command::new("bash")
        .args(["-c", &format!("{PRELUDE}{script}")])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_clear()
        .env("PATH", format!("{}/bin:/usr/bin:/bin", home.display()))
        .env("HOME", home)
        .env("TARGET_HOME", home)
        .env("TARGET_USER", "fixture")
        .env("SCRIPT_DIR", env!("CARGO_MANIFEST_DIR"))
        .env("HWT_BIN", env!("CARGO_BIN_EXE_hwt-tools"))
        .env("HWT_LOG_DIR", home.join("log"))
        .env("HWT_INSTALL_LOG_DIR", home.join("log"))
        .envs(env.iter().copied())
        .output()
        .unwrap();
    println!("{output:?}");
    output
}

/// Installing binds every hotkey, frees the colliding default and is repeatable;
/// uninstalling removes only this program's settings.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn install_and_uninstall_round_trip() {
    println!("parameters=none");
    let home = fixture("round-trip");
    let configure = "install_extension_core; configure_move_hotkey; configure_resize_hotkey
configure_open_kitty_sort_hotkey; detect_move_hotkey; detect_resize_hotkey; detect_open_kitty_sort_hotkey";
    for pass in 0..2 {
        let output = install(&home, configure, &[]);
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_eq!(
            text.contains(
                "==> Freeing GNOME default org.gnome.desktop.wm.keybindings \
                 activate-window-menu which collides with <Alt><Super>w"
            ),
            pass == 0,
            "{text}"
        );
    }
    let extension = "org.gnome.shell.extensions.window-move-resize";
    let custom = LIST.replace(" custom-keybindings", ".custom-keybinding");
    let link = home.join(".local/bin/open-kitty-and-sort.sh");
    for (row, value) in [
        (
            "org.gnome.shell enabled-extensions".to_string(),
            "['other@x', 'window-move-resize@local']".to_string(),
        ),
        (
            "org.gnome.desktop.wm.keybindings activate-window-menu".into(),
            "['<Alt>space']".into(),
        ),
        (
            format!("{extension} drag-active-window-with-pointer"),
            "['<Alt><Super>w']".into(),
        ),
        (
            format!("{extension} scale-active-window-from-center"),
            "['<Alt><Super>e']".into(),
        ),
        (LIST.into(), format!("['{SORT_PATH}']")),
        (
            format!("{custom}:{SORT_PATH} name"),
            "Open kitty and sort windows".into(),
        ),
        (
            format!("{custom}:{SORT_PATH} command"),
            link.display().to_string(),
        ),
        (
            format!("{custom}:{SORT_PATH} binding"),
            "<Super>less".into(),
        ),
    ] {
        assert_eq!(stored(&home, &row), value, "{row}");
    }
    assert!(fs::canonicalize(&link).unwrap().ends_with("lib/hwt-tools"));

    let remove = "uninstall_move_hotkey; uninstall_resize_hotkey; uninstall_open_kitty_sort_hotkey
! detect_move_hotkey && ! detect_resize_hotkey && ! detect_open_kitty_sort_hotkey";
    let output = install(&home, remove, &[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(stored(&home, &format!("{custom}:{SORT_PATH} command")), "");
    assert!(fs::symlink_metadata(&link).is_err());
    println!("None");
}

/// An invalid hotkey or a rejected write fails the component.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn failed_bindings_are_reported() {
    println!("parameters=none");
    let home = fixture("failures");
    let row = "org.gnome.shell.extensions.window-move-resize drag-active-window-with-pointer";
    for env in [
        ("HWT_MOVE_HOTKEY", "nope+w"),
        ("GS_FAIL", "drag-active-window-with-pointer"),
    ] {
        let output = install(&home, "configure_move_hotkey", &[env]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(!output.stderr.is_empty());
        assert_eq!(stored(&home, row), "");
    }
    println!("None");
}

/// The capture screen receives one row per default shortcut; bad usage exits 2.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn candidates_and_usage() {
    println!("parameters=none");
    let home = fixture("candidates");
    let output = install(&home, "hwt_conflict_candidates", &[]);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "org.gnome.desktop.wm.keybindings activate-window-menu\t<Super><Alt>w\n\
         org.gnome.desktop.wm.keybindings activate-window-menu\t<Alt>space\n"
    );
    let output = install(&home, "hwt_settings bind only-one", &[]);
    assert_eq!(output.status.code(), Some(2));
    println!("None");
}
