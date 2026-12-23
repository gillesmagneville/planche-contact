#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# release-notes.sh - prints the notes of a release: its section of
# CHANGELOG.md (English, first), then its section of CHANGELOG.fr.md.
#
# Usage: tools/release-notes.sh VERSION        (e.g. tools/release-notes.sh 5.3.0)
#
# A section starts at the "## " heading that ends with "vVERSION" (as in
# "## 2026-11-27 — v5.3.0") and stops at the next "## " heading.

set -euo pipefail

[ $# -eq 1 ] || { echo "usage: $0 VERSION" >&2; exit 2; }
VERSION="$1"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

section() {
    awk -v version="v$1" '
        /^## / {
            if (printing) exit
            n = split($0, words, " ")
            if (words[n] == version) { printing = 1; next }
        }
        printing { print }
    ' "$2" | sed -e '/./,$!d' | sed -e ':a' -e '/^\n*$/{$d;N;ba' -e '}'
}

english="$(section "$VERSION" "$ROOT/CHANGELOG.md")"
french="$(section "$VERSION" "$ROOT/CHANGELOG.fr.md")"
[ -n "$english" ] || { echo "error: no section for v$VERSION in CHANGELOG.md" >&2; exit 1; }
[ -n "$french" ] || { echo "error: no section for v$VERSION in CHANGELOG.fr.md" >&2; exit 1; }

# The installer is not signed with a certificate that Windows recognises:
# say what Windows shows, and how to check the file.
install_en="### Installing

Windows does not know this installer yet: SmartScreen shows a blue
\"Windows protected your PC\" screen. Click **More info**, then **Run
anyway**. On Windows 11, the installer then asks once for administrator
permission, so that \"Open in Planche-Contact\" is on the first level of the
File Explorer menu.

To check the file, compare its SHA-256 with the \`.sha256\` file of this
release: \`Get-FileHash planche-contact-$VERSION-setup.exe\` in PowerShell."
install_fr="### Installation

Windows ne connaît pas encore cet installeur : SmartScreen affiche un écran
bleu « Windows a protégé votre ordinateur ». Cliquez sur **Informations
complémentaires**, puis sur **Exécuter quand même**. Sous Windows 11,
l'installeur demande ensuite une fois l'autorisation d'administrateur, pour
que « Ouvrir dans Planche-Contact » soit au premier niveau du menu de
l'Explorateur.

Pour vérifier le fichier, comparez son SHA-256 au fichier \`.sha256\` de
cette version : \`Get-FileHash planche-contact-$VERSION-setup.exe\` dans
PowerShell."

printf '%s\n\n%s\n\n---\n\n## 🇫🇷 Français\n\n%s\n\n%s\n' "$english" "$install_en" "$french" "$install_fr"
