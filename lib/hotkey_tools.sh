#!/usr/bin/env bash
# hotkey_tools.sh - install library for the window move/resize extension.
#
# Sourced by install.sh after the shared component framework (run_as_target, msg,
# need_cmd, is_root, isc_capture_hotkey) and the install_log_* helpers. It copies
# files and routes components; `hwt-tools settings` changes the GNOME shortcuts.
#
# The extension itself is the core: it installs and is enabled no matter which
# hotkeys the user selects. Each hotkey is an optional component with a
# configure_*, detect_* and uninstall_* function named in installer/components.sh.

EXTENSION_ID="window-move-resize@local"
SCHEMA_ID="org.gnome.shell.extensions.window-move-resize"
GSCHEMA_FILE="org.gnome.shell.extensions.window-move-resize.gschema.xml"

# This library's directory, used to find the extension's source files.
HOTKEY_TOOLS_LIB_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Populated by install_extension_core: the installed extension directory and the
# compiled schema directory the configure_* functions point gsettings at.
EXTENSION_TARGET_DIR=""
EXTENSION_SCHEMA_DIR=""

# GNOME custom-keybinding owned by the open-kitty-and-sort component. Unlike
# the hold-to-act pointer gestures, this is a one-shot "launch kitty then sort"
# command: it is bound as a stock GNOME custom keybinding (a relocatable
# media-keys schema instance) that runs the helper script, NOT as a key on this
# extension's schema. The component (re)registers it when selected; the
# component's uninstall_* function removes it.
MEDIAKEYS_SCHEMA="org.gnome.settings-daemon.plugins.media-keys"
MEDIAKEYS_CUSTOM_KEY="custom-keybindings"
OPEN_KITTY_SORT_CUSTOM_PATH="/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/open-kitty-sort/"
OPEN_KITTY_SORT_CUSTOM_NAME="Open kitty and sort windows"
OPEN_KITTY_SORT_SCRIPT_NAME="open-kitty-and-sort.sh"
# Populated by install_open_kitty_sort_script: the deployed helper path the
# custom keybinding's command points at.
OPEN_KITTY_SORT_SCRIPT_TARGET=""

# hwt_settings - change or read GNOME settings as the target user.
# Arguments: `hwt-tools settings` arguments. Returns: its exit status; 1 when
# hwt-tools is unavailable.
hwt_settings() {
  ensure_hwt_bin || return 1
  install_log_info "hwt-tools settings $*"
  run_as_target "$HWT_BIN" settings "$@"
}

# due_write_disable_user_extensions — write
# `gsettings set org.gnome.shell disable-user-extensions false` for the target
# user, honoring the HWT_DISABLE_USER_EXTENSIONS installer env option: on (the
# default when unset) performs the write; off skips the write with a log line;
# any other value is rejected and nothing is written.
# Arguments: none.
# Returns: 0 when the write ran or was skipped; 2 when HWT_DISABLE_USER_EXTENSIONS
#   has an invalid value; otherwise the gsettings exit status.
due_write_disable_user_extensions() {
  local requested_state="${HWT_DISABLE_USER_EXTENSIONS:-on}"
  case "$requested_state" in
    on)
      run_as_target gsettings set org.gnome.shell disable-user-extensions false
      ;;
    off)
      install_log_info "HWT_DISABLE_USER_EXTENSIONS=off: skipping org.gnome.shell disable-user-extensions=false write"
      return 0
      ;;
    *)
      install_log_error "invalid HWT_DISABLE_USER_EXTENSIONS value '$requested_state' (expected on or off); nothing written"
      return 2
      ;;
  esac
}

# Install the extension files, compile its schema, and enable it. This is the
# always-run core: it does not depend on any selected hotkey component, so the
# extension is present and active even when the user deselects every hotkey.
# Arguments: none. Returns: 0 on success; 1 when glib-compile-schemas is absent;
#   the gsettings status when the disable-user-extensions write fails; 2 when
#   HWT_DISABLE_USER_EXTENSIONS has an invalid value.
install_extension_core() {
  local source_dir rc=0
  source_dir="$(cd "$HOTKEY_TOOLS_LIB_DIR/.." && pwd)"
  EXTENSION_TARGET_DIR="$TARGET_HOME/.local/share/gnome-shell/extensions/$EXTENSION_ID"
  EXTENSION_SCHEMA_DIR="$EXTENSION_TARGET_DIR/schemas"

  if ! need_cmd glib-compile-schemas; then
    install_log_error "glib-compile-schemas command is missing"
    msg "glib-compile-schemas is required (package: libglib2.0-bin)."
    return 1
  fi

  install_log_info "installing extension files to $EXTENSION_TARGET_DIR"
  msg "Installing $EXTENSION_ID extension core"
  install -d "$EXTENSION_SCHEMA_DIR"
  install -m 0644 \
    "$source_dir/extension.js" \
    "$source_dir/windowUtils.js" \
    "$source_dir/logger.js" \
    "$source_dir/metadata.json" \
    "$EXTENSION_TARGET_DIR/"
  install -m 0644 "$source_dir/schemas/$GSCHEMA_FILE" "$EXTENSION_SCHEMA_DIR/"
  glib-compile-schemas --strict "$EXTENSION_SCHEMA_DIR"
  if is_root; then
    install_log_info "fixing ownership of $EXTENSION_TARGET_DIR for $TARGET_USER"
    chown -R "$TARGET_USER:$TARGET_USER" "$EXTENSION_TARGET_DIR"
  fi

  install_log_info "enabling extension $EXTENSION_ID"
  due_write_disable_user_extensions || rc=$?
  if [ "$rc" -ne 0 ]; then
    install_log_error "install_extension_core: disable-user-extensions write failed (rc=$rc)"
    return "$rc"
  fi
  hwt_settings enable-extension "$EXTENSION_ID" || return 1
  # Best-effort in-place enable, dispatched in the BACKGROUND so it can never
  # block the installer. `gnome-extensions enable` is a synchronous D-Bus call
  # into GNOME Shell that can hang for minutes on a fresh install or an
  # unresponsive session. The extension is already persisted in
  # enabled-extensions above (a live Shell auto-loads it; otherwise it activates
  # on next login), so fire the live enable detached and time-boxed, with stdio
  # redirected so it never holds the installer's pipe open.
  install_log_info "dispatching background in-place enable for $EXTENSION_ID (applies live if the Shell is responsive, otherwise on next login)"
  run_as_target sh -c 'timeout 5 gnome-extensions enable "$1" >/dev/null 2>&1 </dev/null &' _ "$EXTENSION_ID" || true
  install_log_info "extension core installed"
}

# hwt_conflict_candidates - print "schema key<TAB>accelerator" lines for the
# shared capture UI's real-time conflict warnings.
hwt_conflict_candidates() {
  hwt_settings candidates 2>/dev/null || true
}

# resolve_hotkey_accelerator - choose a hotkey through the shared capture engine.
# The result goes to HOTKEY_ACCEL instead of stdout because the prompts and msg
# output of this step must still reach the user.
# Arguments: $1 - env var; $2 - default friendly spec; $3 - human label.
# Returns: 0 with HOTKEY_ACCEL set; 1 when the hotkey is empty.
resolve_hotkey_accelerator() {
  local env_var="$1" default_spec="$2" label="$3"
  HOTKEY_ACCEL="$(ISC_HOTKEY_CONFLICTS_FN=hwt_conflict_candidates \
    isc_capture_hotkey "$env_var" "$default_spec" "$label")"
  if [[ -z "$HOTKEY_ACCEL" ]]; then
    install_log_error "empty hotkey for $label"
    msg "No hotkey captured for $label; not binding this component."
    return 1
  fi
}

# apply_hotkey - resolve and bind a single extension hotkey.
# Arguments: $1 - schema key; $2 - env var; $3 - default friendly spec;
#            $4 - human label. Returns: 0 on success; 1 when it was not bound.
apply_hotkey() {
  local key="$1" env_var="$2" default_spec="$3" label="$4"
  resolve_hotkey_accelerator "$env_var" "$default_spec" "$label" || return 1
  msg "Binding $label to $HOTKEY_ACCEL"
  hwt_settings bind "$(hwt_schema_dir)" "$key" "$HOTKEY_ACCEL"
}

# configure_move_hotkey - install the pointer-driven window move hotkey.
# Customizable via HWT_MOVE_HOTKEY (friendly syntax); defaults to alt+super+w.
# Returns: the apply_hotkey status.
configure_move_hotkey() {
  apply_hotkey "drag-active-window-with-pointer" "HWT_MOVE_HOTKEY" \
    "${HWT_MOVE_HOTKEY:-alt+super+w}" "move active window with pointer"
}

# configure_resize_hotkey - install the pointer-driven window resize hotkey.
# Customizable via HWT_RESIZE_HOTKEY (friendly syntax); defaults to alt+super+e.
# Returns: the apply_hotkey status.
configure_resize_hotkey() {
  apply_hotkey "scale-active-window-from-center" "HWT_RESIZE_HOTKEY" \
    "${HWT_RESIZE_HOTKEY:-alt+super+e}" "resize active window from center"
}

###############################################################################
# Detection and uninstall (component lifecycle)
###############################################################################
# Each hotkey writes one accelerator key on the bundled extension's GSettings
# schema. A hotkey is "installed" when that schema is present (so the binding
# applies); uninstalling clears the accelerator (empty list) so the pointer
# action no longer has a shortcut. The mandatory extension deploy is core and is
# never removed by a component uninstall.

# hwt_schema_dir: resolve the deployed extension schema dir without relying on
# globals that are only set during the core install pass.
hwt_schema_dir() {
  printf '%s\n' "${TARGET_HOME:-$HOME}/.local/share/gnome-shell/extensions/$EXTENSION_ID/schemas"
}

# hwt_key_set: true when the extension schema key holds a non-empty accelerator.
hwt_key_set() {
  local key="$1" val
  val="$(run_as_target gsettings --schemadir "$(hwt_schema_dir)" \
    get "$SCHEMA_ID" "$key" 2>/dev/null || printf '[]')"
  [[ -n "$val" && "$val" != "[]" && "$val" != "@as []" ]]
}

# hwt_clear_key: clear an extension accelerator key (set to empty list).
hwt_clear_key() {
  run_as_target gsettings --schemadir "$(hwt_schema_dir)" \
    set "$SCHEMA_ID" "$1" "[]" 2>/dev/null || true
}

detect_move_hotkey()   { hwt_key_set "drag-active-window-with-pointer"; }
detect_resize_hotkey() { hwt_key_set "scale-active-window-from-center"; }

uninstall_move_hotkey()   { msg "Clearing move-window hotkey";   hwt_clear_key "drag-active-window-with-pointer"; }
uninstall_resize_hotkey() { msg "Clearing resize-window hotkey"; hwt_clear_key "scale-active-window-from-center"; }

###############################################################################
# Open kitty and sort windows (GNOME custom keybinding component)
###############################################################################
# Unlike the pointer move/resize hotkeys, this is a one-shot command: it opens
# kitty, waits briefly for the new window to map, then triggers the window-sort
# (automatic-window-tiling) hotkey so the terminal is tiled with the other kitty
# windows. It is bound as a stock GNOME custom keybinding that runs the helper
# `hwt-tools open-kitty-sort`, NOT as a key on this extension's
# schema, so it needs no GNOME Shell reload. The custom keybinding is
# (re)registered here when the component is selected; detect/uninstall remove
# it on demand.

# install_open_kitty_sort_script - deploy hwt-tools for the target user and link
# the hotkey's command in ~/.local/bin to it. Sets OPEN_KITTY_SORT_SCRIPT_TARGET.
# Returns: 0 on success; 1 when hwt-tools is unavailable.
install_open_kitty_sort_script() {
  local target="$TARGET_HOME/.local/bin/$OPEN_KITTY_SORT_SCRIPT_NAME"
  local lib_target="$TARGET_HOME/.local/share/linux_hotkey_window_tools/lib"

  ensure_hwt_bin || return 1
  install_log_info "installing open-kitty-and-sort helper to $target"
  msg "Installing open-kitty-and-sort helper script"
  install -d "$(dirname "$target")" "$lib_target"
  install -m 0755 "$HWT_BIN" "$lib_target/hwt-tools"
  ln -sfn "$lib_target/hwt-tools" "$target"
  if is_root; then
    chown -h "$TARGET_USER:$TARGET_USER" "$lib_target/hwt-tools" "$target"
  fi
  # Helpers deployed by earlier versions.
  rm -f "$lib_target/automatic_window_tiling.sh" "$lib_target/automatic_window_tiling.py" \
    "$lib_target/log_utils.py" "$lib_target/gsettings_strv.py"
  OPEN_KITTY_SORT_SCRIPT_TARGET="$target"
}

# configure_open_kitty_sort_hotkey - install the helper script and bind the
# launch-kitty-and-sort GNOME custom keybinding. The accelerator is resolved the
# same way as the pointer hotkeys (shared capture engine);
# default is super+less (the "<" key, left of Z on Nordic
# layouts). Only GNOME defaults that collide with the chosen accelerator are
# freed. Customizable via HWT_OPEN_KITTY_SORT_HOTKEY (friendly syntax).
# Returns: 0 on success; 1 when the hotkey is empty/invalid or the script is
# missing.
configure_open_kitty_sort_hotkey() {
  install_open_kitty_sort_script || return 1
  resolve_hotkey_accelerator HWT_OPEN_KITTY_SORT_HOTKEY "super+less" "open kitty and sort windows" || return 1
  msg "Binding open kitty and sort windows to $HOTKEY_ACCEL"
  hwt_settings bind-command "$OPEN_KITTY_SORT_CUSTOM_PATH" "$OPEN_KITTY_SORT_CUSTOM_NAME" \
    "$OPEN_KITTY_SORT_SCRIPT_TARGET" "$HOTKEY_ACCEL" || return 1
  # Informational (non-fatal): the helper script simulates the sort hotkey via
  # xdotool, which is not present on a clean install. Note it so the user knows
  # the auto-sort needs a key simulator while kitty still opens regardless.
  if ! need_cmd xdotool; then
    msg "Note: xdotool not found; open-kitty-and-sort will open kitty but skip the auto-sort until a key simulator is available."
  fi
}

# detect_open_kitty_sort_hotkey - true when the custom keybinding path is listed
# among the active media-keys custom-keybindings.
detect_open_kitty_sort_hotkey() {
  local current
  current="$(run_as_target gsettings get "$MEDIAKEYS_SCHEMA" "$MEDIAKEYS_CUSTOM_KEY" 2>/dev/null || printf '[]')"
  printf '%s' "$current" | grep -Fq "$OPEN_KITTY_SORT_CUSTOM_PATH"
}

# uninstall_open_kitty_sort_hotkey - remove the custom keybinding registration
# (path + relocatable keys) and delete the helper script (best-effort).
uninstall_open_kitty_sort_hotkey() {
  msg "Removing open-kitty-and-sort custom keybinding"
  hwt_settings unbind-command "$OPEN_KITTY_SORT_CUSTOM_PATH" || true
  rm -f "$TARGET_HOME/.local/bin/$OPEN_KITTY_SORT_SCRIPT_NAME" 2>/dev/null || true
}
