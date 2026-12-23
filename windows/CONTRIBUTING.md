<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Working on the Windows version

🇫🇷 [Version française](CONTRIBUTING.fr.md)

The rules common to Linux and Windows (reporting a bug, pull requests,
publishing a release) are in [CONTRIBUTING.md](../CONTRIBUTING.md), at the root
of the repository. This document covers what is specific to the Windows
version. Paths and commands start from the `windows/` folder.

## The programs

The project has three programs in two languages (see
[ARCHITECTURE.md](ARCHITECTURE.md)):

| Part | Where | Builds on |
|---|---|---|
| Engine and menu handler (Rust) | `engine/`, `shell-verb/` | Linux, for Linux (tests) and for Windows |
| Logic of the window (C#) | `app/PlancheContact.Core/` | Linux and Windows |
| The window itself (C#, WinUI 3) | `app/PlancheContact/` | Windows only |

You do not need a Windows machine for most of it: the GitHub Actions
workflow builds and tests everything, including the window and the
installer, on each pull request.

### Setting up on Linux (Ubuntu/Debian)

```bash
git clone git@github.com:gillesmagneville/planche-contact.git ~/Projects/planche-contact
cd ~/Projects/planche-contact/windows

# Rust tests, and the C# tests against the real engine
sudo apt-get install build-essential dotnet-sdk-10.0 python3
cargo test
cargo build --release -p planche-contact-engine
dotnet run -c Release --project app/PlancheContact.Core.Tests
```

(The C# tests use `python3` to check that the window reads the texts of
`locales/` exactly as the Linux version does.)

To also build the Windows programs and the installer:

```bash
sudo apt-get install nsis gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The Windows target needs a Rust installed with `rustup`: the Rust packaged
by distributions does not include it. `rust-toolchain.toml` then selects
the Rust version by itself.

### Setting up on Windows

Install the [.NET 10 SDK](https://dotnet.microsoft.com/download). Then, in
PowerShell, in the `windows/` folder:

```powershell
dotnet publish app/PlancheContact -c Release -r win-x64 -p:Platform=x64 -o dist\planche-contact
```

The published folder lacks the two Rust programs. Take them from the
`engine-windows` artifact of a workflow run (or build them on Linux) and copy
`planche-contact-engine.exe` into `dist\planche-contact\engine\` and
`planche-contact-verb.exe` into `dist\planche-contact\`. Copy
`docs\planche-contact-manual*.html` into `dist\planche-contact\docs\` for
the Help tab. `dist\planche-contact\PlancheContact.exe` can then be started.
To get the menu entry without installing, run
`planche-contact-verb.exe --register` from that folder (`--unregister`
removes it).

To run the C# tests on Windows, point them at an engine built for Windows:

```powershell
$env:PLANCHE_CONTACT_ENGINE = "C:\path\to\planche-contact-engine.exe"
dotnet run -c Release --project app/PlancheContact.Core.Tests
```

### Building the installer

On Linux, from a folder holding the published window:

```bash
./build-installer.sh --app FOLDER
```

or from a complete folder (the `planche-contact-folder` artifact of a
workflow run):

```bash
./build-installer.sh --dist FOLDER
```

The installer and its `.sha256` file are written to `dist/`.

### Checking the whole chain on Windows

`selftest` does what File Explorer does on **Open in Planche-Contact** and
checks that the window comes on the screen, is still there twenty seconds
later, and that it logged no error:

```powershell
cargo build -p planche-contact-verb --example selftest
target\debug\examples\selftest.exe                              # the installed program
target\debug\examples\selftest.exe --dist dist\planche-contact  # a published folder
```

`simulate_explorer.exe PATH...` (built the same way) invokes the installed
menu handler on the paths you give. `tools\check-install.ps1 -Installer
SETUP.exe` installs silently, checks everything the installer wrote,
uninstalls and checks that nothing is left — on a test machine, since it
replaces the installed version.

## Keeping in step with the Linux version

The engine is a rewrite of the Python engine of `linux/portfolio/`, and
both must give the same results (see "The engine" in `ARCHITECTURE.md`). A
change of behaviour — a layout value, a caption, a theme, a CSV column, the
gallery — is made in `linux/` and here, in the same pull request. The Rust module to change is given, for
each Python file, by the table of `ARCHITECTURE.md`.

If an engine command or event changes, change `app/PlancheContact.Core/Engine/`
with it, and raise `events::PROTOCOL_VERSION` if an existing event changes
shape. If a photo extension is added, add it to
`shell-verb/src/extensions.rs`. The tests fail until both sides agree.

## Translating the interface

The texts are those of the Linux version: `locales/en.py`, `fr.py`, `de.py`
and `es.py` hold those of `linux/portfolio/locales/`, word for word. A
translation is therefore corrected in both folders, in the same pull request:
`tools/check-shared-texts.py`, at the root, compares them (the CI runs it). Only
`folder_picker.this_pc` exists on this side alone.

The few texts only the Windows window uses (`win.*` keys) are in
`locales/windows/en.py`, `fr.py`, `de.py` and `es.py`, with the same shape.
They are corrected here. After any change, run the C# tests: they check that
every key the window uses exists in every language, and that the window
reads the files exactly as Python does.

The text of the File Explorer menu entry is in `shell-verb/src/labels.rs`
and is quoted on the last page of the installer (`installer/installer.nsi`):
a test compares them.

**To add a language**, add it to the Linux version first, then copy its
file to `locales/`, write its `locales/windows/` file, and add it to
`shell-verb/src/labels.rs` and to `installer/installer.nsi`. Run
`cargo test` and the C# tests: they tell you what is missing.

## Updating the Windows App SDK or .NET

The Windows App SDK version is the `PackageReference` of
`app/PlancheContact/PlancheContact.csproj`; the .NET SDK version is in
`global.json` and in the workflow. Change one thing at a time, in a pull
request of its own: the workflow builds the window and starts it
(`selftest`), which is what tells whether the new version works.

After an update of the Windows App SDK, see whether
`app/PlancheContact/PublishWinUIResources.targets` is still needed: its
header says how to tell.

## Code style

- `cargo fmt` before opening a pull request.
- Stable Rust only, no nightly features.
- The window holds as little logic as possible: what can be decided without
  a window goes to `PlancheContact.Core`, with a test.
- The window never decodes a photo: thumbnails and previews are asked of the
  engine.
- Nothing is ever loaded into File Explorer: the menu handler stays an
  out-of-process COM server.
- What must be written in two places gets a test that compares them (see
  "What must change together" in `ARCHITECTURE.md`).
