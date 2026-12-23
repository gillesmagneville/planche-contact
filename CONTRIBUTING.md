# Contributing to Planche-Contact

🇫🇷 [Version française](CONTRIBUTING.fr.md)

Thank you for your interest in contributing to **Planche-Contact**. Bug reports, feature requests, documentation improvements, translations and code are all welcome.

This repository holds both versions: Linux in [`linux/`](linux/README.md), Windows in [`windows/`](windows/README.md).

By taking part in this project, you agree to follow its [Code of Conduct](CODE_OF_CONDUCT.md).

To report a **security problem**, please do not open a public Issue: follow the [Security Policy](SECURITY.md).

## Reporting Bugs

Open an Issue on GitHub with, as far as you can:

- your operating system and its version (on Windows: `winver`);
- the version of Planche-Contact ("About" tab) and how you installed it (`.deb`, AppImage, Windows installer, from source);
- what you did, what you expected, what happened, with the error messages or screenshots;
- for a generation problem, the `generation.log` file of the output folder;
- on Windows, the files `planche-contact-verb.log` (the menu entry) and `planche-contact-app.log` (the window) of the `%TEMP%` folder, if they exist;
- if the problem comes from a particular photo, the photo itself — only if you may share it.

## Suggesting Enhancements

Before opening a new Issue, please check whether the feature has already been requested. Explain the problem you are trying to solve, why the proposed solution would help, and possible alternatives.

## Contributing Code

1. Fork the repository and create a branch.
2. Keep your changes focused on a single feature or bug fix.
3. Run the tests of the system you changed: [Linux](linux/README.md#build-from-source), [Windows](windows/CONTRIBUTING.md).
4. Open a Pull Request with a clear description of your changes.

A change of behaviour of the engine is made on both sides, in the same pull request: see [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md#what-must-change-together). If you can only write one side, say so.

Keep the code readable, documented and consistent with the existing style; the Linux version must stay compatible with the supported Python versions (3.10+).

## Working method

- **Nothing is pushed directly to `main`.** Each change has its own branch, named after its kind: `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, and `release/X.Y.Z` for a release.
- **One pull request per change**, with a [Conventional Commits](https://www.conventionalcommits.org/) title; the scope may name the system: `fix(linux): …`, `feat(windows): …`, `docs: …`, `release: X.Y.Z`. The maintainer reviews and merges it (squash merge).
- The workflow builds and tests both systems on every pull request.
- A change that alters what the user sees adds its lines to the `[Unreleased]` section of `CHANGELOG.md` and `CHANGELOG.fr.md`, saying which system it concerns when it is only one, and updates the manuals.
- An AI assistant (Claude) works the same way: it opens the pull request, never merges it, never publishes a release, and never changes `VERSION` on its own.

## Publishing a release

1. On a `release/X.Y.Z` branch, set the version everywhere it is written: `tools/set-version.sh X.Y.Z` (or let `linux/build-deb.sh` do it when it asks for the new version). It also turns the `[Unreleased]` (`[Non publié]`) section into the section of the release, and opens a new empty one above it.
2. Check the notes that will be published, `tools/release-notes.sh X.Y.Z`, and `tools/set-version.sh --check`.
3. Open the pull request, titled exactly `release: X.Y.Z`, and merge it (squash merge).
4. On `main`, the workflow builds and tests everything, then prepares one **draft** release `vX.Y.Z` with the `.deb`, the AppImage, the Windows installer, their `.sha256` and the notes (English, then French). Pushing the tag `vX.Y.Z`, or starting the workflow by hand on `main`, does the same.
5. The maintainer reviews the draft on the Releases page, tries it, then **publishes** it: this creates the tag.

The other merges into `main` do not touch the draft. A published release is never changed by the workflow.

## Documentation

The documentation is bilingual: the English version is the default file (`X.md`) and the French version sits next to it (`X.fr.md`). What concerns both systems is at the root; what concerns one only is in its folder. When you change one language, please update the other too, or say so in your Pull Request.

## Translations

The interface is available in English, French, German and Spanish. The texts are in `linux/portfolio/locales/` and, word for word the same, in `windows/locales/`: change both (`tools/check-shared-texts.py` compares them). `en.py` must always stay complete: English is the fallback language. The texts that only the Windows version uses are described in [windows/CONTRIBUTING.md](windows/CONTRIBUTING.md#translating-the-interface).

## License

By contributing to this project, you agree that your contributions will be distributed under the GNU GPL v3.0 license (GPL-3.0-only).

The Code of Conduct is the Contributor Covenant 3.0, adapted for this project, and is distributed under its own license, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
