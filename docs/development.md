# Developing Linux Hotkey Window Tools

[Back to the README](../README.md)

## Technology

- A GNOME Shell extension (`extension.js`) implementing the two hold-to-act
  pointer gestures and their lifecycle.
- A helper command (`hwt-tools open-kitty-sort`) bound to a GNOME custom
  keybinding that launches `kitty` and triggers the window-sort hotkey.
- A Bash installer built on the shared component framework
  (`linux_installation_scripts_functions`), following the root-optional
  (sudo-free) installer pattern.

## Project structure

- `install.sh` — standalone, component-based installer (root-optional); installs
  the extension core, then routes selected hotkeys through the shared framework.
- `installer/components.sh` — component manifest mapping each hotkey id to its
  configure function.
- `lib/hotkey_tools.sh` — install library: extension-core install plus the
  per-hotkey configure functions and conflict release.
- `hwt-tools` (Rust, `src/`) — converts friendly `modifier+key` specs to GTK
  accelerators, finds conflicting GNOME bindings, updates GSettings string
  arrays, and resolves/triggers the automatic-window-tiling hotkey.
- `lib/bash_logging.sh` — centralized best-effort file logger for the Bash
  installer (writes to `.log/install.log`).
- `src/settings.rs` — `hwt-tools settings`, the installer's GNOME settings changes
  and conflict release.
- `src/kitty_sort.rs` — `hwt-tools open-kitty-sort`, the runtime helper bound to the
  open-kitty-and-sort GNOME custom keybinding: opens `kitty`, waits briefly,
  then triggers the window-sort (automatic tiling) hotkey.
- `extension.js` — the GNOME Shell extension entry point and gesture state
  machines (move + resize).
- `windowUtils.js` — reusable, version-spanning window/pointer helpers used by
  `extension.js`.
- `logger.js` — centralized leveled logger for the extension (routes to the
  systemd journal).
- `metadata.json` — extension metadata.
- `schemas/` — gsettings schema and compiled binary.
- `tests/` — Rust CLI tests plus pytest static installer/extension checks.
- `.log/` — runtime logs from installer code and helpers (git-ignored).

## Tests and deployment

```bash
bash -n install.sh
cargo test
bash tests/test_build_target_dir.sh
python3 -m pytest tests/ -q
sudo bash install.sh
```

### Check live X11 resize behavior

With the extension active on a disposable Ubuntu X11 VM, run the regression
from the desktop session or with its X11 display and authority in the
environment. The check uses the default Alt+Super+E binding, `xdotool`,
`xwininfo`, `xprop`, and Python 3 with GTK 3 bindings.

```bash
HWT_VM_TEST=1 python3 tests/check_vm_resize.py
```

The test opens its own GTK window and measures its geometry before motion,
during resize, and after releasing Super.
