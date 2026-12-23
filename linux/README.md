# Planche-Contact for Linux

🇫🇷 [Version française](README.fr.md)

The Linux version of [Planche-Contact](../README.md): an engine in Python, a GTK 4 window, a command line and an entry in the Nautilus menu. The Windows version is in [`../windows/`](../windows/README.md).

# Installation

Download the latest **.deb** package from the **Releases** page.

```bash
sudo apt install ./planche-contact_<version>_amd64.deb
```

The package adds an **Open in Planche-Contact** entry to the right-click menu
of Nautilus (on a folder, on a selection of photos, or on the background of a
folder). It relies on the `python3-nautilus` package, which the package
recommends: if it is missing, `sudo apt install python3-nautilus`, then
`nautilus -q` (the installation already restarts Nautilus). The AppImage does
not include this entry.

## AppImage (any Linux distribution)

A single self-contained file that bundles Python, GTK 4 and all the libraries Planche-Contact needs, including the C library: it does not depend on the packages — or the version — of the distribution it runs on.

```bash
chmod +x Planche-Contact-<version>-x86_64.AppImage
./Planche-Contact-<version>-x86_64.AppImage
```

Check the download against the `.sha256` file published next to it:

```bash
sha256sum -c Planche-Contact-<version>-x86_64.AppImage.sha256
```

The same file gives access to the command line interface:

```bash
./Planche-Contact-<version>-x86_64.AppImage portfolio -i ~/Photos -o ~/Contact-sheets --pdf
```

If your system cannot mount AppImages (no FUSE), let the file unpack itself for the run:

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./Planche-Contact-<version>-x86_64.AppImage
```

**Build it yourself** (Debian / Ubuntu):

```bash
sudo apt install python3 python3-venv python3-gi gir1.2-gtk-4.0 patchelf binutils curl strace
cd planche-contact/linux
./build-appimage.sh --test
```

This produces `Planche-Contact-<version>-<arch>.AppImage` and its `.sha256` in `linux/` (`--test` then runs a real PDF generation and starts the interface under a virtual display; add `xvfb` to the packages above for that last step). The script downloads `quick-sharun` from the [Anylinux-AppImages](https://github.com/pkgforge-dev/Anylinux-AppImages) project, at a fixed commit that was read beforehand, and **checks its SHA-256 before running it**: if the script is not the expected one, the build stops instead of running code nobody has read.

- The interface is drawn with GTK's software renderer (Cairo): no OpenGL, Vulkan or graphics driver is needed, and the graphics libraries of the host are not loaded.
- The AppImage is built for the architecture of the machine that builds it (`x86_64`, `aarch64`...).
- Status: built on Ubuntu 26.04 (x86_64), tested under a virtual X display and on the maintainer's machine. Other distributions and Wayland have not been tested yet — feedback is welcome.

---

# Build from Source

Running the program without installing it (Debian / Ubuntu):

```bash
sudo apt install python3 python3-venv python3-gi gir1.2-gtk-4.0
git clone https://github.com/gillesmagneville/planche-contact.git
cd planche-contact/linux
python3 -m venv --system-site-packages .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python planche-contact-gtk.py
```

Tests: `.venv/bin/pip install pytest numpy`, then `.venv/bin/python -m pytest tests`.

`.deb` package (needs `fpm`: `gem install --user-install fpm`):

```bash
./build-deb.sh --no-version-change
```

The `.deb` bundles a Python environment tied to the Python version of the machine that builds it: build it on the distribution it is meant for. The published packages are built on Ubuntu 26.04 (Python 3.14); for other distributions, use the AppImage.

The version number is common to Linux and Windows (the `VERSION` file at the root of the repository): when `build-deb.sh` bumps it, it does so everywhere, with `tools/set-version.sh`. See [CONTRIBUTING.md](../CONTRIBUTING.md).
