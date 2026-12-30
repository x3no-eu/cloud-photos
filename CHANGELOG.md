# Cloud Photos changelog

[Overview](README.md) · [Roadmap](ROADMAP.md)

Versions below describe the fork. The starting point is [Lap v0.4.1](https://github.com/julyx10/lap/tree/v0.4.1).

## [0.4.4](https://github.com/x3no-eu/cloud-photos/commit/83772ebb56a67ee40a9dc0927588f026e7e8e934)

- Added a macOS Finder preview for individual images and selections. Arrow keys move between images and double-click toggles the zoom level.
- Declared viewer support for JPEG, PNG, HEIC, HEIF, TIFF, GIF, WebP, AVIF and BMP. Decoding depends on the system web view.
- Added the optional `--index-syncthing-pictures` launch flag. The app checks for the sync marker and overlapping album paths before adding Pictures.
- Excluded the standard Apple Photos library name and Syncthing housekeeping directories from this scan.

## [0.4.3](https://github.com/x3no-eu/cloud-photos/commit/b043fb1aa11adf1ebe76cb3c5a866dd8dc77150e)

- Restored the Golden Gate interface from the Intel Mac project, including the sidebar, gallery, viewer and settings.
- Moved development to a shared `main` branch.

## [0.4.2](https://github.com/x3no-eu/cloud-photos/commit/00fe1e85d5be76d8d2ac0ccb22c43119e3417b1b)

- Introduced the initial Apple Silicon reconstruction with date grouping, Polish defaults and a separate application identity.
- Disabled automatic updates from the original Lap release channel.
