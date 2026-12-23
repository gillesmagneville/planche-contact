# Changelog

🇬🇧 [English version](CHANGELOG.md)

Toutes les évolutions importantes de **Planche-Contact**, pour Linux et pour Windows, sont documentées dans ce fichier.

Le projet suit les recommandations de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et du [versionnage sémantique](https://semver.org/lang/fr/). Le numéro de version est commun aux deux systèmes. Jusqu'à la 5.3.1, chaque version avait son propre dépôt : l'historique détaillé est dans [linux/CHANGELOG.fr.md](linux/CHANGELOG.fr.md) et [windows/CHANGELOG.fr.md](windows/CHANGELOG.fr.md).

## [Non publié]

### Modifié

- **Un seul dépôt pour Linux et Windows**, `planche-contact` : il réunit `planche-contact-linux` (maintenant dans `linux/`) et `planche-contact-windows` (maintenant dans `windows/`), avec tout leur historique. Le numéro de version, les releases, la licence et les documents communs sont partagés ; les programmes eux-mêmes ne changent pas.
- Tous les liens (documents, manuels, onglet « À propos », paquet `.deb`, métadonnées AppStream, installeur) pointent vers `github.com/gillesmagneville/planche-contact`.
- Le `.deb` et l'AppImage sont maintenant eux aussi construits et testés automatiquement, comme l'installeur Windows ; un seul brouillon de release rassemble tous les paquets.
- `linux/build-deb.sh` augmente la version partout où elle est écrite (`tools/set-version.sh`) et gagne une option `--yes`.

## [5.3.1] - 2026-12-01

Dernière version faite dans deux dépôts séparés. En résumé :

- **Linux** : le menu « Thème » s'ouvre sur « Système » ; la fenêtre principale n'a plus besoin de défiler sur un écran courant ; installer ou désinstaller le `.deb` redémarre vraiment Nautilus ([détails](linux/CHANGELOG.fr.md)).
- **Windows** : « Ouvrir dans Planche-Contact » est au premier niveau du menu de Windows 11 ; la fenêtre suit le format régional pour sa langue et reprend l'agencement de la fenêtre Linux ; le PDF embarque ses polices ; l'installeur propose de désinstaller la version précédente ([détails](windows/CHANGELOG.fr.md)).
