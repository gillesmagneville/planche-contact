# Planche-Contact pour Linux

🇬🇧 [English version](README.md)

La version Linux de [Planche-Contact](../README.fr.md) : un moteur en Python, une fenêtre GTK 4, une ligne de commande et une entrée dans le menu de Nautilus. La version Windows est dans [`../windows/`](../windows/README.fr.md).

# Installation

Téléchargez le dernier paquet **.deb** depuis la page **Releases**.

```bash
sudo apt install ./planche-contact_<version>_amd64.deb
```

Le paquet ajoute une entrée **Ouvrir dans Planche-Contact** au menu du clic
droit de Nautilus (sur un dossier, sur une sélection de photos, ou sur le fond
d'un dossier). Elle s'appuie sur le paquet `python3-nautilus`, que le paquet
recommande : s'il manque, `sudo apt install python3-nautilus`, puis
`nautilus -q` (l'installation redémarre déjà Nautilus). L'AppImage n'inclut
pas cette entrée.

## AppImage (toutes distributions Linux)

Un seul fichier autonome qui embarque Python, GTK 4 et toutes les bibliothèques nécessaires à Planche-Contact, y compris la bibliothèque C : il ne dépend ni des paquets, ni de la version de la distribution qui l'exécute.

```bash
chmod +x Planche-Contact-<version>-x86_64.AppImage
./Planche-Contact-<version>-x86_64.AppImage
```

Vérifiez le fichier téléchargé avec le fichier `.sha256` publié à côté :

```bash
sha256sum -c Planche-Contact-<version>-x86_64.AppImage.sha256
```

Le même fichier donne accès à la ligne de commande :

```bash
./Planche-Contact-<version>-x86_64.AppImage portfolio -i ~/Photos -o ~/Planches --pdf
```

Si votre système ne sait pas monter les AppImage (pas de FUSE), laissez le fichier se décompresser lui-même le temps de l'exécution :

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./Planche-Contact-<version>-x86_64.AppImage
```

**Le construire vous-même** (Debian / Ubuntu) :

```bash
sudo apt install python3 python3-venv python3-gi gir1.2-gtk-4.0 patchelf binutils curl strace
cd planche-contact/linux
./build-appimage.sh --test
```

Cela produit `Planche-Contact-<version>-<arch>.AppImage` et son `.sha256` dans `linux/` (`--test` lance ensuite une vraie génération de PDF et démarre l'interface sous un affichage virtuel ; ajoutez `xvfb` aux paquets ci-dessus pour cette dernière étape). Le script télécharge `quick-sharun` depuis le projet [Anylinux-AppImages](https://github.com/pkgforge-dev/Anylinux-AppImages) à un commit fixe relu au préalable, et **vérifie son empreinte SHA-256 avant de l'exécuter** : si le script n'est pas celui attendu, la construction s'arrête au lieu d'exécuter un code que personne n'a relu.

- L'interface est dessinée par le rendu logiciel de GTK (Cairo) : ni OpenGL, ni Vulkan, ni pilote graphique n'est nécessaire, et les bibliothèques graphiques de la machine ne sont pas chargées.
- L'AppImage est construite pour l'architecture de la machine qui la construit (`x86_64`, `aarch64`...).
- État : construite sur Ubuntu 26.04 (x86_64), testée sous un affichage X virtuel et sur la machine du mainteneur. Les autres distributions et Wayland n'ont pas encore été testés — les retours sont les bienvenus.

---

# Compilation depuis les sources

Lancer le programme sans l'installer (Debian / Ubuntu) :

```bash
sudo apt install python3 python3-venv python3-gi gir1.2-gtk-4.0
git clone https://github.com/gillesmagneville/planche-contact.git
cd planche-contact/linux
python3 -m venv --system-site-packages .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python planche-contact-gtk.py
```

Tests : `.venv/bin/pip install pytest numpy`, puis `.venv/bin/python -m pytest tests`.

Paquet `.deb` (demande `fpm` : `gem install --user-install fpm`) :

```bash
./build-deb.sh --no-version-change
```

Le `.deb` embarque un environnement Python lié à la version de Python de la machine qui le construit : construisez-le sur la distribution à laquelle il est destiné. Les paquets publiés sont construits sous Ubuntu 26.04 (Python 3.14) ; pour les autres distributions, utilisez l'AppImage.

Le numéro de version est commun à Linux et à Windows (fichier `VERSION` à la racine du dépôt) : quand `build-deb.sh` l'augmente, il le fait partout avec `tools/set-version.sh`. Voir [CONTRIBUTING.fr.md](../CONTRIBUTING.fr.md).
