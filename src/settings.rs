//! GNOME settings changes made while installing and removing hotkeys.
//!
//! The installer runs these commands as the desktop user, so each `gsettings`
//! call reaches that user's session.

use std::process::{Command, Stdio};
use std::thread;

use crate::accelerator::normalize_accelerator;
use crate::conflicts::{candidate_rows, iter_conflicts};
use crate::gsettings_strv::{append_strv, format_strv, remove_strv};
use crate::logging;

const EXTENSION_SCHEMA: &str = "org.gnome.shell.extensions.window-move-resize";
const MEDIA_KEYS_SCHEMA: &str = "org.gnome.settings-daemon.plugins.media-keys";
const CUSTOM_LIST_KEY: &str = "custom-keybindings";
const CUSTOM_SCHEMA: &str = "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";
/// Schemas whose default shortcuts can shadow a chosen hotkey.
const KEYBINDING_SCHEMAS: [&str; 5] = [
    "org.gnome.desktop.wm.keybindings",
    "org.gnome.shell.keybindings",
    "org.gnome.mutter.keybindings",
    "org.gnome.mutter.wayland.keybindings",
    MEDIA_KEYS_SCHEMA,
];
const USAGE: &str = "Usage: hwt-tools settings bind <schema-dir> <key> <accelerator>
       hwt-tools settings bind-command <path> <name> <command> <accelerator>
       hwt-tools settings unbind-command <path>
       hwt-tools settings enable-extension <id>
       hwt-tools settings candidates";

/// Read from gsettings, treating a missing schema or key as no output.
///
/// Parameters: args - gsettings arguments.
/// Returns: standard output, or `None` when the command failed.
fn read(args: &[&str]) -> Option<String> {
    logging::debug(format!("read args={args:?}"));
    let output = Command::new("gsettings")
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned());
    logging::debug(format!("read -> {output:?}"));
    output
}

/// Run a gsettings change; gsettings explains failures on standard error.
///
/// Parameters: args - gsettings arguments.
/// Returns: nothing, or an error naming the failed command.
fn write(args: &[&str]) -> Result<(), String> {
    logging::info(format!("write args={args:?}"));
    let succeeded = Command::new("gsettings")
        .args(args)
        .status()
        .is_ok_and(|status| status.success());
    logging::debug(format!("write -> {succeeded}"));
    if succeeded {
        Ok(())
    } else {
        Err(format!("gsettings {} failed", args.join(" ")))
    }
}

/// Add a value to a string-array setting without duplicating it.
///
/// Parameters: schema - settings schema; key - array key; value - entry to add.
/// Returns: nothing, or the write error.
fn append(schema: &str, key: &str, value: &str) -> Result<(), String> {
    logging::debug(format!("append schema={schema} key={key} value={value}"));
    let current = read(&["get", schema, key]);
    let updated = format_strv(&append_strv(current.as_deref(), value));
    write(&["set", schema, key, &updated])
}

/// Drop a value from a string-array setting.
///
/// Parameters: schema - settings schema; key - array key; value - entry to drop.
/// Returns: nothing, or the write error.
fn remove(schema: &str, key: &str, value: &str) -> Result<(), String> {
    logging::debug(format!("remove schema={schema} key={key} value={value}"));
    let current = read(&["get", schema, key]);
    let updated = format_strv(&remove_strv(current.as_deref(), value));
    write(&["set", schema, key, &updated])
}

/// List every scanned schema's settings, reading the schemas at the same time.
///
/// Parameters: none.
/// Returns: each schema with its `<schema> <key> <value>` rows, in scan order.
fn list_keybindings() -> Vec<(&'static str, String)> {
    logging::debug("list_keybindings parameters=none");
    let listed = thread::scope(|scope| {
        let reads = KEYBINDING_SCHEMAS.map(|schema| {
            (
                schema,
                scope.spawn(move || read(&["list-recursively", schema])),
            )
        });
        reads
            .into_iter()
            .map(|(schema, rows)| (schema, rows.join().ok().flatten().unwrap_or_default()))
            .collect::<Vec<_>>()
    });
    logging::debug(format!("list_keybindings -> {} schemas", listed.len()));
    listed
}

/// Free the GNOME defaults that use an accelerator, so the new hotkey is not shadowed.
///
/// Parameters: accel - accelerator to free.
/// Returns: nothing, or an error for an invalid accelerator. A default that
/// cannot be changed is only reported by gsettings.
fn release_conflicts(accel: &str) -> Result<(), String> {
    logging::debug(format!("release_conflicts accel={accel}"));
    let target = normalize_accelerator(accel)?;
    for (schema, listing) in list_keybindings() {
        let prefix = format!("{schema} ");
        let rows: Vec<String> = listing
            .lines()
            .map(|line| line.strip_prefix(&prefix).unwrap_or(line).to_string())
            .collect();
        for (key, stored) in iter_conflicts(&rows, &target) {
            println!("\n==> Freeing GNOME default {schema} {key} which collides with {accel}");
            if let Err(error) = remove(schema, &key, &stored) {
                logging::warn(error);
            }
        }
    }
    logging::debug("release_conflicts -> Ok");
    Ok(())
}

/// Bind one of the extension's own hotkeys.
///
/// Parameters: schema_dir - compiled extension schemas; key - hotkey setting; accel - accelerator.
/// Returns: nothing, or the first error; an invalid accelerator changes nothing.
fn bind(schema_dir: &str, key: &str, accel: &str) -> Result<(), String> {
    logging::debug(format!(
        "bind schema_dir={schema_dir} key={key} accel={accel}"
    ));
    normalize_accelerator(accel)?;
    let value = format_strv(&[accel.to_string()]);
    // The compiled directory resolves the key before GNOME Shell reloads.
    write(&[
        "--schemadir",
        schema_dir,
        "set",
        EXTENSION_SCHEMA,
        key,
        &value,
    ])?;
    release_conflicts(accel)
}

/// Register a GNOME custom shortcut that runs a command.
///
/// Parameters: path - custom keybinding path; name - shown name; command - program to run;
/// accel - accelerator.
/// Returns: nothing, or the first error; an invalid accelerator changes nothing.
fn bind_command(path: &str, name: &str, command: &str, accel: &str) -> Result<(), String> {
    logging::debug(format!(
        "bind_command path={path} name={name} command={command} accel={accel}"
    ));
    normalize_accelerator(accel)?;
    append(MEDIA_KEYS_SCHEMA, CUSTOM_LIST_KEY, path)?;
    let schema = format!("{CUSTOM_SCHEMA}:{path}");
    for (key, value) in [("name", name), ("command", command), ("binding", accel)] {
        write(&["set", &schema, key, value])?;
    }
    release_conflicts(accel)
}

/// Remove a GNOME custom shortcut, ignoring parts that are already gone.
///
/// Parameters: path - custom keybinding path.
/// Returns: nothing.
fn unbind_command(path: &str) -> Result<(), String> {
    logging::debug(format!("unbind_command path={path}"));
    let schema = format!("{CUSTOM_SCHEMA}:{path}");
    let mut results = vec![remove(MEDIA_KEYS_SCHEMA, CUSTOM_LIST_KEY, path)];
    results.extend(["name", "command", "binding"].map(|key| write(&["reset", &schema, key])));
    for error in results.into_iter().filter_map(Result::err) {
        logging::warn(error);
    }
    logging::debug("unbind_command -> Ok");
    Ok(())
}

/// Print every scanned shortcut as `<schema> <key><TAB><accelerator>`.
///
/// Parameters: none.
/// Returns: nothing.
fn candidates() -> Result<(), String> {
    logging::debug("candidates parameters=none");
    for (_, listing) in list_keybindings() {
        for row in candidate_rows(&listing) {
            println!("{row}");
        }
    }
    logging::debug("candidates -> Ok");
    Ok(())
}

/// CLI: `settings bind|bind-command|unbind-command|enable-extension|candidates`.
///
/// Parameters: args - subcommand and its values.
/// Returns: 0 on success, 1 when a change failed, 2 for wrong usage.
pub fn run(args: &[String]) -> i32 {
    logging::debug(format!("settings args={args:?}"));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["bind", schema_dir, key, accel] => bind(schema_dir, key, accel),
        ["bind-command", path, name, command, accel] => bind_command(path, name, command, accel),
        ["unbind-command", path] => unbind_command(path),
        ["enable-extension", id] => append("org.gnome.shell", "enabled-extensions", id),
        ["candidates"] => candidates(),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    let code = match result {
        Ok(()) => 0,
        Err(error) => {
            logging::error(&error);
            eprintln!("{error}");
            1
        }
    };
    logging::debug(format!("settings -> {code}"));
    code
}
