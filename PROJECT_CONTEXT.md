# Planche-Contact — Project Context

🇫🇷 [Version française](PROJECT_CONTEXT.fr.md)

**Planche-Contact** makes high-quality (300 dpi) photographic contact sheets from a folder of photos, with no database and no catalog: JPEG sheets, a PDF with selectable text, an HTML gallery and a CSV index. This document says what the Linux and Windows versions share. The complete technical reference of each one is in its folder:

- Linux: [linux/PROJECT_CONTEXT.md](linux/PROJECT_CONTEXT.md)
- Windows: [windows/PROJECT_CONTEXT.md](windows/PROJECT_CONTEXT.md) and [windows/ARCHITECTURE.md](windows/ARCHITECTURE.md)

## Layout of the repository

| Where | What |
|---|---|
| `linux/` | Python engine (`portfolio/`), GTK 4 window, Nautilus entry, `.deb` and AppImage |
| `windows/` | Rust engine, WinUI 3 window (C#), File Explorer entry, NSIS installer |
| `tools/` | `set-version.sh`, `release-notes.sh`, `draft-release.sh`, `check-shared-texts.py` |
| `VERSION` | The version of the project, common to both systems |
| `.github/workflows/build.yml` | Builds and tests everything, prepares the draft releases |

## What must change together

- **The results are the same on both systems.** The Python engine is the reference; the Rust engine is a rewrite of it, rule for rule. A change of behaviour (layout, caption, theme, CSV, gallery, profile) is made in `linux/portfolio/` and in `windows/engine/`, in the same pull request. The table of `windows/ARCHITECTURE.md` gives the Rust module of each Python file.
- **The texts are the same**: `linux/portfolio/locales/` and `windows/locales/`, compared by `tools/check-shared-texts.py`. The texts that only the Windows window shows are in `windows/locales/windows/`.
- **The settings file and the profiles** have the same keys on both systems.
- **The manuals** (`linux/docs/`, `windows/docs/`) are separate, in the same four languages.

## Decisions

- **One repository** (December 2026). The two versions were in `planche-contact-linux` and `planche-contact-windows`. Their whole history was imported; the `(#N)` numbers of the old commits refer to the pull requests of those repositories, where the releases up to 5.3.1 also remain.
- **One version and one release** for both systems, even when a change concerns only one.
- **The `.deb` is built on Ubuntu 26.04**, in a container in the CI: it holds a Python virtual environment, which only works with the Python version of the system it was built on. The AppImage serves the other distributions.
- **The CI prepares a draft release only** for a `v*` tag, for the merge of a `release: X.Y.Z` pull request, or when it is started by hand on `main`. The maintainer publishes it.
- **`VERSION` is only changed for a release**, by `tools/set-version.sh` (which `linux/build-deb.sh` runs when it is asked for a new version). An AI assistant never changes it on its own.
