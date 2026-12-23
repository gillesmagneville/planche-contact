# Changelog

🇫🇷 [Version française](CHANGELOG.fr.md)

All notable changes to **Planche-Contact**, for Linux and for Windows, are documented in this file.

The project follows the recommendations of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/). The version is common to both systems. Up to 5.3.1, each version had its own repository: the detailed history is in [linux/CHANGELOG.md](linux/CHANGELOG.md) and [windows/CHANGELOG.md](windows/CHANGELOG.md).

## [Unreleased]

## [5.3.2] - 2026-12-23

First release common to Linux and Windows, from a single repository.

- **On Linux**, the program is the same as in 5.3.1: only its links change.
- **On Windows**, this is the first published release of the new version (engine in Rust, native WinUI 3 window), which replaces the GTK version published up to 5.3.0. The installer offers to uninstall the earlier version; the last folders and the language are kept. Its whole description is in [windows/CHANGELOG.md](https://github.com/gillesmagneville/planche-contact/blob/main/windows/CHANGELOG.md).

### Changed

- **One repository for Linux and Windows**, `planche-contact`: it brings together `planche-contact-linux` (now in `linux/`) and `planche-contact-windows` (now in `windows/`), with their whole history. The version number, the releases, the license and the common documents are shared; the programs themselves do not change.
- Every link (documents, manuals, "About" tab, `.deb` package, AppStream metadata, installer) points to `github.com/gillesmagneville/planche-contact`.
- The `.deb` and the AppImage are now also built and tested automatically, like the Windows installer; one draft release gathers all the packages.
- `linux/build-deb.sh` bumps the version everywhere it is written (`tools/set-version.sh`), and gains a `--yes` option.

## [5.3.1] - 2026-12-01

Last version made in two separate repositories. In short:

- **Linux**: the "Theme" menu opens on "System"; the main window no longer needs scrolling on a usual screen; installing or uninstalling the `.deb` really restarts Nautilus ([details](linux/CHANGELOG.md)).
- **Windows**: "Open in Planche-Contact" is on the first level of the Windows 11 menu; the window follows the regional format for its language and has the layout of the Linux window; the PDF embeds its fonts; the installer offers to uninstall the earlier version ([details](windows/CHANGELOG.md)).
