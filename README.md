# Linux Hotkey Window Tools — GNOME pointer move and resize

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

`open_kitty_sort_hotkey` needs Kitty, provided by the `terminal` component in [Linux Installations Setup](https://github.com/mikaeltorni/linux_installations_setup). MT Stack reuses detected prerequisites and installs and verifies missing ones before applying your selection.

Linux Hotkey Window Tools is a GNOME pointer move and resize extension for users who want hold-to-act
shortcuts for positioning and scaling the focused window.
Hold a shortcut and move the mouse: the window follows, with no need to grab its title bar or edges. A third shortcut opens a Kitty terminal and tiles it.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_hotkey_window_tools)](https://github.com/mikaeltorni/linux_hotkey_window_tools/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_hotkey_window_tools)](https://github.com/mikaeltorni/linux_hotkey_window_tools/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_hotkey_window_tools)](https://github.com/mikaeltorni/linux_hotkey_window_tools/issues)

[Quick start](#quick-start) · [Default shortcuts](#default-gnome-move-and-resize-shortcuts) · [Requirements](#requirements) · [Installation](#installation) · [Configuration](#configuration) · [Troubleshooting](#troubleshooting) · [FAQ](#gnome-pointer-move-and-resize-faq)

## Quick start

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_hotkey_window_tools.git
cd linux_hotkey_window_tools
bash install.sh --list-components
```

From a terminal in your GNOME session, install the move and resize shortcuts and check them:

```bash
bash install.sh --select move_hotkey,resize_hotkey
bash install.sh --detect
```

Log out and back in once so GNOME loads the extension.

## Default GNOME move and resize shortcuts

| Action | Shortcut | Component |
| --- | --- | --- |
| Move the focused window with the pointer | Hold `Alt+Super+W` | `move_hotkey` |
| Resize the focused window around its center | Hold `Alt+Super+E` | `resize_hotkey` |
| Open Kitty and tile it with your other terminals | Press `Super+<` | `open_kitty_sort_hotkey` |

- **Move** ends when you release `Super` or click the left mouse button. The window stays inside the usable area of the monitor.
- **Resize** grows the window as the pointer moves away from its center and shrinks it on the way back. It ends when you release `Super`, click, or press Escape.
- **`<`** is the key left of `Z` on Nordic keyboards. Choose another shortcut if your keyboard does not have it.

The installer removes only the GNOME default shortcuts that conflict with the keys you choose.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11, in a virtual machine. The default shortcuts and the active extension were detected there.
- **Declared support:** GNOME Shell 45–50, from the extension's metadata. Versions other than 46 are not covered by that test.
- Bash and Python 3, plus Cargo, or Docker/Podman when Cargo is missing, to build the small Rust helper.
  If a build fails, the installer stops and keeps the previous helper intact. It can reuse a fresh Cargo target without rebuilding only when both Cargo and a container engine are unavailable.
- `glib-compile-schemas`, from the Ubuntu package `libglib2.0-bin`. The installer stops if it is missing.
- For the Kitty shortcut only: `kitty`, `xdotool`, and [Linux Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling) for the tiling step.
- No accounts or API keys.

## Installation

Open the component menu as your normal desktop user:

```bash
bash install.sh
```

All three components are on by default. Press Space to toggle one, Enter to install, or `q` to cancel. The installer copies the extension to `~/.local/share/gnome-shell/extensions/window-move-resize@local` whichever shortcuts you select. No `sudo` is needed.

You can also install this project through [Mt_stack](https://github.com/mikaeltorni/mt_stack). From an Mt_stack checkout, preview the commands first, then run it again without `--dry-run`:

```bash
bash install.sh --workstation --fetch --select linux_hotkey_window_tools --dry-run
```

Check, update or remove shortcuts:

```bash
bash install.sh --detect                         # what is installed
git pull && bash install.sh --reconfigure move_hotkey
bash install.sh --uninstall move_hotkey
```

After an update, log out and back in to load changed extension code. Uninstalling a component clears its shortcut; the extension files stay in place.

[Installer commands](docs/installer.md) covers `--all`, `--default`, `--config`, `--export-selection` and the menu keys.

See [what the installer changes](docs/installer.md#what-the-installer-changes) and [how to remove everything](docs/installer.md#remove-everything), including the extension files.

## Configuration

Set your own shortcuts in front of the install command. Join keys with `+`, using `control`, `alt`, `super` or `shift`:

```bash
HWT_MOVE_HOTKEY=control+t bash install.sh --reconfigure move_hotkey
```

Or press the keys you want when asked:

```bash
ISC_HOTKEY_INTERACTIVE=1 bash install.sh --reconfigure move_hotkey
```

| Variable | Default | What it does |
| --- | --- | --- |
| `HWT_MOVE_HOTKEY` | `alt+super+w` | Shortcut to move the window |
| `HWT_RESIZE_HOTKEY` | `alt+super+e` | Shortcut to resize the window |
| `HWT_OPEN_KITTY_SORT_HOTKEY` | `super+less` | Shortcut to open and tile Kitty |
| `HWT_OPEN_KITTY_SORT_DELAY` | `2` | Longest wait, in seconds, for the Kitty window; read when the shortcut runs |
| `HWT_DISABLE_USER_EXTENSIONS` | `on` | `off` leaves GNOME's global extension switch unchanged |
| `ISC_HOTKEY_INTERACTIVE` | `0` | `1` asks you to press each shortcut |

The [configuration reference](docs/configuration.md) lists the remaining variables, the GNOME settings that change, and the commands for changing a shortcut later with `gsettings`.

## Troubleshooting

- **Move and resize do nothing after installing:** log out and back in, then run `gnome-extensions info window-move-resize@local`. It should be enabled and active.
- **A shortcut stopped working after `gsettings reset`:** the stored default is empty. Run `bash install.sh --reconfigure move_hotkey` to set it again.
- **Kitty opens but is not tiled:** install `xdotool` and check that automatic tiling is installed. The tiling step works on X11 only.

## GNOME pointer move and resize FAQ

### How do I move a focused window with the pointer?

Hold `Alt+Super+W` and move the pointer. Release `Super` to finish. You do not need to press a mouse button.

### How do I resize around the window center?

Hold `Alt+Super+E`. The window keeps its size until you move the pointer. Move right or down to grow along that axis, then back toward the center to shrink. Release `Super` when the size is right.

### Can I configure my own move and resize shortcuts?

Yes. Set `HWT_MOVE_HOTKEY` or `HWT_RESIZE_HOTKEY` and reconfigure that component. Only the selected shortcut changes.

### What does the Kitty launcher do?

It opens Kitty on the workspace that was active when you used the shortcut. It then triggers the separately installed automatic tiling action, so the new terminal lines up with the others.

### How do I list or check the three components?

Run `bash install.sh --list-components` to see the choices. `bash install.sh --detect` reports which ones are installed.

## Related GNOME window projects

- [Linux Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling): the tiling action used by the Kitty shortcut
- [Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys): send windows to another monitor or screen half
- [Ubuntu Hotkeys Setup](https://github.com/mikaeltorni/linux_hotkey_setup): screenshot and workspace shortcuts
- [Linux Installations Setup](https://github.com/mikaeltorni/linux_installations_setup): installs Kitty and other applications

See the [development guide](docs/development.md) for tests and project structure.

## License

[MIT](LICENSE.md). The software is provided "as is", without warranty. It is general-purpose software and is not designed or certified for safety-critical or other high-risk use.
