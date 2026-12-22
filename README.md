# Linux Hotkey Window Tools — GNOME pointer move and resize

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

The `open_kitty_sort_hotkey` component uses Kitty. The Mt_stack workstation installer installs the Kitty package component when needed and uses an existing installation when available. Automatic Window Tiling supplies the sort accelerator for the optional window-sorting integration. [Linux Installations Setup](https://github.com/mikaeltorni/linux_installations_setup) · [Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling)

Linux Hotkey Window Tools is a GNOME pointer move and resize extension for users who want
hold-to-act shortcuts for positioning and scaling the focused window.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_hotkey_window_tools)](https://github.com/mikaeltorni/linux_hotkey_window_tools/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_hotkey_window_tools)](https://github.com/mikaeltorni/linux_hotkey_window_tools/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_hotkey_window_tools)](https://github.com/mikaeltorni/linux_hotkey_window_tools/issues)

[Installation](#installation) · [Configuration](#configuration) · [Deployment](#deployment) · [Installer commands](#installer-lifecycle) · [MIT license](LICENSE.md)

## Quick start

Run as the desktop user in GNOME. The selected components configure the move and resize shortcuts.

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_hotkey_window_tools.git
cd linux_hotkey_window_tools
bash install.sh --list-components
```

Apply the selected components in the target GNOME session and check the result:

```bash
bash install.sh --select move_hotkey,resize_hotkey
bash install.sh --detect
```

The Ubuntu 24.04.5 GNOME 46 X11 workstation VM detected the selected defaults and an active move/resize extension.

A standalone GNOME Shell extension that adds two pointer-driven, hold-to-act
window hotkeys, plus a one-shot launcher that opens a terminal and sorts it into
place:

- **Move (`<Alt><Super>W`)** — hold the chord and the focused window follows the
  pointer. The drag ends the moment you release Super (a left-button click also
  ends it). The window is clamped inside the monitor work area.
- **Resize (`<Alt><Super>E`)** — hold the chord and the focused window scales
  about its pinned center from its current size. Moving the pointer farther from
  the center enlarges the window, and moving it back toward the center shrinks it,
  on both axes at once. Scaling ends when you release Super (a mouse click or
  Escape also ends it).
- **Open kitty and sort (`<Super><`)** — press once to open a `kitty` terminal,
  wait briefly for it to map, then trigger the window-sort (automatic tiling)
  hotkey so the new terminal is tiled with the other kitty windows instead of
  having to be focused from the taskbar. `<` is the `less` key — the key left of
  `Z` on Nordic layouts. This is a GNOME custom keybinding that runs a helper
  script (not a pointer gesture), so it needs no GNOME Shell reload.

The extension itself is the **always-installed core**: it is installed and
enabled no matter which hotkeys you select, with no implicit accelerator owned by
the core. Each hotkey is an **optional, default-on, fully customizable module** —
you pick the accelerator and the installer only frees the GNOME defaults that
collide with the chord you actually chose.

Both features were previously part of the `linux_hotkey_setup`
`monitor-window-hotkeys@local` extension and now live here so they can be
installed on their own. `linux_hotkey_setup` installs this repository by default
when it sits beside it in the projects directory.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11 — the workstation VM used for verification.
- GNOME Shell 45–50 (extension `metadata.json`) and `xdotool` on X11 for the pointer-driven tools

## Repository dependencies

This repository installs and runs **standalone** — it has **no** dependency on
any other setup repository. It is *consumed by* `linux_hotkey_setup`, which
installs it by default when it sits beside it in the projects directory; that is
a one-way relationship and does not create a dependency in this direction.

[Linux Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling) supplies the optional tiling action used by the Kitty launcher. [Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) provides numbered monitor movement.

## Technology Stack

- A GNOME Shell extension (`extension.js`) implementing the two hold-to-act
  pointer gestures and their lifecycle.
- A helper script (`scripts/open-kitty-and-sort.sh`) bound to a GNOME custom
  keybinding that launches `kitty` and triggers the window-sort hotkey.
- A Bash installer built on the shared component framework
  (`linux_installation_scripts_functions`), following the root-optional
  (sudo-free) installer pattern.

## Installation

```bash
bash install.sh        # interactive on a terminal, else the default-on set
sudo bash install.sh   # also supported (used by the clean-install chain)
```

The extension core (files + compiled gsettings schema, enabled) installs into
`~/.local/share/gnome-shell/extensions/window-move-resize@local` regardless of
which hotkeys you select. An install or reconfigure run updates only the selected
hotkeys and frees GNOME default bindings that collide with their accelerators.
Unselected component bindings remain unchanged; uninstall removes the selected
bindings.

After installation, log out and back in before testing GNOME Shell extension
changes. Do not reload GNOME Shell extensions from an active Wayland session.

### Selecting components

The installer exposes each hotkey as an independently selectable component
through the shared framework:

```bash
bash install.sh --list-components     # id<TAB>label<TAB>default (side-effect free)
bash install.sh --default             # install the default-on set, no prompts
bash install.sh --all                 # install every component, no prompts
bash install.sh --select move_hotkey  # install exactly these component ids
bash install.sh --help                # full usage
```

| Component id             | Hotkey                                     | Default          |
| ------------------------ | ------------------------------------------ | ---------------- |
| `move_hotkey`            | Move active window with pointer            | `alt+super+w`    |
| `resize_hotkey`          | Resize active window from center           | `alt+super+e`    |
| `open_kitty_sort_hotkey` | Open kitty terminal and auto-sort windows  | `super+less` (`<`) |

## Configuration

### Choosing your own hotkeys

Each hotkey is fully customizable. Describe a chord with the friendly
`modifier+key` syntax — join the parts with `+`, for example `control+t`,
`super+u`, or `alt+super+w`. Accepted modifiers are `control`/`ctrl`, `alt`,
`super`/`win`, and `shift`.

- **Non-interactively** (and for the clean-install chain), set the per-hotkey
  environment variable:

  ```bash
  HWT_MOVE_HOTKEY=control+t HWT_RESIZE_HOTKEY=alt+shift+r \
    HWT_OPEN_KITTY_SORT_HOTKEY=super+comma bash install.sh --default
  ```

- **On a terminal**, the installer prompts for each selected hotkey and shows the
  default; press Enter to keep it.

The installer converts your spec to the GTK accelerator form and writes it to the
extension schema, then frees only the GNOME default bindings that collide with
the chord you chose.

### Adjusting a binding later

The two pointer hotkeys live in the extension schema
`org.gnome.shell.extensions.window-move-resize` (source:
`schemas/org.gnome.shell.extensions.window-move-resize.gschema.xml`). Note the
schema ships with **empty defaults** (`[]` for both
`drag-active-window-with-pointer` and `scale-active-window-from-center`) — the
shown defaults `alt+super+w` / `alt+super+e` are written by the installer, so a
manual `gsettings reset` clears them and the gestures stop until you set them
again. Override them per user at any time:

```bash
gsettings set org.gnome.shell.extensions.window-move-resize \
  scale-active-window-from-center "['<Alt><Super>R']"
```

The **open-kitty-and-sort** hotkey is a GNOME custom keybinding instead, so it is
adjusted (and takes effect live, with no Shell reload) via the relocatable
media-keys schema:

```bash
p=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/open-kitty-sort/
gsettings set org.gnome.settings-daemon.plugins.media-keys.custom-keybinding:$p \
  binding "'<Super>less'"
```

The helper script it runs (`~/.local/bin/open-kitty-and-sort.sh`) opens `kitty`,
pins the new window to the workspace that was active when the hotkey fired (so it
never lands on a different workspace), waits up to `HWT_OPEN_KITTY_SORT_DELAY`
seconds (default `2`) for the new window to map, then simulates the window-sort
hotkey. With `xdotool` (X11) it polls for the new kitty window and fires the sort
the instant it appears — the 2 s is only the upper bound, not a fixed delay. The
sort accelerator is resolved from `HWT_OPEN_KITTY_SORT_HOTKEY`, else the
`automatic-window-tiling@local` extension's configured binding (preferring the
plain non-Alt combo, which always sorts windows by their ID top-left to
top-right; the Alt combos are the extension's legacy cycling order), else
`<Super>t`.
Simulation uses `xdotool` when available (X11); without a key simulator the
terminal still opens and the sort is skipped with a logged message (for example
on a clean Wayland install — install `ydotool` with uinput access there to enable
the auto-sort). The helper script and support libs deploy to
`~/.local/bin/open-kitty-and-sort.sh` and
`~/.local/share/linux_hotkey_window_tools/lib/`.

### System settings the installer touches

- `org.gnome.shell enabled-extensions` gains `window-move-resize@local`;
  `org.gnome.shell disable-user-extensions` is set to `false` unless
  `HWT_DISABLE_USER_EXTENSIONS=off`.
- The open-kitty-sort custom keybinding at
  `/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/open-kitty-sort/`
  (keys `name`/`command`/`binding`, default binding `<Super>less`), registered
  in the `custom-keybindings` list.
- Conflict release scans `gsettings list-recursively` over
  `org.gnome.desktop.wm.keybindings`, `org.gnome.shell.keybindings`,
  `org.gnome.mutter.keybindings`, `org.gnome.mutter.wayland.keybindings`, and
  `org.gnome.settings-daemon.plugins.media-keys`, and unbinds only the GNOME
  defaults that collide with your chosen chords.

### `hwt-tools` CLI reference

Installed to `~/.local/bin/hwt-tools`:

| Subcommand | Effect |
| --- | --- |
| `hwt-tools gsettings-strv append\|remove <value>` | Edit a gsettings string array (`HWT_CURRENT="['a']" …`). |
| `hwt-tools accelerator <modifier+…+key>` | Convert a friendly spec (`alt+super+w`) to a GTK accelerator (`<Alt><Super>W`). |
| `hwt-tools conflicts <target-accelerator>` | List GNOME bindings colliding with the target. |
| `hwt-tools conflict-candidates` | List all scannable binding candidates. |
| `hwt-tools tiling resolve\|xdotool-spec\|convert <accel>\|trigger` | Resolve the automatic-window-tiling sort accelerator, convert it to an xdotool spec, or trigger the sort via xdotool. |

Other environment overrides: `HWT_VM_TEST=1` for the live X11 resize check,
`HWT_OPEN_KITTY_SORT_DELAY` (default 2 s), `HWT_OPEN_KITTY_SORT_HOTKEY` (fallback
chain: env → `automatic-window-tiling@local` binding → `<Super>t`).

## Environment variables

All environment variables owned by this repository use the `HWT_` prefix.
Installer-time knobs are read from the environment by `install.sh` /
`lib/hotkey_tools.sh`; the ones marked "runtime" are read by the helper scripts
the installer deploys to the user's `~/.local/bin`. The installer does not
write these variables into shell rc files or systemd units (hotkeys are stored
in GSettings), so there is nothing to overwrite on the user's system.

| Variable | Meaning | Default | Read / written where |
|---|---|---|---|
| `HWT_MOVE_HOTKEY` | Pointer window-move hotkey (friendly `modifier+key`) | `alt+super+w` | `lib/hotkey_tools.sh` (`configure_move_hotkey`), `install.sh`, `installer/components.sh` |
| `HWT_RESIZE_HOTKEY` | Center-scale window-resize hotkey | `alt+super+e` | `lib/hotkey_tools.sh` (`configure_resize_hotkey`), `install.sh`, `installer/components.sh` |
| `HWT_OPEN_KITTY_SORT_HOTKEY` | Hotkey for the "open kitty and sort" custom keybinding; also the runtime fallback read by the deployed script | `super+less` (`<Super>t`) | `lib/hotkey_tools.sh`, `lib/automatic_window_tiling.sh`, `scripts/open-kitty-and-sort.sh`, `src/tiling.rs` |
| `HWT_OPEN_KITTY_SORT_DELAY` | Max seconds the deployed script waits for the new kitty window before sorting (runtime) | `2` | `scripts/open-kitty-and-sort.sh` |
| `HWT_DISABLE_USER_EXTENSIONS` | Installer knob: `on` writes `org.gnome.shell disable-user-extensions false`, `off` skips the write | `on` | `lib/hotkey_tools.sh` (`due_write_disable_user_extensions`) |
| `HWT_CURRENT` | Current gsettings string-array value for `hwt-tools gsettings-strv append\|remove` | unset (`[]`) | `lib/hotkey_tools.sh`, read: `src/gsettings_strv.rs` |
| `HWT_LOG_DIR` | Directory for the `hwt-tools` log file | `<repo>/.log` | read: `src/logging.rs` |
| `HWT_INSTALL_LOG_DIR` | Installer log directory | `<repo>/.log` | `lib/bash_logging.sh` |
| `HWT_INSTALL_LOG_FILE` | Installer log file | `$HWT_INSTALL_LOG_DIR/install.log` | `lib/bash_logging.sh` |
| `HWT_BIN` | Prebuilt `hwt-tools` binary path (skips the build) | unset (build on demand) | `lib/hwt_bin.sh`, `lib/hotkey_tools.sh` |
| `HWT_TOOLS_BIN` | Runtime path of the deployed `hwt-tools` in the sort helper | `~/.local/share/linux_hotkey_window_tools/lib/hwt-tools` | `lib/automatic_window_tiling.sh` |
| `HWT_RUST_IMAGE` | Docker image used to build `hwt-tools` | `rust:1.99.1-bookworm` | `scripts/build_hwt_tools.sh` |
| `HWT_VM_TEST` | Set to `1` only inside the disposable X11 test VM for the live resize check | unset | `tests/check_vm_resize.py` |

## Project Structure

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
- `scripts/open-kitty-and-sort.sh` — runtime helper bound to the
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

## Deployment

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

## Detect, reconfigure, and uninstall

This installer tracks what it has installed and can re-apply or remove it, so you
can refresh configuration after a repo update or cleanly back a feature out.

```bash
bash install.sh --detect            # show each component as installed|absent
bash install.sh --reconfigure a,b   # re-apply (idempotent) these component ids
bash install.sh --uninstall a,b     # uninstall these component ids
```

In the interactive menu (run `bash install.sh` on a terminal, or via the master
installer), already-installed components show a green `✓`. Select one with
**space** to **reconfigure** it (`~`), press **`u`** to mark it for **uninstall**
(`✗`), or press **`r`** to reconfigure every installed component at once. Detection
uses a live check where deterministic and otherwise an install receipt under
`${XDG_STATE_HOME:-~/.local/state}/isc/receipts/`; a component without a reversal
step simply clears that receipt on uninstall.

## Disclaimer

This software is provided under the MIT License on an **“as is”** basis, without warranties of any kind. To the maximum extent permitted by applicable law, the authors and copyright holders shall not be liable for any claims, damages, losses, or other liability arising from the use of this software.

You are solely responsible for determining whether this software is suitable, safe, lawful, and appropriate for your intended use. Unless explicitly stated otherwise, this project is general-purpose software and is not designed, tested, certified, or approved for safety-critical, medical, automotive, aviation, industrial-control, life-support, cybersecurity-critical, financial-critical, or other high-risk use cases.

The authors and copyright holders make no guarantees regarding security, reliability, availability, correctness, compliance, non-infringement, or fitness for any particular purpose.

This notice is intended to clarify the nature of the project and does not impose additional restrictions beyond the MIT License.

## GNOME pointer move and resize FAQ

### How do I move a focused window with the pointer?

Hold Alt+Super+W and move the pointer. Release Super to finish moving the window.

### How do I resize around the window center?

Hold Alt+Super+E. The window keeps its size until you move the pointer. Move
right or down to grow along that axis, then back toward the center to shrink.
Release Super when the window is the size you want.

### Can I configure my own move and resize shortcuts?

Use the component menu or set the documented `HWT_MOVE_HOTKEY` and `HWT_RESIZE_HOTKEY` overrides. Reconfigure the relevant component to apply only that binding.

### What does the Kitty launcher do?

It opens Kitty on the workspace that was active when you used the shortcut. The script can then invoke the separately installed automatic tiling action.

### How do I list or check the three components?

Use `bash install.sh --list-components` to see the binding choices. `bash install.sh --detect` reports installed state.

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` selects no optional components; a defined mandatory core
or installation preflight still runs. `--uninstall ""` is a no-op. Unknown or
duplicate IDs, missing operands and conflicting modes reject before component
installation/removal. Help, discovery, detection and export perform no installation.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select move_hotkey
bash install.sh --detect
bash install.sh --uninstall move_hotkey
```
