# Contribuer à Planche-Contact

🇬🇧 [English version](CONTRIBUTING.md)

Merci de l'intérêt que vous portez à **Planche-Contact**. Signalements de bugs, idées, améliorations de la documentation, traductions et code sont les bienvenus.

Ce dépôt contient les deux versions : Linux dans [`linux/`](linux/README.fr.md), Windows dans [`windows/`](windows/README.fr.md).

En participant à ce projet, vous acceptez d'en respecter le [Code de conduite](CODE_OF_CONDUCT.fr.md).

Pour signaler un **problème de sécurité**, merci de ne pas ouvrir d'Issue publique : suivez la [Politique de sécurité](SECURITY.fr.md).

## Signaler un bug

Ouvrez une Issue sur GitHub avec, autant que possible :

- votre système d'exploitation et sa version (sous Windows : `winver`) ;
- la version de Planche-Contact (onglet « À propos ») et la façon dont vous l'avez installé (`.deb`, AppImage, installeur Windows, depuis les sources) ;
- ce que vous avez fait, ce que vous attendiez, ce qui s'est passé, avec les messages d'erreur ou des captures d'écran ;
- pour un problème de génération, le fichier `generation.log` du dossier de sortie ;
- sous Windows, les fichiers `planche-contact-verb.log` (l'entrée du menu) et `planche-contact-app.log` (la fenêtre) du dossier `%TEMP%`, s'ils existent ;
- si le problème vient d'une photo précise, la photo elle-même — seulement si vous pouvez la partager.

## Proposer une amélioration

Avant d'ouvrir une nouvelle Issue, vérifiez que la fonctionnalité n'a pas déjà été demandée. Expliquez le problème que vous cherchez à résoudre, en quoi la solution proposée aiderait, et les autres solutions possibles.

## Contribuer du code

1. Créez un fork du dépôt et une branche.
2. Limitez vos changements à une seule fonctionnalité ou un seul correctif.
3. Lancez les tests du système modifié : [Linux](linux/README.fr.md#compilation-depuis-les-sources), [Windows](windows/CONTRIBUTING.fr.md).
4. Ouvrez une Pull Request qui décrit clairement vos changements.

Un changement de comportement du moteur se fait des deux côtés, dans la même pull request : voir [PROJECT_CONTEXT.fr.md](PROJECT_CONTEXT.fr.md#ce-qui-doit-changer-ensemble). Si vous ne pouvez écrire qu'un côté, dites-le.

Gardez un code lisible, documenté et cohérent avec le style existant ; la version Linux doit rester compatible avec les versions de Python prises en charge (3.10 et suivantes).

## Méthode de travail

- **Rien n'est poussé directement sur `main`.** Chaque changement a sa branche, nommée selon sa nature : `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, et `release/X.Y.Z` pour une version.
- **Une pull request par changement**, avec un titre au format [Conventional Commits](https://www.conventionalcommits.org/fr/) ; la portée peut nommer le système : `fix(linux): …`, `feat(windows): …`, `docs: …`, `release: X.Y.Z`. Le mainteneur la relit et la fusionne (squash merge).
- Le workflow construit et teste les deux systèmes à chaque pull request.
- Un changement visible par l'utilisateur ajoute ses lignes à la section `[Unreleased]` / `[Non publié]` de `CHANGELOG.md` et `CHANGELOG.fr.md`, en précisant le système s'il n'en concerne qu'un, et met à jour les manuels.
- Un assistant IA (Claude) travaille de la même façon : il ouvre la pull request, ne la fusionne jamais, ne publie jamais de release et ne change jamais `VERSION` de lui-même.

## Publier une version

1. Sur une branche `release/X.Y.Z`, mettre la version partout où elle est écrite : `tools/set-version.sh X.Y.Z` (ou laisser `linux/build-deb.sh` le faire quand il demande la nouvelle version). Le script transforme aussi la section `[Unreleased]` (`[Non publié]`) en section de la version, et en ouvre une nouvelle, vide, au-dessus.
2. Vérifier les notes qui seront publiées, `tools/release-notes.sh X.Y.Z`, et `tools/set-version.sh --check`.
3. Ouvrir la pull request, avec exactement pour titre `release: X.Y.Z`, et la fusionner (squash merge).
4. Sur `main`, le workflow construit et teste tout, puis prépare un **brouillon** de release `vX.Y.Z` avec le `.deb`, l'AppImage, l'installeur Windows, leurs `.sha256` et les notes (anglais, puis français). Pousser l'étiquette `vX.Y.Z`, ou lancer le workflow à la main sur `main`, fait la même chose.
5. Le mainteneur relit le brouillon sur la page des Releases, l'essaie, puis le **publie** : c'est ce qui crée l'étiquette.

Les autres fusions dans `main` ne touchent pas au brouillon. Une release publiée n'est jamais modifiée par le workflow.

## Documentation

La documentation est bilingue : la version anglaise est le fichier par défaut (`X.md`) et la version française est à côté (`X.fr.md`). Ce qui concerne les deux systèmes est à la racine ; ce qui n'en concerne qu'un est dans son dossier. Quand vous changez une langue, mettez l'autre à jour aussi, ou dites-le dans votre Pull Request.

## Traductions

L'interface existe en anglais, français, allemand et espagnol. Les textes sont dans `linux/portfolio/locales/` et, mot pour mot les mêmes, dans `windows/locales/` : changez les deux (`tools/check-shared-texts.py` les compare). `en.py` doit toujours rester complet : l'anglais est la langue de repli. Les textes propres à la version Windows sont décrits dans [windows/CONTRIBUTING.fr.md](windows/CONTRIBUTING.fr.md#traduire-linterface).

## Licence

En contribuant à ce projet, vous acceptez que vos contributions soient distribuées sous la licence GNU GPL v3.0 (GPL-3.0-only).

Le Code de conduite est le Contributor Covenant 3.0, adapté pour ce projet, et distribué sous sa propre licence, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
