<p align="center">
  <img src="linux/screenshots/github-readme-icon.png" alt="Planche-Contact" width="180">
</p>

<h1 align="center">Planche-Contact</h1>

<p align="center">
🇬🇧 <a href="README.md">English version</a>
</p>

<p align="center">
<strong>Des planches contact professionnelles à partir d'images JPEG et RAW</strong>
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

Créez des planches contact de qualité professionnelle directement à partir de dossiers d'images JPEG et RAW.

Générez des planches contact haute résolution, des documents PDF, des galeries HTML responsives et des index CSV — **sans base de données, sans catalogue et sans import d'images**.

</p>

---

## Téléchargement

**Dernière version stable : [v5.3.2](https://github.com/gillesmagneville/planche-contact/releases/tag/v5.3.2)**

Planche-Contact est disponible sous forme de paquets prêts à l'emploi pour Linux et pour Windows, publiés ensemble sous le même numéro de version. Chaque fichier est accompagné de son empreinte `.sha256`.

### Linux

**Ubuntu 26.04 — 64 bits**

[Télécharger `planche-contact_5.3.2_amd64.deb`](https://github.com/gillesmagneville/planche-contact/releases/download/v5.3.2/planche-contact_5.3.2_amd64.deb)

```bash
sudo apt install ./planche-contact_5.3.2_amd64.deb
```

**Toutes distributions Linux — AppImage**

[Télécharger `Planche-Contact-5.3.2-x86_64.AppImage`](https://github.com/gillesmagneville/planche-contact/releases/download/v5.3.2/Planche-Contact-5.3.2-x86_64.AppImage)

```bash
chmod +x Planche-Contact-5.3.2-x86_64.AppImage
./Planche-Contact-5.3.2-x86_64.AppImage
```

Un seul fichier qui embarque Python, GTK 4 et toutes les bibliothèques nécessaires : rien à installer. Détails : [linux/README.fr.md](linux/README.fr.md).

### Windows

**Windows 10 (1809 ou ultérieure) et 11 — 64 bits**

[Télécharger `planche-contact-5.3.2-setup.exe`](https://github.com/gillesmagneville/planche-contact/releases/download/v5.3.2/planche-contact-5.3.2-setup.exe) et le lancer. L'installeur n'est pas signé : si SmartScreen avertit, cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**. Détails : [windows/README.fr.md](windows/README.fr.md).

Si vous voulez simplement utiliser Planche-Contact, **vous n'avez pas besoin de le compiler depuis les sources**.

---

## Qu'est-ce qui distingue Planche-Contact ?

Planche-Contact s'adresse aux photographes et aux collections d'images qui ont besoin d'un flux de travail simple, direct et professionnel, sans la complexité d'un système de gestion d'actifs numériques (DAM).

- **Pas de base de données**
- **Pas de catalogue**
- **Pas d'import d'images**
- Fonctionne directement à partir de vos dossiers d'images existants
- Prend en charge le **JPEG comme le RAW**
- Génère des planches contact professionnelles en **300 dpi**
- Crée des **documents PDF**
- Génère des **galeries HTML** responsives
- Fournit une **visionneuse d'images HTML** intégrée
- Permet le **téléchargement des images en pleine résolution**
- Affiche des informations **EXIF** personnalisables
- Prend en charge des **profils de présentation** réutilisables
- Offre un aperçu en direct avant la génération
- Inclut une interface **graphique et en ligne de commande**

---

## Fonctionnalités principales

### Planches contact professionnelles

Générez des planches contact de haute qualité à partir de dossiers d'images complets, avec des mises en page, des légendes, des thèmes et des options de présentation personnalisables.

Traitez toute une arborescence ou **choisissez les sous-dossiers à inclure**.

### Prise en charge du RAW

Traitez directement les fichiers RAW grâce à **LibRaw**, compatible avec les appareils de la plupart des grands fabricants.

### Légendes EXIF personnalisées

Affichez les métadonnées qui comptent pour vous (le nom du fichier s'affiche par défaut sous chaque photo), notamment :

- Nom de fichier
- Date
- Appareil
- Objectif
- Focale
- Ouverture
- Vitesse d'obturation
- ISO
- Dimensions de l'image
- Informations GPS

### Profils de présentation réutilisables

Enregistrez vos réglages favoris de mise en page, de légendes, de thème et de présentation sous forme de **profils JSON** réutilisables.

### Aperçu en direct

Prévisualisez la planche contact avant de générer les documents finaux.

### Export PDF

Générez des documents PDF haute résolution adaptés à l'impression, à l'archivage ou au partage.

Les légendes, titres et numéros de page sont aussi posés sur chaque page sous forme de texte invisible : les noms de fichiers peuvent être **sélectionnés, copiés et recherchés** dans n'importe quel lecteur PDF.

### Galeries HTML

Créez des galeries HTML responsives, consultables directement dans un navigateur web.

Les galeries générées incluent une visionneuse d'images intégrée dotée de fonctions telles que :

- Zoom
- Navigation entre les images
- Informations sur l'image
- Accès à l'image en pleine résolution
- Téléchargement de l'image

### Export CSV

Générez des index CSV contenant les informations des images, pour un traitement ultérieur ou un archivage.

### Clic droit depuis votre gestionnaire de fichiers

Faites un clic droit sur un dossier, ou sur une sélection de photos, et choisissez **Ouvrir dans Planche-Contact** : le programme s'ouvre avec ce dossier, ou avec ces seules photos. Disponible dans Nautilus (Linux, paquet `.deb`) et dans l'Explorateur de fichiers de Windows.

### Interface en ligne de commande

Utilisez Planche-Contact depuis des scripts ou des flux de travail automatisés grâce à son interface en ligne de commande.

### Linux et Windows

Les deux versions sont dans ce dépôt et font les mêmes planches à partir des mêmes réglages, avec les mêmes textes : la version [Linux](linux/README.fr.md) (moteur Python, fenêtre GTK 4) et la version [Windows](windows/README.fr.md) (moteur Rust, fenêtre native WinUI 3).

---

<p align="center">
<img src="linux/screenshots/main-window.png" width="1100" alt="Fenêtre principale">
</p>

---

# Sommaire

- [Pourquoi Planche-Contact ?](#pourquoi-planche-contact-)
- [Comparaison des flux de travail](#comparaison-des-flux-de-travail)
- [Exemples de résultats](#exemples-de-résultats)
- [Formats RAW pris en charge](#formats-raw-pris-en-charge)
- [Installation](#installation)
- [Compilation depuis les sources](#compilation-depuis-les-sources)
- [Documentation](#documentation)
- [Feuille de route](#feuille-de-route)
- [Contribuer](#contribuer)
- [Licence](#licence)

---

# Pourquoi Planche-Contact ?

Planche-Contact est conçu pour générer rapidement et simplement des planches contact photographiques professionnelles.

Contrairement aux applications de gestion d'actifs numériques (DAM), il n'exige ni import des images dans un catalogue ni maintenance d'une base de données. Il travaille directement à partir des dossiers existants et génère immédiatement des planches contact de haute qualité, des documents PDF, des galeries HTML responsives et des index CSV.

Idéal pour les photographes, les musées, les archives, les studios et les collections d'images.

---

# Comparaison des flux de travail

| Fonctionnalité | Planche-Contact | Flux de travail avec catalogue |
|:---------------|:---------------:|:------------------------------:|
| Base de données requise | ❌ | ✅ |
| Import des images | ❌ | ✅ |
| Gestion d'un catalogue | ❌ | ✅ |
| Traitement direct d'un dossier | ✅ | ⚠️ |
| Prise en charge du JPEG | ✅ | ✅ |
| Prise en charge du RAW | ✅ | ✅ |
| Planches contact 300 dpi | ✅ | ⚠️ |
| Export PDF | ✅ | ⚠️ |
| Galerie HTML responsive | ✅ | ⚠️ |
| Export d'un index CSV | ✅ | ❌ |
| Flux de travail léger | ✅ | ❌ |
| Libre et open source (GPL v3) | ✅ | variable |

---

# Exemples de résultats

<table>
<tr>

<td align="center" width="50%">

<b>Fenêtre principale</b><br><br>

<img src="linux/screenshots/main-window.png" alt="Fenêtre principale">

</td>

<td align="center" width="50%">

<b>Paramètres avancés</b><br><br>

<img src="linux/screenshots/advanced-settings.png" alt="Paramètres avancés">

</td>

</tr>

<tr>

<td align="center" width="50%">

<b>Planche contact générée</b><br><br>

<img src="linux/screenshots/contact-sheet.png" alt="Planche contact">

</td>

<td align="center" width="50%">

<b>Galerie HTML responsive</b><br><br>

<img src="linux/screenshots/html-gallery.png" alt="Galerie HTML">

</td>

</tr>

<tr>

<td align="center" width="50%">

<b>Visionneuse d'images HTML</b><br><br>

<img src="linux/screenshots/html-viewer.png" alt="Visionneuse d'images HTML">

</td>

<td align="center" width="50%">

<b>PDF généré</b><br><br>

<img src="linux/screenshots/pdf-preview.png" alt="PDF">

</td>

</tr>
</table>

---

## Pourquoi utiliser Planche-Contact ?

Un flux de travail type peut se résumer à ceci :

```text
Dossier d'images JPEG / RAW
        │
        ▼
  Planche-Contact
        │
        ├──► Planche contact
        │
        ├──► Document PDF
        │
        ├──► Galerie HTML
        │         │
        │         └──► Visionneuse d'images en pleine résolution
        │
        └──► Index CSV
```

Ni catalogue, ni base de données, ni import d'images ne sont nécessaires.

Planche-Contact est donc particulièrement utile lorsque vous voulez simplement **présenter, passer en revue, archiver ou partager un dossier d'images** sans mettre en place un flux de travail DAM complet.

---

# Nouveautés

La version **5.3.2** est la première commune à Linux et à Windows, et la première publication de la nouvelle version Windows native. Les deux sont de nouveau réunies dans **un seul dépôt**, avec une version et une page de téléchargement communes. Elles étaient auparavant dans [planche-contact-linux](https://github.com/gillesmagneville/planche-contact-linux) et [planche-contact-windows](https://github.com/gillesmagneville/planche-contact-windows) (voir le [CHANGELOG](CHANGELOG.fr.md)).

La version **5.3.1** est une version de maintenance. Sous Linux, le menu « Thème » de la fenêtre s'ouvre sur **Système**, la fenêtre principale n'a plus besoin de défiler sur un écran courant, et l'installation ou la désinstallation du paquet `.deb` redémarre vraiment Nautilus, si bien que l'entrée **Ouvrir dans Planche-Contact** apparaît ou disparaît aussitôt. Sous Windows, l'entrée du menu est au premier niveau du menu de Windows 11, et la fenêtre reprend l'agencement de celle de Linux.

La version **5.3.0** ajoute une entrée **Ouvrir dans Planche-Contact** au menu du clic droit du gestionnaire de fichiers : sur un dossier, ou sur une sélection de photos, dans Nautilus (Linux, paquet `.deb`) et dans l'Explorateur de Windows (premier niveau du menu de Windows 11). Le programme s'ouvre avec ce dossier, ou avec ces seules photos, et les résultats sont générés dans le même dossier. La ligne de commande gagne `--files-from`, qui traite une liste de photos.

La version **5.2.2** est une version de maintenance : le programme ne gagne aucune nouvelle fonctionnalité. L'installeur Windows parle maintenant les quatre langues du programme et propose ses raccourcis et une case « Lancer », les messages du journal et l'équivalent 24×36 des légendes suivent la langue du programme, les textes espagnols et allemands ont été relus, et la construction de l'AppImage est plus robuste.

La version **5.2.1** est une version de maintenance : le projet a maintenant un [code de conduite](CODE_OF_CONDUCT.fr.md), que les paquets embarquent, et ses scripts de construction sont écrits en anglais. Le programme lui-même ne change pas.

La version **5.2.0** répond à des demandes d'utilisateurs.

Parmi les points forts :

- Le **nom du fichier** s'affiche par défaut sous chaque photo dans l'interface graphique
- **PDF à texte sélectionnable** : noms de fichiers, titre et numéros de page se sélectionnent, se copient et se recherchent
- **Choix des sous-dossiers** à inclure (interface graphique, options `--include-dir` et `--include-dirs-file`)
- **AppImage** : un seul fichier pour toutes les distributions Linux, avec son empreinte SHA-256
- Documentation bilingue (anglais / français) et quatre manuels embarqués dans les paquets

Consultez les [notes de version](https://github.com/gillesmagneville/planche-contact/releases) pour la liste détaillée des changements de chaque version.

---

# Formats RAW pris en charge

Planche-Contact prend en charge les fichiers RAW grâce à **LibRaw**, ce qui garantit la compatibilité avec les appareils de la plupart des grands fabricants.

| Canon | Nikon | Sony | Fujifilm |
|-------|--------|-------|-----------|
| Panasonic | Olympus / OM System | Pentax | Leica |
| Hasselblad | Sigma | Phase One | et bien d'autres... |

---

# Installation

- **Linux** (`.deb`, AppImage, entrée du menu de Nautilus, ligne de commande) : [linux/README.fr.md](linux/README.fr.md)
- **Windows** (installeur, menu de l'Explorateur, ligne de commande) : [windows/README.fr.md](windows/README.fr.md)

---

# Compilation depuis les sources

```bash
git clone https://github.com/gillesmagneville/planche-contact.git
cd planche-contact
```

| Dossier | Contenu |
|---------|---------|
| [`linux/`](linux/README.fr.md) | La version Linux : moteur Python, fenêtre GTK 4, `.deb` et AppImage |
| [`windows/`](windows/README.fr.md) | La version Windows : moteur Rust, fenêtre WinUI 3, menu de l'Explorateur, installeur |
| `tools/` | Les scripts communs : numéro de version, notes de version, brouillon de release, contrôle des textes communs |

---

# Documentation

| Fichier | Description |
|---------|-------------|
| [README.fr.md](README.fr.md) · [🇬🇧](README.md) | Présentation du projet |
| Manuel Linux — [Français](linux/docs/planche-contact-manual.html) · [English](linux/docs/planche-contact-manual.en.html) · [Deutsch](linux/docs/planche-contact-manual.de.html) · [Español](linux/docs/planche-contact-manual.es.html) | Manuel d'utilisation complet (également ouvert par l'onglet « Aide » de l'application) |
| Manuel Windows — [Français](windows/docs/planche-contact-manual.html) · [English](windows/docs/planche-contact-manual.en.html) · [Deutsch](windows/docs/planche-contact-manual.de.html) · [Español](windows/docs/planche-contact-manual.es.html) | Le manuel de la version Windows |
| [linux/README.fr.md](linux/README.fr.md) · [🇬🇧](linux/README.md) | Installer et construire la version Linux |
| [windows/README.fr.md](windows/README.fr.md) · [🇬🇧](windows/README.md) | Installer et construire la version Windows |
| [CHANGELOG.fr.md](CHANGELOG.fr.md) · [🇬🇧](CHANGELOG.md) | Historique des versions |
| [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md) · [🇬🇧](CONTRIBUTING.md) | Guide de contribution |
| [PROJECT_CONTEXT.fr.md](PROJECT_CONTEXT.fr.md) · [🇬🇧](PROJECT_CONTEXT.md) | Notes pour les développeurs : ce que partagent les deux versions ; le détail est dans [linux/](linux/PROJECT_CONTEXT.fr.md) et [windows/](windows/PROJECT_CONTEXT.fr.md) |
| [windows/ARCHITECTURE.fr.md](windows/ARCHITECTURE.fr.md) · [🇬🇧](windows/ARCHITECTURE.md) | Architecture de la version Windows |
| [CODE_OF_CONDUCT.fr.md](CODE_OF_CONDUCT.fr.md) · [🇬🇧](CODE_OF_CONDUCT.md) | Règles de la communauté (Contributor Covenant 3.0) |
| [SECURITY.fr.md](SECURITY.fr.md) · [🇬🇧](SECURITY.md) | Politique de sécurité : comment signaler une vulnérabilité |
| LICENSE | GNU GPL v3 |

---

# Feuille de route

- ~~Internationalisation (i18n)~~ — **fait** : interface graphique, ligne de commande, galerie HTML générée et manuel d'utilisation (anglais, français, allemand, espagnol).
- ~~Modèles de planches contact personnalisés~~ — **fait** : légendes EXIF personnalisables (nom de fichier, date, appareil, objectif, focale, ouverture, vitesse d'obturation, ISO, dimensions, GPS), modèles de mise en page (grille, paysage, portrait, grandes vignettes, libre), thèmes clair/sombre/neutre/système avec couleurs personnalisées en option, et aperçu en direct avant la génération — le tout partagé entre les planches contact JPEG/PDF et la galerie HTML, et enregistrable sous forme de profils JSON réutilisables. Voir le [manuel d'utilisation](linux/docs/planche-contact-manual.html) ou la section « Avancé » de l'application pour le détail.
- Formats d'export supplémentaires
- Personnalisation du PDF améliorée

---

# Contribuer

Les contributions sont les bienvenues.

Que vous souhaitiez signaler un bug, suggérer une fonctionnalité, améliorer la documentation ou proposer du code, votre aide est appréciée.

Merci de lire **[CONTRIBUTING.fr.md](CONTRIBUTING.fr.md)** avant d'ouvrir une Issue ou une Pull Request.

En participant à ce projet, vous vous engagez à respecter son [Code de conduite](CODE_OF_CONDUCT.fr.md).

Pour signaler un problème de sécurité, merci de ne pas ouvrir d'Issue publique : suivez la [Politique de sécurité](SECURITY.fr.md).

---

# Licence

Planche-Contact est développé par **Gilles MAGNEVILLE**, avec l'aide de
[Claude.ai](https://claude.ai) (Anthropic).

Distribué selon les termes de la **GNU General Public License v3.0** (GPL-3.0-only).

Le code de conduite ([CODE_OF_CONDUCT.fr.md](CODE_OF_CONDUCT.fr.md)) est le _Contributor Covenant_ 3.0, adapté pour ce projet ; il est distribué sous sa propre licence, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.fr).

---

<p align="center">

⭐ <strong>Si Planche-Contact vous est utile, pensez à donner une étoile au projet.</strong>

</p>
