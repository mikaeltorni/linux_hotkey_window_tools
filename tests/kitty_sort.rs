//! Public behavior of the open-kitty-and-sort hotkey command, with stub desktop programs.

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

/// Create an isolated home whose hotkey link points at the built binary.
///
/// Parameters: name - unique case name.
/// Returns: the fixture directory.
fn fixture(name: &str) -> PathBuf {
    println!("name={name}");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kitty-{name}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("bin")).unwrap();
    fs::create_dir_all(root.join(".local/bin")).unwrap();
    let link = root.join(".local/bin/open-kitty-and-sort.sh");
    symlink(env!("CARGO_BIN_EXE_hwt-tools"), link).unwrap();
    println!("{}", root.display());
    root
}

/// Write an executable stub script.
///
/// Parameters: path - script file; body - shell lines.
/// Returns: None.
fn stub(path: &Path, body: &str) {
    println!("path={}", path.display());
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    println!("None");
}

/// Install an xdotool that logs calls and serves the window list from a file.
///
/// Parameters: root - fixture directory.
/// Returns: None.
fn stub_xdotool(root: &Path) {
    println!("root={}", root.display());
    stub(
        &root.join("bin/xdotool"),
        r#"case "$1" in
search) while read -r id; do echo "$id"; done < "$HOME/windows" ;;
get_desktop) echo 3 ;;
*) echo "xdotool $*" >> "$HOME/calls" ;;
esac"#,
    );
    println!("None");
}

/// Run the installed link with only the stub programs on PATH.
///
/// Parameters: root - fixture directory; delay - HWT_OPEN_KITTY_SORT_DELAY value.
/// Returns: the completed process.
fn run(root: &Path, delay: &str) -> Output {
    println!("root={} delay={delay}", root.display());
    let output = Command::new(root.join(".local/bin/open-kitty-and-sort.sh"))
        .env_clear()
        .env("HOME", root)
        .env("PATH", root.join("bin"))
        .env("HWT_LOG_DIR", root.join("log"))
        .env("HWT_OPEN_KITTY_SORT_HOTKEY", "<Super>t")
        .env("HWT_OPEN_KITTY_SORT_DELAY", delay)
        .output()
        .unwrap();
    println!("{output:?}");
    output
}

/// A new window is pinned to the workspace, then the monitor, then sorted.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn pins_the_new_window_then_sorts() {
    println!("parameters=none");
    let root = fixture("sorts");
    stub_xdotool(&root);
    fs::write(root.join("windows"), "11\n").unwrap();
    stub(&root.join("bin/kitty"), r#"echo 22 >> "$HOME/windows""#);
    stub(
        &root.join(".local/bin/pin-window-to-active-monitor.sh"),
        r#"echo "pin $*" >> "$HOME/calls""#,
    );
    let output = run(&root, "2");
    assert!(output.status.success());
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert_eq!(
        fs::read_to_string(root.join("calls")).unwrap(),
        "xdotool set_desktop_for_window 22 3\nxdotool set_desktop 3\n\
         xdotool windowactivate 22\npin 22\nxdotool key super+t\n"
    );
    println!("None");
}

/// Another kitty window closing during the wait does not hide the new one.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn keeps_waiting_when_another_window_closes() {
    println!("parameters=none");
    let root = fixture("closes");
    stub_xdotool(&root);
    fs::write(root.join("windows"), "11\n").unwrap();
    stub(
        &root.join("bin/kitty"),
        r#": > "$HOME/windows"; /bin/sleep 0.5; echo 22 > "$HOME/windows""#,
    );
    assert!(run(&root, "5").status.success());
    let calls = fs::read_to_string(root.join("calls")).unwrap();
    assert!(calls.contains("set_desktop_for_window 22 3"), "{calls}");
    println!("None");
}

/// Without a new window the sort still runs once the delay has passed.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn sorts_after_the_delay_without_a_new_window() {
    println!("parameters=none");
    let root = fixture("delay");
    stub_xdotool(&root);
    fs::write(root.join("windows"), "11\n").unwrap();
    stub(&root.join("bin/kitty"), "exit 0");
    let start = Instant::now();
    let output = run(&root, "0.3");
    assert!(output.status.success());
    assert!(start.elapsed() >= Duration::from_millis(300));
    let calls = fs::read_to_string(root.join("calls")).unwrap();
    assert_eq!(calls, "xdotool key super+t\n");
    println!("None");
}

/// Missing kitty or xdotool is reported without failing the hotkey.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn missing_programs_are_reported() {
    println!("parameters=none");
    let root = fixture("missing");
    let output = run(&root, "0");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "open-kitty-and-sort: kitty not found on PATH; nothing to sort.\n"
    );
    stub(&root.join("bin/kitty"), "exit 0");
    let output = run(&root, "0");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "open-kitty-and-sort: automatic window tiling trigger failed (accel=<Super>t).\n"
    );
    println!("None");
}
