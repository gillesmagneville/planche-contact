# -*- coding: utf-8 -*-
"""
Restarting Nautilus from the package scripts: `debian/postrm` restarts it when
the package is removed, so that the "Open in Planche-Contact" entry disappears
at once; `debian/postinst` does the same at installation, so that it appears
at once.

A package script runs as root, whose session bus is not the one of the person
who is logged in: a plain `nautilus -q` run by root talks to no Nautilus and
changes nothing (this was the defect: the script announced a restart that never
happened). Each running Nautilus must therefore be asked to quit AS ITS OWN
USER, with the environment of the running Nautilus.

The scripts are run for real, with `sh`, against stand-in programs (`dpkg`,
`ps`, `nautilus`, `runuser`...) placed first in the PATH: they record how they
were called, so that nothing touches the machine running the tests.
"""

import os
import re
import stat
import subprocess
from pathlib import Path

import pytest

DEBIAN = Path(__file__).resolve().parent.parent / "debian"
POSTRM = DEBIAN / "postrm"
POSTINST = DEBIAN / "postinst"

# A process number that no machine uses (above the usual maximum of 4194304).
ABSENT_PID = 4194999
OTHER_UID = 4242
USERS = {OTHER_UID: "alice", OTHER_UID + 1: "bob"}


def _write_stub(directory: Path, name: str, body: str) -> None:
    stub = directory / name
    stub.write_text("#!/bin/sh\n" + body, encoding="utf-8")
    stub.chmod(stub.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def _make_stubs(stubs: Path, *, nautilus_python=True, nautilus_installed=True,
                processes=(), quit_works=True, as_root=False):
    """The stand-in programs. `processes`: the (uid, pid) of the running
    Nautilus. `quit_works`: whether `nautilus -q` makes them stop."""
    d = stubs
    log = f'echo "$(basename "$0") $*" >> "{d}/calls.log"\n'

    def program(name, body="", exit_code=0):
        _write_stub(d, name, log + body + f"exit {exit_code}\n")

    program("gtk-update-icon-cache")
    program("dpkg", exit_code=0 if nautilus_python else 1)

    # `ps -C nautilus -o uid=,pid=` lists them, `ps -p PID -o pid=` says whether
    # one is still there (the list is `alive`, emptied when the quit works).
    (d / "alive").write_text("".join(f"{pid}\n" for _uid, pid in processes), encoding="utf-8")
    (d / "processes").write_text("".join(f"{uid} {pid}\n" for uid, pid in processes), encoding="utf-8")
    _write_stub(d, "ps", f'''
case "$*" in
    "-C nautilus"*)
        [ -s "{d}/processes" ] || exit 1
        cat "{d}/processes" ;;
    "-p "*)
        pid=$2
        grep -qx "$pid" "{d}/alive" || exit 1
        echo "$pid" ;;
esac
exit 0
''')

    quit_effect = f': > "{d}/alive"\n' if quit_works else ""
    if nautilus_installed:
        # What it was given: the arguments and the environment that matters.
        program("nautilus", (
            f'echo "env DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS '
            f'XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR DISPLAY=$DISPLAY HOME=$HOME" >> "{d}/calls.log"\n'
            + quit_effect))
    # No waiting in the tests.
    _write_stub(d, "sleep", "exit 0\n")

    if as_root:
        # Root, and a user (OTHER_UID) whose Nautilus is to be quit.
        id_cases = "".join(f'    "-nu {uid}") echo {name} ;;\n' for uid, name in USERS.items())
        _write_stub(d, "id", f'case "$*" in\n    "-u") echo 0 ;;\n{id_cases}    *) exit 1 ;;\nesac\n')
        getent_cases = "".join(
            f'    "passwd {uid}") echo "{name}:x:{uid}:{uid}::/home/{name}:/bin/sh" ;;\n'
            for uid, name in USERS.items())
        _write_stub(d, "getent", f'case "$*" in\n{getent_cases}    *) exit 2 ;;\nesac\n')
        # runuser -u USER -- COMMAND...: logs, then runs the command.
        program("runuser", 'shift 3\n"$@"\n')


def _run(script, args, tmp_path, *, env_language=None, **stub_options):
    stubs = tmp_path / "bin"
    stubs.mkdir()
    _make_stubs(stubs, **stub_options)
    env = {
        # The stand-ins first; the system directories for `sh` and its tools.
        "PATH": f"{stubs}:/usr/bin:/bin",
        "HOME": str(tmp_path),
    }
    if env_language is not None:
        env["LANG"] = env_language
    result = subprocess.run(
        ["/bin/sh", str(script), *args],
        env=env, capture_output=True, text=True, encoding="utf-8", timeout=60,
    )
    log = stubs / "calls.log"
    calls = log.read_text(encoding="utf-8").splitlines() if log.exists() else []
    return result, calls


def _run_postrm(tmp_path, action="remove", **options):
    options.setdefault("processes", [(os.getuid(), ABSENT_PID)])
    return _run(POSTRM, [action], tmp_path, **options)


def _quit_commands(calls):
    return [c for c in calls if c == "nautilus -q"]


def test_the_scripts_are_valid_shell_and_executable():
    for script in (POSTRM, POSTINST):
        assert subprocess.run(["/bin/sh", "-n", str(script)]).returncode == 0
        assert os.access(script, os.X_OK), f"debian/{script.name} must stay executable"


# ---------------------------------------------------------------- the actions

@pytest.mark.parametrize("action", ["remove", "purge"])
def test_removal_restarts_nautilus(tmp_path, action):
    result, calls = _run_postrm(tmp_path, action)
    assert result.returncode == 0
    assert _quit_commands(calls) == ["nautilus -q"]
    assert "was restarted to remove the \"Open in Planche-Contact\"" in result.stdout


@pytest.mark.parametrize("action", ["upgrade", "failed-upgrade", "abort-install", "disappear"])
def test_other_actions_leave_nautilus_alone(tmp_path, action):
    # On an upgrade the postinst of the new version restarts Nautilus itself.
    result, calls = _run_postrm(tmp_path, action)
    assert result.returncode == 0
    assert calls == []
    assert result.stdout == ""


def test_the_icon_cache_is_still_refreshed_on_removal(tmp_path):
    _result, calls = _run_postrm(tmp_path)
    assert any(call.startswith("gtk-update-icon-cache") for call in calls)


def test_nothing_to_restart_when_nautilus_is_not_running(tmp_path):
    result, calls = _run_postrm(tmp_path, processes=[])
    assert result.returncode == 0
    assert _quit_commands(calls) == []
    assert result.stdout == ""


def test_nothing_to_restart_without_nautilus_python(tmp_path):
    # The extension was never loaded: restarting Nautilus would change nothing.
    result, calls = _run_postrm(tmp_path, nautilus_python=False)
    assert result.returncode == 0
    assert _quit_commands(calls) == []
    assert result.stdout == ""


def test_removal_succeeds_when_nautilus_is_not_installed(tmp_path):
    result, _calls = _run_postrm(tmp_path, nautilus_installed=False)
    assert result.returncode == 0
    assert result.stdout == ""


# ------------------------------------------------- whose Nautilus, and how

def test_a_nautilus_of_the_user_running_the_script_is_asked_to_quit_on_its_own_bus(tmp_path):
    uid = os.getuid()
    _result, calls = _run_postrm(tmp_path, processes=[(uid, ABSENT_PID)])
    assert any(c.startswith(f"env DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus "
                            f"XDG_RUNTIME_DIR=/run/user/{uid} ") for c in calls), calls


def test_the_environment_of_the_running_nautilus_is_used(tmp_path):
    """The bus (and the display) are those the running Nautilus was started
    with, read from the process itself."""
    nautilus = subprocess.Popen(
        ["sleep", "60"],
        env={"PATH": "/usr/bin:/bin", "DBUS_SESSION_BUS_ADDRESS": "unix:path=/tmp/custom-bus",
             "XDG_RUNTIME_DIR": "/tmp/custom-run", "DISPLAY": ":7"},
    )
    try:
        result, calls = _run_postrm(tmp_path, processes=[(os.getuid(), nautilus.pid)])
    finally:
        nautilus.kill()
        nautilus.wait()
    assert result.returncode == 0
    assert any(c.startswith("env DBUS_SESSION_BUS_ADDRESS=unix:path=/tmp/custom-bus "
                            "XDG_RUNTIME_DIR=/tmp/custom-run DISPLAY=:7 ") for c in calls), calls


def test_as_root_the_nautilus_of_another_user_is_quit_as_that_user(tmp_path):
    """The real case: the script runs as root, Nautilus belongs to the person
    logged in."""
    result, calls = _run_postrm(tmp_path, processes=[(OTHER_UID, ABSENT_PID)], as_root=True)
    assert result.returncode == 0
    assert f"runuser -u alice -- env DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{OTHER_UID}/bus "\
           f"XDG_RUNTIME_DIR=/run/user/{OTHER_UID} HOME=/home/alice nautilus -q" in calls
    assert "was restarted" in result.stdout


def test_a_user_with_several_nautilus_processes_is_asked_once(tmp_path):
    _result, calls = _run_postrm(
        tmp_path, processes=[(OTHER_UID, ABSENT_PID), (OTHER_UID, ABSENT_PID - 1)], as_root=True)
    assert len([c for c in calls if c.startswith("runuser ")]) == 1


def test_every_user_with_a_nautilus_is_asked(tmp_path):
    _result, calls = _run_postrm(
        tmp_path, processes=[(OTHER_UID, ABSENT_PID), (OTHER_UID + 1, ABSENT_PID - 1)], as_root=True)
    asked = [c.split()[2] for c in calls if c.startswith("runuser ")]
    assert asked == ["alice", "bob"]


# ------------------------------------------------------------- when it fails

def test_a_nautilus_that_does_not_stop_is_reported_not_announced_as_restarted(tmp_path):
    """The defect: the old script printed "Nautilus was restarted" whatever
    happened. It now says so only when the Nautilus processes have stopped."""
    result, calls = _run_postrm(tmp_path, quit_works=False)
    assert result.returncode == 0  # a removal never fails because of this
    assert _quit_commands(calls) == ["nautilus -q"]
    assert "was restarted" not in result.stdout
    assert "could not be restarted automatically" in result.stdout
    assert '"nautilus -q"' in result.stdout


def test_another_users_nautilus_cannot_be_reached_without_root(tmp_path):
    # Not root and not that user: nothing can be done, and it is said.
    result, calls = _run_postrm(tmp_path, processes=[(os.getuid() + 1, ABSENT_PID)])
    assert result.returncode == 0
    assert _quit_commands(calls) == []
    assert "could not be restarted automatically" in result.stdout


# -------------------------------------------------------------- the language

@pytest.mark.parametrize("language, expected", [
    ("fr_FR.UTF-8", "Ouvrir dans Planche-Contact"),
    ("es_ES.UTF-8", "Abrir en Planche-Contact"),
    ("de_DE.UTF-8", "In Planche-Contact öffnen"),
    ("en_US.UTF-8", "Open in Planche-Contact"),
    ("C", "Open in Planche-Contact"),
    ("ja_JP.UTF-8", "Open in Planche-Contact"),
])
def test_message_follows_the_system_language(tmp_path, language, expected):
    result, _calls = _run_postrm(tmp_path, env_language=language)
    assert expected in result.stdout


@pytest.mark.parametrize("language, expected", [
    ("fr_FR.UTF-8", "n'a pas pu être redémarré automatiquement"),
    ("es_ES.UTF-8", "no se pudo reiniciar Nautilus automáticamente"),
    ("de_DE.UTF-8", "konnte nicht automatisch neu gestartet werden"),
    ("en_US.UTF-8", "could not be restarted automatically"),
])
def test_the_failure_message_follows_the_system_language(tmp_path, language, expected):
    result, _calls = _run_postrm(tmp_path, quit_works=False, env_language=language)
    assert expected in result.stdout
    assert "nautilus -q" in result.stdout


# --------------------------------------------------- postinst: same behaviour

def _postinst_nautilus_part(tmp_path):
    """The Nautilus part of `postinst` (the rest checks the embedded Python
    environment, which does not exist here), with the extension's path pointed
    at a file that exists."""
    text = POSTINST.read_text(encoding="utf-8")
    part = text[text.index("# --- Nautilus context menu"):]
    extension = tmp_path / "planche_contact_nautilus.py"
    extension.write_text("", encoding="utf-8")
    script = tmp_path / "postinst-nautilus.sh"
    script.write_text(
        part.replace("/usr/share/nautilus-python/extensions/planche_contact_nautilus.py", str(extension)),
        encoding="utf-8")
    return script


def test_installation_restarts_nautilus_as_its_user(tmp_path):
    script = _postinst_nautilus_part(tmp_path)
    result, calls = _run(script, [], tmp_path, processes=[(OTHER_UID, ABSENT_PID)], as_root=True)
    assert result.returncode == 0
    assert any(c.startswith("runuser -u alice -- env ") and c.endswith("nautilus -q") for c in calls)
    assert "was restarted to enable the \"Open in Planche-Contact\"" in result.stdout


def test_installation_does_not_announce_a_restart_that_did_not_happen(tmp_path):
    script = _postinst_nautilus_part(tmp_path)
    result, _calls = _run(script, [], tmp_path, quit_works=False,
                          processes=[(os.getuid(), ABSENT_PID)])
    assert result.returncode == 0
    assert "was restarted" not in result.stdout
    assert "could not be restarted automatically" in result.stdout


def test_installation_is_silent_when_nautilus_is_not_running(tmp_path):
    script = _postinst_nautilus_part(tmp_path)
    result, _calls = _run(script, [], tmp_path, processes=[])
    assert result.returncode == 0
    assert result.stdout == ""


def test_the_restart_code_is_the_same_in_postinst_and_postrm():
    """It cannot be shared (the package files are gone when `postrm` runs), so
    it is copied: the two copies must not drift apart."""
    def block(path):
        text = path.read_text(encoding="utf-8")
        match = re.search(r"^# BEGIN nautilus-restart.*?^# END nautilus-restart$", text, re.S | re.M)
        assert match, f"debian/{path.name} lacks the nautilus-restart block"
        return match.group(0)

    assert block(POSTINST) == block(POSTRM)
