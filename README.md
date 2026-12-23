<p align="center">
  <img src="linux/screenshots/github-readme-icon.png" alt="Planche-Contact" width="180">
</p>

<h1 align="center">Planche-Contact</h1>

<p align="center">
🇫🇷 <a href="README.fr.md">Version française</a>
</p>

<p align="center">
<strong>Professional Contact Sheets from JPEG and RAW Images</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/planche-contact)
![GitHub stars](https://img.shields.io/github/stars/gillesmagneville/planche-contact)
![GitHub forks](https://img.shields.io/github/forks/gillesmagneville/planche-contact)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/planche-contact)

</p>

<p align="center">

![License](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Platform](https://img.shields.io/badge/Linux-Debian%20%7C%20Ubuntu-orange)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![GTK](https://img.shields.io/badge/GTK-4-3584E4)
![Python](https://img.shields.io/badge/Python-3.10+-3776AB)
![Rust](https://img.shields.io/badge/Rust-WinUI%203-B7410E)
![Status](https://img.shields.io/badge/Status-Stable-success)

</p>

<p align="center">

Create professional-quality contact sheets directly from JPEG and RAW image folders.

Generate high-resolution contact sheets, PDF documents, responsive HTML galleries and CSV indexes — **without any database, catalog or image import**.

</p>

---

## Download

**Latest stable release: [v5.3.2](https://github.com/gillesmagneville/planche-contact/releases/tag/v5.3.2)**

Planche-Contact is available as ready-to-use packages for Linux and for Windows, published together under the same version number. Each file comes with its `.sha256` fingerprint.

### Linux

**Ubuntu 26.04 — 64-bit**

[Download `planche-contact_5.3.2_amd64.deb`](https://github.com/gillesmagneville/planche-contact/releases/download/v5.3.2/planche-contact_5.3.2_amd64.deb)

```bash
sudo apt install ./planche-contact_5.3.2_amd64.deb
```

**Any Linux distribution — AppImage**

[Download `Planche-Contact-5.3.2-x86_64.AppImage`](https://github.com/gillesmagneville/planche-contact/releases/download/v5.3.2/Planche-Contact-5.3.2-x86_64.AppImage)

```bash
chmod +x Planche-Contact-5.3.2-x86_64.AppImage
./Planche-Contact-5.3.2-x86_64.AppImage
```

A single file that bundles Python, GTK 4 and every library Planche-Contact needs: nothing to install. Details: [linux/README.md](linux/README.md).

### Windows

**Windows 10 (1809 or later) and 11 — 64-bit**

[Download `planche-contact-5.3.2-setup.exe`](https://github.com/gillesmagneville/planche-contact/releases/download/v5.3.2/planche-contact-5.3.2-setup.exe) and run it. The installer is not signed: if SmartScreen warns, click **More info**, then **Run anyway**. Details: [windows/README.md](windows/README.md).

If you simply want to use Planche-Contact, **you do not need to build it from source**.

---

## What makes Planche-Contact different?

Planche-Contact is designed for photographers and image collections that need a simple, direct and professional workflow without the complexity of a Digital Asset Management system.

- **No database**
- **No catalog**
- **No image import**
- Works directly from your existing image folders
- Supports both **JPEG and RAW**
- Generates professional **300 dpi contact sheets**
- Creates **PDF documents**
- Generates responsive **HTML galleries**
- Provides an integrated **HTML image viewer**
- Allows **full-resolution image downloads**
- Displays customizable **EXIF information**
- Supports reusable **presentation profiles**
- Provides a live preview before generation
- Includes both **GUI and command-line** interfaces

---

## Key Features

### Professional Contact Sheets

Generate high-quality contact sheets from complete image folders with customizable layouts, captions, themes and presentation options.

Process a whole folder tree or **choose which subfolders to include**.

### RAW Support

Process RAW files directly through **LibRaw**, supporting cameras from most major manufacturers.

### Custom EXIF Captions

Display the metadata that matters to you (the file name is shown under each photo by default), including:

- Filename
- Date
- Camera
- Lens
- Focal length
- Aperture
- Shutter speed
- ISO
- Image dimensions
- GPS information

### Reusable Presentation Profiles

Save your preferred layout, captions, theme and other presentation settings as reusable **JSON profiles**.

### Live Preview

Preview the contact sheet before generating the final documents.

### PDF Export

Generate high-resolution PDF documents suitable for printing, archiving or sharing.

Captions, titles and page numbers are also laid over each page as invisible text: file names can be **selected, copied and searched** in any PDF viewer.

### HTML Galleries

Create responsive HTML galleries that can be viewed directly in a web browser.

The generated galleries include an integrated image viewer with features such as:

- Zoom
- Image navigation
- Image information
- Full-resolution image access
- Image download

### CSV Export

Generate CSV indexes containing image information for further processing or archiving.

### Right-click from your file manager

Right-click a folder, or a selection of photos, and choose **Open in Planche-Contact**: the program opens with that folder, or with only those photos. Available in Nautilus (Linux, `.deb` package) and in the Windows File Explorer.

### Command Line Interface

Use Planche-Contact from scripts or automated workflows through its command-line interface.

### Linux and Windows

Both versions are in this repository and make the same sheets from the same settings, with the same texts: the [Linux](linux/README.md) version (Python engine, GTK 4 window) and the [Windows](windows/README.md) version (Rust engine, native WinUI 3 window).

---

<p align="center">
<img src="linux/screenshots/main-window.png" width="1100" alt="Main Window">
</p>

---

# Contents

- [Why Planche-Contact?](#why-planche-contact)
- [Workflow Comparison](#workflow-comparison)
- [Example Output](#example-output)
- [Supported RAW Formats](#supported-raw-formats)
- [Installation](#installation)
- [Build from Source](#build-from-source)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

---

# Why Planche-Contact?

Planche-Contact is designed to generate professional photographic contact sheets quickly and simply.

Unlike Digital Asset Management (DAM) applications, it does not require importing images into a catalog or maintaining a database. It works directly from existing folders and immediately generates high-quality contact sheets, PDF documents, responsive HTML galleries and CSV indexes.

Ideal for photographers, museums, archives, studios and image collections.

---

# Workflow Comparison

| Capability | Planche-Contact | Catalog-based Workflow |
|:-----------|:---------------:|:----------------------:|
| Database required | ❌ | ✅ |
| Image import | ❌ | ✅ |
| Catalog management | ❌ | ✅ |
| Direct folder processing | ✅ | ⚠️ |
| JPEG support | ✅ | ✅ |
| RAW support | ✅ | ✅ |
| 300 dpi contact sheets | ✅ | ⚠️ |
| PDF export | ✅ | ⚠️ |
| Responsive HTML gallery | ✅ | ⚠️ |
| CSV index export | ✅ | ❌ |
| Lightweight workflow | ✅ | ❌ |
| Free & Open Source (GPL v3) | ✅ | varies |

---

# Example Output

<table>
<tr>

<td align="center" width="50%">

<b>Main Window</b><br><br>

<img src="linux/screenshots/main-window.png" alt="Main Window">

</td>

<td align="center" width="50%">

<b>Advanced Settings</b><br><br>

<img src="linux/screenshots/advanced-settings.png" alt="Advanced Settings">

</td>

</tr>

<tr>

<td align="center" width="50%">

<b>Generated Contact Sheet</b><br><br>

<img src="linux/screenshots/contact-sheet.png" alt="Contact Sheet">

</td>

<td align="center" width="50%">

<b>Responsive HTML Gallery</b><br><br>

<img src="linux/screenshots/html-gallery.png" alt="HTML Gallery">

</td>

</tr>

<tr>

<td align="center" width="50%">

<b>HTML Image Viewer</b><br><br>

<img src="linux/screenshots/html-viewer.png" alt="HTML Image Viewer">

</td>

<td align="center" width="50%">

<b>Generated PDF</b><br><br>

<img src="linux/screenshots/pdf-preview.png" alt="PDF">

</td>

</tr>
</table>

---

## Why use Planche-Contact?

A typical workflow can be as simple as:

```text
JPEG / RAW image folder
        │
        ▼
  Planche-Contact
        │
        ├──► Contact Sheet
        │
        ├──► PDF document
        │
        ├──► HTML Gallery
        │         │
        │         └──► Full-resolution image viewer
        │
        └──► CSV index
```

No catalog, no database and no image import are required.

This makes Planche-Contact particularly useful when you simply want to **present, review, archive or share a folder of images** without introducing a full DAM workflow.

---

# What's new?

Version **5.3.2** is the first one common to Linux and Windows, and the first published release of the new native Windows version. Both are together again in **one repository**, with a common version and a common download page. They used to be in [planche-contact-linux](https://github.com/gillesmagneville/planche-contact-linux) and [planche-contact-windows](https://github.com/gillesmagneville/planche-contact-windows) (see the [CHANGELOG](CHANGELOG.md)).

Version **5.3.1** is a maintenance release. On Linux, the "Theme" menu of the window opens on **System**, the main window no longer needs scrolling on a usual screen, and installing or uninstalling the `.deb` package now really restarts Nautilus, so that the **Open in Planche-Contact** entry appears or disappears at once. On Windows, the menu entry is on the first level of the Windows 11 menu, and the window has the layout of the Linux one.

Version **5.3.0** adds an **Open in Planche-Contact** entry to the right-click menu of the file manager: on a folder, or on a selection of photos, in Nautilus (Linux, `.deb` package) and in the Windows Explorer (first level of the Windows 11 menu). The program opens with that folder, or with only those photos, and the results are generated in the same folder. The command line gains `--files-from`, which processes a list of photos.

Version **5.2.2** is a maintenance release: the program gains no new feature. The Windows installer now speaks the four languages of the program and offers its shortcuts and a "Run" box, the messages of the log and the 35 mm equivalent of the captions follow the language of the program, the Spanish and German texts were proofread, and the AppImage build is more robust.

Version **5.2.1** is a maintenance release: the project now has a [Code of Conduct](CODE_OF_CONDUCT.md), which the packages ship, and its build scripts are written in English. The program itself does not change.

Version **5.2.0** answers requests from users.

Highlights include:

- The **file name** is shown under each photo by default in the graphical interface
- **PDF with selectable text**: file names, title and page numbers can be selected, copied and searched
- **Choice of the subfolders** to include (graphical interface, `--include-dir` and `--include-dirs-file` options)
- **AppImage**: a single file for any Linux distribution, with its SHA-256 checksum
- Bilingual documentation (English / French) and all four manuals shipped in the packages

See the complete [release notes](https://github.com/gillesmagneville/planche-contact/releases) for the full list of changes of each version.

---

# Supported RAW Formats

Planche-Contact supports RAW files through **LibRaw**, ensuring compatibility with cameras from most major manufacturers.

| Canon | Nikon | Sony | Fujifilm |
|-------|--------|-------|-----------|
| Panasonic | Olympus / OM System | Pentax | Leica |
| Hasselblad | Sigma | Phase One | and many more... |

---

# Installation

- **Linux** (`.deb`, AppImage, Nautilus menu entry, command line): [linux/README.md](linux/README.md)
- **Windows** (installer, File Explorer menu, command line): [windows/README.md](windows/README.md)

---

# Build from Source

```bash
git clone https://github.com/gillesmagneville/planche-contact.git
cd planche-contact
```

| Folder | Content |
|--------|---------|
| [`linux/`](linux/README.md) | The Linux version: Python engine, GTK 4 window, `.deb` and AppImage |
| [`windows/`](windows/README.md) | The Windows version: Rust engine, WinUI 3 window, File Explorer menu, installer |
| `tools/` | The common scripts: version number, release notes, draft release, check of the common texts |

---

# Documentation

| File | Description |
|------|-------------|
| [README.md](README.md) · [🇫🇷](README.fr.md) | Project overview |
| Linux user manual — [English](linux/docs/planche-contact-manual.en.html) · [Français](linux/docs/planche-contact-manual.html) · [Deutsch](linux/docs/planche-contact-manual.de.html) · [Español](linux/docs/planche-contact-manual.es.html) | Full user manual (also opened by the app's "Help" tab) |
| Windows user manual — [English](windows/docs/planche-contact-manual.en.html) · [Français](windows/docs/planche-contact-manual.html) · [Deutsch](windows/docs/planche-contact-manual.de.html) · [Español](windows/docs/planche-contact-manual.es.html) | The manual of the Windows version |
| [linux/README.md](linux/README.md) · [🇫🇷](linux/README.fr.md) | Installing and building the Linux version |
| [windows/README.md](windows/README.md) · [🇫🇷](windows/README.fr.md) | Installing and building the Windows version |
| [CHANGELOG.md](CHANGELOG.md) · [🇫🇷](CHANGELOG.fr.md) | Release history |
| [CONTRIBUTING.md](CONTRIBUTING.md) · [🇫🇷](CONTRIBUTING.fr.md) | Contribution guidelines |
| [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) · [🇫🇷](PROJECT_CONTEXT.fr.md) | Developer notes: what both versions share; the details are in [linux/](linux/PROJECT_CONTEXT.md) and [windows/](windows/PROJECT_CONTEXT.md) |
| [windows/ARCHITECTURE.md](windows/ARCHITECTURE.md) · [🇫🇷](windows/ARCHITECTURE.fr.md) | Architecture of the Windows version |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [🇫🇷](CODE_OF_CONDUCT.fr.md) | Community rules (Contributor Covenant 3.0) |
| [SECURITY.md](SECURITY.md) · [🇫🇷](SECURITY.fr.md) | Security policy: how to report a vulnerability |
| LICENSE | GNU GPL v3 |

---

# Roadmap

- ~~Internationalization (i18n)~~ — **done**: GUI, CLI, generated HTML gallery and user manual (English, French, German, Spanish).
- ~~Custom contact sheet templates~~ — **done**: customizable EXIF captions (filename, date, camera, lens, focal length, aperture, shutter speed, ISO, dimensions, GPS), layout templates (grid, landscape, portrait, large thumbnails, free), light/dark/neutral/system themes with optional custom colors, and a live preview before generation — all shared across JPEG/PDF contact sheets and the HTML gallery, and savable as reusable JSON profiles. See the [user manual](linux/docs/planche-contact-manual.en.html) or the "Advanced" section in the app for details.
- Additional export formats
- Improved PDF customization

---

# Contributing

Contributions are welcome.

Whether you want to report a bug, suggest a feature, improve the documentation or submit code, your help is appreciated.

Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** before opening an Issue or a Pull Request.

By taking part in this project, you agree to follow its [Code of Conduct](CODE_OF_CONDUCT.md).

To report a security problem, please do not open a public Issue: follow the [Security Policy](SECURITY.md).

---

# License

Planche-Contact is developed by **Gilles MAGNEVILLE**, with the help of
[Claude.ai](https://claude.ai) (Anthropic).

Distributed under the terms of the **GNU General Public License v3.0** (GPL-3.0-only).

The code of conduct ([CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)) is the Contributor Covenant 3.0, adapted for this project; it is distributed under its own license, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

---

<p align="center">

⭐ <strong>If Planche-Contact is useful to you, please consider giving the project a Star.</strong>

</p>
