<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Travailler sur la version Windows

🇬🇧 [English version](CONTRIBUTING.md)

Les règles communes à Linux et à Windows (signaler un bug, pull requests,
publier une version) sont dans [CONTRIBUTING.fr.md](../CONTRIBUTING.fr.md), à
la racine du dépôt. Ce document décrit ce qui est propre à la version
Windows. Les chemins et les commandes partent du dossier `windows/`.

## Les programmes

Le projet compte trois programmes en deux langages (voir
[ARCHITECTURE.fr.md](ARCHITECTURE.fr.md)) :

| Partie | Où | Se construit sous |
|---|---|---|
| Moteur et gestionnaire du menu (Rust) | `engine/`, `shell-verb/` | Linux, pour Linux (tests) et pour Windows |
| Logique de la fenêtre (C#) | `app/PlancheContact.Core/` | Linux et Windows |
| La fenêtre elle-même (C#, WinUI 3) | `app/PlancheContact/` | Windows seulement |

Une machine Windows n'est pas nécessaire pour l'essentiel : le workflow
GitHub Actions construit et teste tout, fenêtre et installeur compris, à
chaque pull request.

### Se préparer sous Linux (Ubuntu/Debian)

```bash
git clone git@github.com:gillesmagneville/planche-contact.git ~/Projects/planche-contact
cd ~/Projects/planche-contact/windows

# Tests Rust, et tests C# avec le vrai moteur
sudo apt-get install build-essential dotnet-sdk-10.0 python3
cargo test
cargo build --release -p planche-contact-engine
dotnet run -c Release --project app/PlancheContact.Core.Tests
```

(Les tests C# utilisent `python3` pour vérifier que la fenêtre lit les
textes de `locales/` exactement comme la version Linux.)

Pour construire aussi les programmes Windows et l'installeur :

```bash
sudo apt-get install nsis gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

La cible Windows demande un Rust installé avec `rustup` : le Rust des
distributions ne la contient pas. `rust-toolchain.toml` choisit ensuite la
version de Rust tout seul.

### Se préparer sous Windows

Installez le [SDK .NET 10](https://dotnet.microsoft.com/download). Puis,
dans PowerShell, dans le dossier `windows/` :

```powershell
dotnet publish app/PlancheContact -c Release -r win-x64 -p:Platform=x64 -o dist\planche-contact
```

Il manque au dossier publié les deux programmes Rust. Prenez-les dans
l'artefact `engine-windows` d'une exécution du workflow (ou construisez-les
sous Linux) et copiez `planche-contact-engine.exe` dans
`dist\planche-contact\engine\` et `planche-contact-verb.exe` dans
`dist\planche-contact\`. Copiez `docs\planche-contact-manual*.html` dans
`dist\planche-contact\docs\` pour l'onglet Aide.
`dist\planche-contact\PlancheContact.exe` peut alors être lancé. Pour avoir
l'entrée du menu sans installer, lancez `planche-contact-verb.exe
--register` depuis ce dossier (`--unregister` la retire).

Pour lancer les tests C# sous Windows, indiquez-leur un moteur construit
pour Windows :

```powershell
$env:PLANCHE_CONTACT_ENGINE = "C:\chemin\vers\planche-contact-engine.exe"
dotnet run -c Release --project app/PlancheContact.Core.Tests
```

### Construire l'installeur

Sous Linux, à partir d'un dossier contenant la fenêtre publiée :

```bash
./build-installer.sh --app DOSSIER
```

ou d'un dossier complet (l'artefact `planche-contact-folder` d'une
exécution du workflow) :

```bash
./build-installer.sh --dist DOSSIER
```

L'installeur et son fichier `.sha256` sont écrits dans `dist/`.

### Vérifier toute la chaîne sous Windows

`selftest` fait ce que fait l'Explorateur sur **Ouvrir dans
Planche-Contact** et vérifie que la fenêtre apparaît à l'écran, qu'elle est
toujours là vingt secondes plus tard et qu'elle n'a journalisé aucune
erreur :

```powershell
cargo build -p planche-contact-verb --example selftest
target\debug\examples\selftest.exe                              # le programme installé
target\debug\examples\selftest.exe --dist dist\planche-contact  # un dossier publié
```

`simulate_explorer.exe CHEMIN...` (construit de la même façon) appelle le
gestionnaire du menu installé sur les chemins donnés. `tools\check-install.ps1
-Installer SETUP.exe` installe en silence, vérifie tout ce que l'installeur
a écrit, désinstalle et vérifie qu'il ne reste rien — sur une machine de
test, puisqu'il remplace la version installée.

## Rester au pas de la version Linux

Le moteur est une réécriture du moteur Python de `linux/portfolio/`, et
les deux doivent donner les mêmes résultats (voir « Le moteur » dans
`ARCHITECTURE.fr.md`). Un changement de comportement — une valeur de mise
en page, une légende, un thème, une colonne du CSV, la galerie — se fait
dans `linux/` et ici, dans la même pull request. Le module Rust à modifier est donné, pour chaque fichier Python,
par le tableau d'`ARCHITECTURE.fr.md`.

Si une commande ou un événement du moteur change, modifiez
`app/PlancheContact.Core/Engine/` avec, et augmentez
`events::PROTOCOL_VERSION` si un événement existant change de forme. Si une
extension de photo est ajoutée, ajoutez-la à `shell-verb/src/extensions.rs`.
Les tests échouent tant que les deux côtés ne sont pas d'accord.

## Traduire l'interface

Les textes sont ceux de la version Linux : `locales/en.py`, `fr.py`,
`de.py` et `es.py` reprennent mot pour mot ceux de `linux/portfolio/locales/`. Une
traduction se corrige donc dans les deux dossiers, dans la même pull request :
`tools/check-shared-texts.py`, à la racine, les compare (la CI le lance). Seul
`folder_picker.this_pc` n'existe que de ce côté.

Les quelques textes propres à la fenêtre Windows (clés `win.*`) sont dans
`locales/windows/en.py`, `fr.py`, `de.py` et `es.py`, de même forme. Ils se
corrigent ici. Après tout changement, lancez les tests C# : ils vérifient
que chaque clé utilisée par la fenêtre existe dans chaque langue, et que la
fenêtre lit les fichiers exactement comme Python.

Le texte de l'entrée du menu de l'Explorateur est dans
`shell-verb/src/labels.rs` et cité sur la dernière page de l'installeur
(`installer/installer.nsi`) : un test les compare.

**Pour ajouter une langue**, ajoutez-la d'abord à la version Linux, puis
copiez son fichier dans `locales/`, écrivez son fichier
`locales/windows/`, et ajoutez-la à `shell-verb/src/labels.rs` et à
`installer/installer.nsi`. Lancez `cargo test` et les tests C# : ils disent
ce qui manque.

## Mettre à jour le Windows App SDK ou .NET

La version du Windows App SDK est le `PackageReference` de
`app/PlancheContact/PlancheContact.csproj` ; celle du SDK .NET est dans
`global.json` et dans le workflow. Changez une chose à la fois, dans une
pull request à part : le workflow construit la fenêtre et la lance
(`selftest`), c'est ce qui dit si la nouvelle version fonctionne.

Après une mise à jour du Windows App SDK, regardez si
`app/PlancheContact/PublishWinUIResources.targets` est encore utile : son
en-tête explique comment le savoir.

## Style de code

- `cargo fmt` avant d'ouvrir une pull request.
- Rust stable seulement, aucune fonctionnalité nightly.
- La fenêtre contient le moins de logique possible : ce qui peut se décider
  sans fenêtre va dans `PlancheContact.Core`, avec un test.
- La fenêtre ne décode jamais une photo : vignettes et aperçus sont demandés
  au moteur.
- Rien n'est jamais chargé dans l'Explorateur : le gestionnaire du menu
  reste un serveur COM hors processus.
- Ce qui doit être écrit à deux endroits a un test qui les compare (voir
  « Ce qui doit changer ensemble » dans `ARCHITECTURE.fr.md`).
