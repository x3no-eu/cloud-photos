![Cloud Photos — Your photos, in the folders you already use.](docs/cloud-photos/header.svg)

<div align="center">

[**Po polsku**](README.pl.md) · [Build on macOS](#build-on-macos) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

</div>

# Cloud Photos

Cloud Photos is a local photo and video manager with a macOS Photos-inspired interface. **It is an independent fork of [Lap 0.4.1](https://github.com/julyx10/lap/tree/v0.4.1)** by [julyx10](https://github.com/julyx10) and contributors.

Add a folder from your Mac, an external drive or a Syncthing share. Cloud Photos builds a searchable catalog while the originals stay in their existing folders. You can also open a few images directly from Finder without adding them to the catalog.

**[Download 0.4.4 for Apple Silicon · ZIP](https://github.com/x3no-eu/cloud-photos/releases/download/cloud-photos-0.4.4/Cloud-Photos-0.4.4-macOS-arm64.zip)** · [Release notes and SHA-256](https://github.com/x3no-eu/cloud-photos/releases/tag/cloud-photos-0.4.4)

Extract the archive and drag Cloud Photos to Applications. This preview is signed locally and has no Apple notarization. Gatekeeper may block first launch. The Intel build is planned separately. The public ZIP omits the two InsightFace models, so face recognition is unavailable.

![Light mode with a grid of colorful summer photos](docs/cloud-photos/gallery.jpg)

<details>
<summary>Dark mode · Polish interface with the photo information panel</summary>

![Dark mode with a selected portrait and the details panel](docs/cloud-photos/details.jpg)

</details>

*Screenshots from the browser demo of the 0.4.4 interface. All 16 photos are AI-generated and the metadata is fictional.*

## Two ways to browse

| Open a folder | Open a selection |
| --- | --- |
| Add a folder as an album. Browse by date, adjust the grid and inspect metadata. | In Finder, select one or more images and choose **Open With → Cloud Photos**. |
| Use Lap’s local search and duplicate detection on indexed media. | Press **←** or **→** to move through the selection. Double-click to switch between fit and actual size. Press **Esc** to close. |

The **Golden Gate** interface brings the sidebar, grid, viewer and settings together. Polish is the initial language. You can change it in Settings. Some Finder preview controls still use Polish labels.

## Your library and sync

- **One copy of each original.** Indexing leaves files in place. Edits, moves and deletions can affect real files and propagate through your sync service. Keep a separate backup.
- **Your choice of sync.** Syncthing handles transfers between devices. Cloud Photos reads local files. It does not sign in to iCloud or upload a library to a Cloud Photos account.
- **Separate catalogs.** On macOS, Cloud Photos stores its catalog under `~/Library/Application Support/local.cloudphotos/`. It leaves the Lap catalog separate and disables Lap’s automatic updater.

### Optional Syncthing setup

If Syncthing already manages `~/Pictures`, quit Cloud Photos and run this once after installing the app in Applications.

```sh
clear
open "/Applications/Cloud Photos.app" --args --index-syncthing-pictures
```

The app checks for the `.stfolder` marker. It skips registration if the library already contains that folder, an ancestor or a subfolder. It excludes `Photos Library.photoslibrary`, `.stversions`, `.stfolder`, `.thumbnails` and `.Trash` by name. If your Apple library has another name, add only your media subfolders manually. For other sync locations, add the folder as an album.

## Platform status

| Target | 0.4.4 status |
| --- | --- |
| macOS · Apple Silicon | ARM64 app built on M1. Finder and sync workflows still need end-to-end testing. |
| macOS · Intel | Earlier interface developed on Intel. Current build unverified. |
| Windows | Desktop port planned for validation. |
| Android | Planned. No APK available. |

All targets share [`main`](https://github.com/x3no-eu/cloud-photos/tree/main). See the [roadmap](ROADMAP.md) for milestones and acceptance checks.

## Build on macOS

Use an Apple Silicon Mac with Xcode Command Line Tools, Homebrew, stable Rust, Node.js 22.12+ and pnpm 10. The download scripts fetch the model files and FFmpeg tools. Review the [third-party notices](THIRD_PARTY_NOTICES.txt) before redistribution.

```sh
clear
git clone --recurse-submodules https://github.com/x3no-eu/cloud-photos.git
cd cloud-photos
brew install nasm pkg-config autoconf automake libtool cmake
pnpm --dir src-vite install --frozen-lockfile
./scripts/download_models.sh
./scripts/download_ffmpeg_sidecar.sh
pnpm dlx @tauri-apps/cli@2 build --bundles app --target aarch64-apple-darwin
```

Look for `Cloud Photos.app` under `src-tauri/target/aarch64-apple-darwin/release/bundle/macos/`. Building from this repository uses the bundled Lap icon. The ARM64 ZIP uses a separate icon. Installing the app leaves your default viewer and Dock preferences unchanged.

## Project notes

[Developer guide](CONTRIBUTING.md) · [Version history](CHANGELOG.md) · [Original Lap README](README-Lap.md) · [Upstream source](https://github.com/julyx10/lap)

Cloud Photos uses Rust, Tauri, Vue and SQLite. Original work by julyx10 and the Lap contributors. Fork maintained by [x3no-eu](https://github.com/x3no-eu). Independent of Apple, Syncthing and the upstream maintainers.

[GPL-3.0-or-later](LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.txt)
