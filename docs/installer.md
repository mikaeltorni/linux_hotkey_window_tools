# Installer commands and component selection

[Back to the README](../README.md)

## Install behavior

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

## Component selection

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

## What the installer changes

| What | Where |
| --- | --- |
| The GNOME extension, installed whichever shortcuts you choose | `~/.local/share/gnome-shell/extensions/window-move-resize@local` |
| Kitty shortcut script (`open_kitty_sort_hotkey` only) | `~/.local/bin/open-kitty-and-sort.sh` |
| Kitty shortcut support files (`open_kitty_sort_hotkey` only) | `~/.local/share/linux_hotkey_window_tools/lib/` |
| Shortcuts and the list of enabled extensions | Your GNOME settings. See [every setting](configuration.md#gnome-settings-the-installer-changes). |
| Which components are installed | `~/.local/state/isc/receipts/` |

The installer also turns on GNOME's switch for user extensions, unless you set `HWT_DISABLE_USER_EXTENSIONS=off`. It clears GNOME shortcuts that use the same keys as the ones you choose.

You do not need `sudo`. The installer does not install system packages, `kitty` or `xdotool`; install those yourself if you want the Kitty shortcut. Log out and back in after the first install and after updates.

## Update

```bash
git pull
bash install.sh --detect
bash install.sh --reconfigure move_hotkey,resize_hotkey
```

List the components you use in the last command, then log out and back in. Set custom shortcuts again in front of the command, for example `HWT_MOVE_HOTKEY=control+t`; otherwise they return to their defaults.

## Remove everything

`--uninstall` clears the shortcuts but leaves the extension in place. To remove both:

```bash
bash install.sh --uninstall move_hotkey,resize_hotkey,open_kitty_sort_hotkey
gnome-extensions disable window-move-resize@local
rm -r ~/.local/share/gnome-shell/extensions/window-move-resize@local
rm -rf ~/.local/share/linux_hotkey_window_tools
```

Log out and back in to finish. You can then delete the checkout.

GNOME shortcuts that the installer cleared are not restored. To get one back, reset it with `gsettings reset SCHEMA KEY`, using a name from [the schemas the installer checks](configuration.md#gnome-settings-the-installer-changes).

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
