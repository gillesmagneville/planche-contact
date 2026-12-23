# Planche-Contact — Contexte du projet

🇬🇧 [English version](PROJECT_CONTEXT.md)

**Planche-Contact** produit des planches contact photographiques de haute qualité (300 dpi) à partir d'un dossier de photos, sans base de données ni catalogue : planches JPEG, PDF à texte sélectionnable, galerie HTML et index CSV. Ce document dit ce que partagent les versions Linux et Windows. La référence technique complète de chacune est dans son dossier :

- Linux : [linux/PROJECT_CONTEXT.fr.md](linux/PROJECT_CONTEXT.fr.md)
- Windows : [windows/PROJECT_CONTEXT.fr.md](windows/PROJECT_CONTEXT.fr.md) et [windows/ARCHITECTURE.fr.md](windows/ARCHITECTURE.fr.md)

## Organisation du dépôt

| Où | Quoi |
|---|---|
| `linux/` | Moteur Python (`portfolio/`), fenêtre GTK 4, entrée de Nautilus, `.deb` et AppImage |
| `windows/` | Moteur Rust, fenêtre WinUI 3 (C#), entrée de l'Explorateur, installeur NSIS |
| `tools/` | `set-version.sh`, `release-notes.sh`, `draft-release.sh`, `check-shared-texts.py` |
| `VERSION` | La version du projet, commune aux deux systèmes |
| `.github/workflows/build.yml` | Construit et teste tout, prépare les brouillons de release |

## Ce qui doit changer ensemble

- **Les résultats sont les mêmes sur les deux systèmes.** Le moteur Python est la référence ; le moteur Rust en est une réécriture, règle par règle. Un changement de comportement (mise en page, légende, thème, CSV, galerie, profil) se fait dans `linux/portfolio/` et dans `windows/engine/`, dans la même pull request. Le tableau de `windows/ARCHITECTURE.fr.md` donne le module Rust de chaque fichier Python.
- **Les textes sont les mêmes** : `linux/portfolio/locales/` et `windows/locales/`, comparés par `tools/check-shared-texts.py`. Les textes propres à la fenêtre Windows sont dans `windows/locales/windows/`.
- **Le fichier de réglages et les profils** ont les mêmes clés sur les deux systèmes.
- **Les manuels** (`linux/docs/`, `windows/docs/`) sont séparés, dans les mêmes quatre langues.

## Décisions

- **Un seul dépôt** (décembre 2026). Les deux versions étaient dans `planche-contact-linux` et `planche-contact-windows`. Tout leur historique a été importé ; les numéros `(#N)` des anciens commits renvoient aux pull requests de ces dépôts, où restent aussi les releases jusqu'à la 5.3.1.
- **Une seule version et une seule release** pour les deux systèmes, même quand un changement n'en concerne qu'un.
- **Le `.deb` est construit sous Ubuntu 26.04**, dans un conteneur de la CI : il embarque un environnement Python, qui ne fonctionne qu'avec la version de Python du système où il a été construit. L'AppImage sert aux autres distributions.
- **La CI ne prépare un brouillon de release** que pour une étiquette `v*`, pour la fusion d'une pull request `release: X.Y.Z`, ou quand on la lance à la main sur `main`. Le mainteneur le publie.
- **`VERSION` ne change que pour une release**, par `tools/set-version.sh` (que `linux/build-deb.sh` lance quand on lui demande une nouvelle version). Un assistant IA ne le change jamais de lui-même.
