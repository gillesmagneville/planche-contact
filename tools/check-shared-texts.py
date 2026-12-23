#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Checks that Linux and Windows share the same texts.

windows/locales/xx.py must hold every text of linux/portfolio/locales/xx.py,
word for word. The only other keys allowed are those of WINDOWS_ONLY (the
texts that only the Windows window shows are otherwise in
windows/locales/windows/).

Usage: tools/check-shared-texts.py
"""
import ast
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANGUAGES = ("en", "fr", "de", "es")
WINDOWS_ONLY = {"folder_picker.this_pc"}


def texts(path):
    """The dictionary of a locale file, read without running it."""
    for node in ast.parse(path.read_text(encoding="utf-8")).body:
        if isinstance(node, (ast.Assign, ast.AnnAssign)) and isinstance(node.value, ast.Dict):
            return ast.literal_eval(node.value)
    raise SystemExit(f"error: no dictionary in {path}")


def main():
    errors = []
    for language in LANGUAGES:
        linux = texts(ROOT / "linux/portfolio/locales" / f"{language}.py")
        windows = texts(ROOT / "windows/locales" / f"{language}.py")
        for key in sorted(linux.keys() - windows.keys()):
            errors.append(f"{language}: '{key}' is missing on Windows")
        for key in sorted(windows.keys() - linux.keys() - WINDOWS_ONLY):
            errors.append(f"{language}: '{key}' is missing on Linux")
        for key in sorted(linux.keys() & windows.keys()):
            if linux[key] != windows[key]:
                errors.append(f"{language}: '{key}' differs between Linux and Windows")
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    if errors:
        return 1
    print("Linux and Windows share the same texts.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
