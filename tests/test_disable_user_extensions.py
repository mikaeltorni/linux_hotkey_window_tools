"""HWT_DISABLE_USER_EXTENSIONS env option gates the disable-user-extensions write.

lib/hotkey_tools.sh writes `gsettings set org.gnome.shell
disable-user-extensions false` through due_write_disable_user_extensions:
unset/on performs the write (current behavior), off skips it with a log line,
and any other value is rejected with exit status 2 and no write.
"""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

SCRIPT = r'''set -uo pipefail
SCRIPT_DIR="$1"
HWT_INSTALL_LOG_DIR="$4"
HWT_INSTALL_LOG_FILE="$4/install.log"
source "$1/lib/bash_logging.sh"
source "$1/lib/hotkey_tools.sh"
TARGET_HOME="$2"
TARGET_USER="$(id -un)"
CALL_LOG="$3"
run_as_target() { printf '%s\n' "$*" >>"$CALL_LOG"; [ "${STUB_RC:-0}" -eq 0 ]; }

: >"$CALL_LOG"
rc=0
due_write_disable_user_extensions || rc=$?
printf 'helper_default_rc=%s\n' "$rc"
printf 'helper_default_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
HWT_DISABLE_USER_EXTENSIONS=on due_write_disable_user_extensions || rc=$?
printf 'helper_on_rc=%s\n' "$rc"
printf 'helper_on_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
HWT_DISABLE_USER_EXTENSIONS=off due_write_disable_user_extensions || rc=$?
printf 'helper_off_rc=%s\n' "$rc"
printf 'helper_off_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"

: >"$CALL_LOG"
rc=0
HWT_DISABLE_USER_EXTENSIONS=bogus due_write_disable_user_extensions || rc=$?
printf 'helper_bad_rc=%s\n' "$rc"
printf 'helper_bad_writes=%s\n' "$(grep -c 'disable-user-extensions' "$CALL_LOG" || true)"
'''


def _run_helper(
    tmp_path: Path,
    stub_rc: str = "0",
) -> subprocess.CompletedProcess[str]:
    """Run due_write_disable_user_extensions cases against lib/hotkey_tools.sh.

    Parameters: tmp_path - pytest temp dir holding the call log and install log;
    stub_rc - exit status the run_as_target stub returns.
    Returns: the completed bash process with captured streams.
    """
    print(f"tmp_path={tmp_path}, stub_rc={stub_rc}")
    home = tmp_path / "home"
    home.mkdir(exist_ok=True)
    call_log = tmp_path / "calls.log"
    call_log.write_text("")
    log_dir = tmp_path / "logs"
    env = os.environ.copy()
    env.pop("HWT_DISABLE_USER_EXTENSIONS", None)
    env["STUB_RC"] = stub_rc
    result = subprocess.run(
        ["bash", "-c", SCRIPT, "test", str(ROOT), str(home), str(call_log), str(log_dir)],
        capture_output=True,
        text=True,
        check=False,
        env=env,
    )
    print(result)
    return result


def _install_log(tmp_path: Path) -> str:
    """Read the captured install.log lines.

    Parameters: tmp_path - pytest temp dir holding the install log.
    Returns: the raw install.log contents.
    """
    print(f"tmp_path={tmp_path}")
    return (tmp_path / "logs" / "install.log").read_text(encoding="utf-8")


def test_env_option_gates_the_disable_user_extensions_write(tmp_path) -> None:
    """unset/on write, off skips with a log line, invalid is rejected with 2.

    Parameters: tmp_path - pytest temp dir. Returns: None.
    """
    print(f"parameters={tmp_path}")
    result = _run_helper(tmp_path)
    assert result.returncode == 0, result.stderr
    out = result.stdout
    assert "helper_default_rc=0" in out
    assert "helper_default_writes=1" in out
    assert "helper_on_rc=0" in out
    assert "helper_on_writes=1" in out
    assert "helper_off_rc=0" in out
    assert "helper_off_writes=0" in out
    assert "helper_bad_rc=2" in out
    assert "helper_bad_writes=0" in out
    log_text = _install_log(tmp_path)
    assert "HWT_DISABLE_USER_EXTENSIONS=off" in log_text
    assert "invalid HWT_DISABLE_USER_EXTENSIONS value 'bogus'" in log_text
    print(None)


def test_gsettings_failure_status_propagates(tmp_path) -> None:
    """A failing gsettings write surfaces its exit status (default on path).

    Parameters: tmp_path - pytest temp dir. Returns: None.
    """
    print(f"parameters={tmp_path}")
    result = _run_helper(tmp_path, stub_rc="1")
    assert result.returncode == 0, result.stderr
    assert "helper_default_rc=1" in result.stdout
    assert "helper_default_writes=1" in result.stdout
    print(None)


def test_install_core_routes_through_the_env_option() -> None:
    """install_extension_core must not write disable-user-extensions directly.

    Parameters: none. Returns: None.
    """
    print("parameters=none")
    source = (ROOT / "lib" / "hotkey_tools.sh").read_text(encoding="utf-8")
    assert "due_write_disable_user_extensions() {" in source
    assert "HWT_DISABLE_USER_EXTENSIONS" in source
    body = source[source.index("install_extension_core() {"):]
    body = body[: body.index("\n}\n")]
    assert "due_write_disable_user_extensions" in body
    direct = [
        line
        for line in body.splitlines()
        if "gsettings set" in line and "disable-user-extensions" in line
    ]
    assert direct == [], f"install_extension_core must not write the key directly: {direct}"
    print(None)
