# Cloud Photos roadmap

[Overview](README.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

The first priority is a reliable local library on macOS. The milestones below describe proposed work. Their order can change as testing reveals problems.

## Now · Stabilize 0.4.x on macOS

- [ ] **Finder preview.** Test cold launch and an already running app. Verify multiple selection, arrows, Esc, zoom and paths with spaces or non-ASCII characters. Check every declared image type against real fixtures.
- [ ] **Folder safety.** Test the Syncthing flag twice on a disposable library. Confirm only one root is registered. Detect renamed Apple Photos libraries and exclude their contents.
- [ ] **Recovery.** Disconnect a test drive during indexing. Reconnect it and confirm the same album can resume without losing its catalog entries.
- [ ] **Accessibility and languages.** Move hard-coded preview labels into the locale files. Verify keyboard focus, VoiceOver labels and light and dark appearance.
- [ ] **Test baseline.** Classify the 31 failures shared with Lap 0.4.1. Replace brittle source extraction with behavior tests where possible.

## Next · Desktop builds

| Target | Ready for a preview when |
| --- | --- |
| Apple Silicon | A clean checkout builds, the app opens on a second Mac and the Finder and folder checks above pass. |
| Intel Mac | An x86_64 build opens a test library, decodes HEIC, plays a video and reopens its catalog after restart. |
| Windows x64 | A clean machine can install and uninstall the app. Unicode paths, drive letters, removable storage and file associations pass a smoke test. |

Before publishing binaries, review third-party redistribution terms, replace inherited release automation, verify the application identity and provide checksums and signing status for each package.

## Later · Android feasibility

Start with a read-only gallery prototype. Evaluate Android’s photo picker, folder permissions and thumbnail caching. Test a Syncthing-managed folder on a physical device, including offline use and permission revocation. Decide which desktop components can be reused after measuring startup time, memory use and battery impact.

## How to help

Pick a check above and share the platform, app version, steps and outcome in a [pull request](CONTRIBUTING.md). Use synthetic or public-domain photos and remove identifying metadata.
