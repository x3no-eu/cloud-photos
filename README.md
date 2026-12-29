# Cloud Photos

Cloud Photos is a macOS-focused fork of [Lap 0.4.1](https://github.com/julyx10/lap/tree/v0.4.1) by julyx10. It organizes photos and videos in folders on your Mac or external drives. It uses Lap’s Rust, Tauri and Vue codebase. The interface takes cues from macOS Photos.

## Cloud Photos 0.4.2

- Browse an edge-to-edge tile grid with quick year, month and day grouping in the library. Compact windows keep the grouping menu.
- Start at the most recent end of an ascending capture-date library.
- Use the system’s light or dark appearance. The initial language is Polish and can be changed in Settings.
- Keep the catalog and preferences separate from Lap under the application identifier `local.cloudphotos`. Upstream self-updates are disabled.

The app indexes folders you select. File synchronization is handled separately. There is no iCloud account connection. The project is independent of Apple and the original Lap maintainers.

## Build for Apple Silicon

Use an arm64 Mac with Xcode command line tools, Node.js 22.12 or newer, pnpm 10, stable Rust and Tauri CLI 2.

```sh
clear
git clone --recurse-submodules -b cloud-edition-m1 https://github.com/x3no-eu/cloud-photos.git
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
