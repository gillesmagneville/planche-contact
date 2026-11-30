# -*- coding: utf-8 -*-
"""
`debian/postrm`: when the package is removed, Nautilus is restarted so that the
"Open in Planche-Contact" entry disappears at once (as `postinst` restarts it
at installation to make the entry appear).

The script is run for real, with `sh`, against stand-in programs (`dpkg`,
`pgrep`, `nautilus`, `gtk-update-icon-cache`) placed first in the PATH: they
record how they were called, so that nothing touches the machine running the
tests.
"""

import os
import stat
import subprocess
from pathlib import Path

import pytest

POSTRM = Path(__file__).resolve().parent.parent / "debian" / "postrm"


def _make_stub(directory: Path, name: str, exit_code: int = 0) -> None:
    """A program that appends its name and arguments to `calls.log` and exits
    with `exit_code`."""
    stub = directory / name
    stub.write_text(
        "#!/bin/sh\n"
        f'echo "{name} $*" >> "{directory}/calls.log"\n'
        f"exit {exit_code}\n",
        encoding="utf-8",
    )
    stub.chmod(stub.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def _run_postrm(tmp_path, action, *, nautilus_running=True, nautilus_python=True,
                nautilus_installed=True, env_language=None):
    """Runs `postrm <action>`; returns (completed process, program calls)."""
    stubs = tmp_path / "bin"
    stubs.mkdir()
    _make_stub(stubs, "gtk-update-icon-cache")
    _make_stub(stubs, "dpkg", 0 if nautilus_python else 1)
    _make_stub(stubs, "pgrep", 0 if nautilus_running else 1)
    if nautilus_installed:
        _make_stub(stubs, "nautilus")

    env = {
        # The stand-ins first; the system directories only for `sh` itself.
        "PATH": f"{stubs}:/usr/bin:/bin",
        "HOME": str(tmp_path),
    }
    if env_language is not None:
        env["LANG"] = env_language
    result = subprocess.run(
        ["/bin/sh", str(POSTRM), action],
        env=env, capture_output=True, text=True, encoding="utf-8", timeout=30,
    )
    log = stubs / "calls.log"
    calls = log.read_text(encoding="utf-8").splitlines() if log.exists() else []
    return result, calls


def test_the_script_is_valid_shell_and_executable():
    assert subprocess.run(["/bin/sh", "-n", str(POSTRM)]).returncode == 0
    assert os.access(POSTRM, os.X_OK), "debian/postrm must stay executable"


@pytest.mark.parametrize("action", ["remove", "purge"])
def test_removal_restarts_nautilus(tmp_path, action):
    result, calls = _run_postrm(tmp_path, action)
    assert result.returncode == 0
    assert "nautilus -q" in calls
    assert "Open in Planche-Contact" in result.stdout


@pytest.mark.parametrize("action", ["upgrade", "failed-upgrade", "abort-install", "disappear"])
def test_other_actions_leave_nautilus_alone(tmp_path, action):
    # On an upgrade the postinst of the new version restarts Nautilus itself.
    result, calls = _run_postrm(tmp_path, action)
    assert result.returncode == 0
    assert calls == []
    assert result.stdout == ""


def test_nothing_to_restart_when_nautilus_is_not_running(tmp_path):
    result, calls = _run_postrm(tmp_path, "remove", nautilus_running=False)
    assert result.returncode == 0
    assert "nautilus -q" not in calls
    assert result.stdout == ""


def test_nothing_to_restart_without_nautilus_python(tmp_path):
    # The extension was never loaded: restarting Nautilus would change nothing.
    result, calls = _run_postrm(tmp_path, "remove", nautilus_python=False)
    assert result.returncode == 0
    assert "nautilus -q" not in calls
    assert result.stdout == ""


def test_removal_succeeds_when_nautilus_is_not_installed(tmp_path):
    result, calls = _run_postrm(tmp_path, "remove", nautilus_installed=False)
    assert result.returncode == 0
    assert result.stdout == ""


def test_the_icon_cache_is_still_refreshed_on_removal(tmp_path):
    _result, calls = _run_postrm(tmp_path, "remove")
    assert any(call.startswith("gtk-update-icon-cache") for call in calls)


@pytest.mark.parametrize("language, expected", [
    ("fr_FR.UTF-8", "Ouvrir dans Planche-Contact"),
    ("es_ES.UTF-8", "Abrir en Planche-Contact"),
    ("de_DE.UTF-8", "In Planche-Contact öffnen"),
    ("en_US.UTF-8", "Open in Planche-Contact"),
    ("C", "Open in Planche-Contact"),
    ("ja_JP.UTF-8", "Open in Planche-Contact"),
])
def test_message_follows_the_system_language(tmp_path, language, expected):
    result, _calls = _run_postrm(tmp_path, "remove", env_language=language)
    assert expected in result.stdout
