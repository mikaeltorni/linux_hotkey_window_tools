//! `hwt-tools` — installer and runtime helpers for window-move-resize.
//!
//! ```text
//! hwt-tools gsettings-strv append|remove <value>
//! hwt-tools accelerator <modifier+...+key>
//! hwt-tools conflicts <target-accelerator>
//! hwt-tools conflict-candidates
//! hwt-tools tiling resolve|xdotool-spec|convert <accel>|trigger
//! hwt-tools open-kitty-sort
//! hwt-tools settings bind|bind-command|unbind-command|enable-extension|candidates ...
//! ```
//!
//! Started as `open-kitty-and-sort.sh`, it runs `open-kitty-sort`.

mod accelerator;
mod conflicts;
mod gsettings_strv;
mod kitty_sort;
mod logging;
mod settings;
mod tiling;

use std::ffi::OsStr;
use std::path::Path;

fn main() {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_default();
    if Path::new(&program).file_name() == Some(OsStr::new(kitty_sort::SCRIPT_NAME)) {
        std::process::exit(kitty_sort::run());
    }
    let Some(cmd) = args.next() else {
        eprintln!(
            "Usage: hwt-tools gsettings-strv|accelerator|conflicts|conflict-candidates|tiling|open-kitty-sort|settings ..."
        );
        std::process::exit(2);
    };
    let rest: Vec<String> = args.collect();
    let code = match cmd.as_str() {
        "gsettings-strv" => gsettings_strv::run(&rest),
        "accelerator" => accelerator::run(&rest),
        "conflicts" => conflicts::run_conflicts(&rest),
        "conflict-candidates" => conflicts::run_candidates(),
        "open-kitty-sort" => kitty_sort::run(),
        "settings" => settings::run(&rest),
        "tiling" => tiling::run(&rest),
        _ => {
            eprintln!("Unknown command: {cmd}");
            2
        }
    };
    std::process::exit(code);
}
