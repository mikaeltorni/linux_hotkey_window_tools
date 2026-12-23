# GNOME pointer move and resize configuration

[Back to the README](../README.md)

How to change each shortcut, plus every variable and GNOME setting the installer uses.

## Choose your own hotkeys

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

- **By pressing the keys**, set `ISC_HOTKEY_INTERACTIVE=1` in a terminal. The
  installer then asks you to press each shortcut. Without it, the installer
  applies the defaults and does not ask.

The installer converts your spec to the GTK accelerator form and writes it to the
extension schema, then frees only the GNOME default bindings that collide with
the chord you chose.

## Adjust a binding later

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
The hotkey is simulated with `xdotool`, which works on X11. Without `xdotool`
the terminal still opens and the sort is skipped with a logged message. There is
no `ydotool` support, so the sort step is not available on Wayland. The helper script and support libs deploy to
`~/.local/bin/open-kitty-and-sort.sh` and
`~/.local/share/linux_hotkey_window_tools/lib/`.

## GNOME settings the installer changes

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

## `hwt-tools` command reference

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
