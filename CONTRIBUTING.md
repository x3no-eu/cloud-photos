# Contributing to Cloud Photos

[Overview](README.md) · [Roadmap](ROADMAP.md) · [Original Lap project](https://github.com/julyx10/lap)

Cloud Photos is a fork of Lap 0.4.1. Contributions to the Golden Gate interface, Finder integration, translations and local library workflows belong here. Check whether a bug also occurs in the original Lap before reporting it upstream.

## Start with a small change

1. Fork **x3no-eu/cloud-photos** and clone your fork with submodules. Follow [Build on macOS](README.md#build-on-macos) for dependencies and resources.
2. Create a topic branch from `main`. Keep unrelated changes separate.
3. Reproduce the problem with a disposable folder. If testing synchronization, use a separate test share with no personal files.
4. Open a pull request against **x3no-eu/cloud-photos → main**. GitHub may suggest the original Lap repository as the base. Check the owner before submitting.

## Find the relevant code

| Area | Entry points |
| --- | --- |
| Library and navigation | [Home.vue](src-vite/src/views/Home.vue), [Content.vue](src-vite/src/components/Content.vue) |
| Appearance | [Gallery styles](src-vite/src/assets/cloud-photos.css), [Settings styles](src-vite/src/assets/cloud-settings.css) |
| Finder and startup | [Rust events](src-tauri/src/main.rs), [App.vue](src-vite/src/App.vue), [FinderPreview.vue](src-vite/src/components/FinderPreview.vue) |
| Strings | [Polish](src-vite/src/locales/pl.json), [English](src-vite/src/locales/en.json) |
| Catalog | [SQLite storage](src-tauri/src/t_sqlite.rs) |

## Run checks

From the repository root after installing dependencies, run the focused startup tests and build the frontend.

```sh
clear
pnpm --dir src-vite test:startup
pnpm --dir src-vite build
git diff --check
```

For the full frontend suite, run the following from the repository root.

```sh
clear
(cd src-vite && node --experimental-vm-modules --test tests/*.test.mjs)
```

On the M1 development machine, 0.4.4 and the Lap 0.4.1 baseline each recorded 290 passes and 31 failures. Compare failing test names on your branch against a clean checkout of `main` using the same Node version. Report new failures separately. For Rust or packaging changes, build the affected target and state which hardware you used.

## Verify the user workflow

- **Finder** — open two test files together, including one with a space in its name. Check arrows, fit, actual size and Esc. Verify the catalog count stays unchanged.
- **Syncthing** — use a disposable macOS account with a test Pictures folder. Try a missing marker, a valid marker and a second launch. Check excluded folders and compare original file hashes before and after indexing.
- **Interface** — check a narrow window, both appearance modes and keyboard navigation. Include before and after screenshots using a synthetic library.

## Report problems and protect privacy

If Issues are available, report one reproducible problem at a time. Include the commit or version, OS, CPU architecture, expected result and actual result. A test or documentation correction can also be submitted directly as a pull request.

Keep personal photos, file paths, EXIF locations, catalog databases, signing keys and Syncthing credentials out of reports and commits. Do not publish private artwork, model weights, downloaded sidecars or build outputs. For security concerns, use private vulnerability reporting if enabled.

Retain upstream attribution and document new third-party dependencies. Cloud Photos is distributed under [GPL-3.0-or-later](LICENSE).
