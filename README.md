# Cloud Photos

Cloud Photos is a macOS-focused fork of [Lap 0.4.1](https://github.com/julyx10/lap/tree/v0.4.1) by julyx10. It organizes photos and videos in folders on your Mac or external drives. It uses Lap’s Rust, Tauri and Vue codebase. The interface takes cues from macOS Photos.

## Cloud Photos 0.4.3

- Restores the Golden Gate interface, with a redesigned sidebar, photo grid, media viewer and settings window.
- Groups photos by date and provides thumbnail sizing controls in the library.
- Starts in Polish. The language can be changed in Settings.
- Keeps its catalog and preferences separate from Lap under `local.cloudphotos`. Upstream self-updates are disabled.

The public build uses the bundled Lap icon. Personal artwork is excluded from Git.

The app indexes folders you select. File synchronization is handled separately. There is no iCloud account connection. The project is independent of Apple and the original Lap maintainers.

## Platforms

The shared development branch is `main`. The current build targets Apple Silicon. Intel macOS and Windows require separate build checks. Android is planned and has no supported build yet.

## Build for Apple Silicon

Use an arm64 Mac with Xcode command line tools, Node.js 22.12 or newer, pnpm 10, stable Rust and Tauri CLI 2.

```sh
clear
git clone --recurse-submodules -b main https://github.com/x3no-eu/cloud-photos.git
cd cloud-photos
brew install nasm pkg-config autoconf automake libtool cmake
pnpm --dir src-vite install --frozen-lockfile
./scripts/download_models.sh
./scripts/download_ffmpeg_sidecar.sh
pnpm dlx @tauri-apps/cli@2 build --bundles app --target aarch64-apple-darwin
```

The app bundle is written under `src-tauri/target/aarch64-apple-darwin/release/bundle/macos/`. Use the source tag and platform instructions in the [upstream documentation](README-Lap.md) for context on the original project.

## License and credits

[GPL-3.0-or-later](LICENSE). Original project by [julyx10 and contributors](https://github.com/julyx10/lap). macOS interface changes by x3no-eu. See [third-party notices](THIRD_PARTY_NOTICES.txt) for libraries, media tools and model terms.
