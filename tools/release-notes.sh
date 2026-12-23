#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# release-notes.sh - prints the notes of a release (Markdown): how to
# install it, then its section of CHANGELOG.md and of CHANGELOG.fr.md.
# Fails if either section is missing or empty.
#
# Usage: tools/release-notes.sh VERSION        (e.g. tools/release-notes.sh 5.4.0)

set -euo pipefail

[ $# -eq 1 ] || { echo "usage: $0 VERSION" >&2; exit 2; }
v="$1"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

section() {
    awk -v v="$v" '
        /^## \[/ { if (found) exit; if (index($0, "## [" v "]") == 1) { found = 1; next } }
        found { print }
    ' "$1"
}

english="$(section "$root/CHANGELOG.md")"
french="$(section "$root/CHANGELOG.fr.md")"
[ -n "${english//[[:space:]]/}" ] || { echo "error: CHANGELOG.md has no section [$v], or it is empty" >&2; exit 1; }
[ -n "${french//[[:space:]]/}" ] || { echo "error: CHANGELOG.fr.md has no section [$v], or it is empty" >&2; exit 1; }

cat << NOTES
## Installation

**Linux**

- **Ubuntu 26.04** (Python 3.14): download \`planche-contact_${v}_amd64.deb\`, then \`sudo apt install ./planche-contact_${v}_amd64.deb\`.
- **Any Linux distribution**: download \`Planche-Contact-${v}-x86_64.AppImage\`, make it executable (\`chmod +x\`) and run it.

**Windows 10 (1809 or later) and 11, 64-bit**

Download \`planche-contact-${v}-setup.exe\` and run it. Windows does not know this installer yet: SmartScreen shows a blue "Windows protected your PC" screen. Click **More info**, then **Run anyway**. On Windows 11, the installer then asks once for administrator permission, so that "Open in Planche-Contact" is on the first level of the File Explorer menu.

Each file has its \`.sha256\` fingerprint: \`sha256sum -c FILE.sha256\` on Linux, \`Get-FileHash FILE\` in PowerShell.

## English

${english}

---

## Français

*Installation : sous Linux, \`sudo apt install ./planche-contact_${v}_amd64.deb\` (Ubuntu 26.04) ou l'AppImage pour toute distribution ; sous Windows, lancez \`planche-contact-${v}-setup.exe\` (si SmartScreen avertit : **Informations complémentaires**, puis **Exécuter quand même** ; sous Windows 11, l'installeur demande une fois l'autorisation d'administrateur pour le menu de l'Explorateur). Chaque fichier a son empreinte \`.sha256\`.*

${french}
NOTES
