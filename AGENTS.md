# Linux Hotkey Window Tools — AGENTS.md

## What this repository owns

A single GNOME Shell extension (`window-move-resize@local`) providing two
pointer-driven, hold-to-act window hotkeys, plus a one-shot launcher hotkey:

- `drag-active-window-with-pointer` (`<Alt><Super>W`) — move the focused window.
- `scale-active-window-from-center` (`<Alt><Super>E`) — resize the focused
  window about its pinned center.
- `open-kitty-sort` (`<Super>less`, the `<` key left of Z on Nordic layouts) —
  a GNOME custom keybinding (not an extension schema key) that runs
  `hwt-tools open-kitty-sort`: opens `kitty`, pins the new window to the
  workspace that was active when the hotkey fired (so it never lands on a
  different workspace), waits up to ~2s for the new window to map (polling with
  xdotool so the sort fires the instant it appears), then triggers the
  window-sort (automatic-window-tiling) hotkey so the new terminal is tiled with
  the other kitty windows. No GNOME Shell reload needed.

These were extracted from `linux_hotkey_setup`'s `monitor-window-hotkeys@local`
extension. Keep them standalone: this repo must install on its own with
`bash install.sh`, and `linux_hotkey_setup` delegates to this installer by
default.

## Installer architecture (core + selectable hotkeys)

The installer is component-based, built on the shared component framework
(`linux_installation_scripts_functions`). The generated, licensed
`.installer-support/` package keeps standalone installation independent of a
sibling checkout or private download; regenerate it from the framework owner:

- **Core (always installed):** `install_extension_core` in `lib/hotkey_tools.sh`
  copies the extension, compiles the schema, and enables the extension, so the
  extension is present no matter which hotkeys the user selects (including
  none). The core must never touch component-owned bindings: a narrower rerun
  (e.g. `--select`/`--reconfigure` of one hotkey) only (re)writes the bindings
  of the components it names. Removing a hotkey's binding is the framework's
  explicit uninstall path (`--uninstall`, or uninstall marks in the interactive
  menu), which calls the component's `uninstall_*` function.
- **Hotkeys (optional, default-on, customizable):** each hotkey is a component in
  `installer/components.sh` mapped to a `configure_*` function. Honor the shared
  framework subcommands (`--list-components`, `--select`, `--default`, `--all`,
  interactive menu); keep listing/help side-effect free (handled before the core
  install).
- **Customization:** accelerators come from the friendly `modifier+key` syntax
  via `hwt-tools accelerator`. Resolution order is per-hotkey env var
  (`HWT_MOVE_HOTKEY` / `HWT_RESIZE_HOTKEY` / `HWT_OPEN_KITTY_SORT_HOTKEY`) → interactive
  prompt on a TTY → built-in default, so automated/clean-install runs never
  block.
- **Conflict release:** `hwt-tools settings` normalizes accelerators
  (order- and case-insensitive) so only the GNOME defaults that genuinely
  collide with a *chosen* accelerator are freed. Do not hardcode a fixed
  unbinding list.

New user-visible features must be added as components here (default-on unless a
requirement makes them optional) so the owning `install.sh` reproduces them on a
clean machine.

## GNOME Shell reload requirements

Editing `extension.js`, `metadata.json`, or anything under `schemas/` requires
deploying the extension and reloading GNOME Shell before finishing so the live
Shell loads the new code. Follow the `linux-configuration` skill — the single
source of truth for GNOME reload safety: on X11, always run
`"$HOME/.local/bin/gnome-shell-reload"` (plays the audible warning beeps before
requesting an in-place restart; pre-approved without asking first), or report
the required logout/login on Wayland. Never skip the reload after deploying
extension edits, bypass the warning script, run `gnome-shell --replace`, log the
user out, or kill the Shell to force the change through.

Installer-side gsettings changes (`install.sh`) apply live on the next install
run; they do not need a Shell reload.

## Installer performance

For targeted window tool updates, use `bash install.sh --detect`
and verify prerequisite versions before reuse. If detection fails or a
prerequisite is missing, stale or uncertain, run its setup and verify again.
Honor explicit updates and reinstalls. Skip unrelated setup.

Batch compatible targets per Cargo workspace and profile in
one `cargo build --locked` invocation. Let Cargo schedule jobs and reuse
its cache. Show progress and lock waits on stderr, keeping stdout clean.
Measure link-time optimization costs before changing release settings.

Verify clean, repeated and overlapping installs in isolation. Inspect shared
build directories and final outputs. Simulate detection and build failures
to confirm stale artifacts cannot mask errors.
