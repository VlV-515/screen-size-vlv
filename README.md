<div align="center">

<img src="Support/AppIcon.png" width="148" alt="Screen size vlv icon: an amber window snapped to the left with a trail of color behind it">

# Screen size vlv

**One shortcut. Your window, exactly where you want it.**

Left, right, centered, or full screen, from any Mac app.<br>
Free, open source, and local.

[**Download v2.1.0**](https://github.com/VlV-515/screen-size-vlv/releases/tag/v2.1.0) · [Install](#install) · [Shortcuts](#shortcuts) · [What's new](.github/release-notes/v2.1.0.md) · [SourceForge](https://sourceforge.net/projects/screen-size-vlv/)

<img alt="Version 2.1.0" src="https://img.shields.io/badge/version-2.1.0-E6B450?style=flat-square&labelColor=0B0E14">
<img alt="macOS 13 or newer" src="https://img.shields.io/badge/macOS-13%2B-73B8FF?style=flat-square&logo=apple&logoColor=white&labelColor=0B0E14">
<img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust-Tauri%202-F26D78?style=flat-square&logo=rust&logoColor=white&labelColor=0B0E14">
<img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7FD962?style=flat-square&labelColor=0B0E14">

<img src="docs/assets/readme/demo.webp" width="860" alt="A window moves to the left half, the right half, the center, and the full screen, each time with a small notice">

</div>

## Shortcuts

| | Action | Default | What it does |
| :-: | --- | :-: | --- |
| <img src="docs/assets/readme/action-left.png" width="130" alt="Window on the left half"> | **Left** | `⌃⌘←` | Fills the left half of the display. |
| <img src="docs/assets/readme/action-right.png" width="130" alt="Window on the right half"> | **Right** | `⌃⌘→` | Fills the right half of the display. |
| <img src="docs/assets/readme/action-center.png" width="130" alt="Window in the center"> | **Center** | `⌃⌘↓` | Centers the window, and resizes it if you want. |
| <img src="docs/assets/readme/action-full-screen.png" width="130" alt="Window over the whole visible area"> | **Full Screen** | `⌃⌘↑` | Fills the visible area. It does not open a macOS full-screen Space. |

Record your own shortcuts, clear the ones you do not use, or turn them all off. Every action is also in the menu bar.

## Features

- **Right display, right size.** The target comes from the display that holds the window, without the menu bar and the Dock.
- **Center your way.** Keep the current size, set one in points, or use a percentage of the display.
- **Clear feedback.** An optional notice shows where the window went. It never takes focus or clicks.
- **Quiet.** No Dock icon, and you can hide the menu bar icon too. Open the app again to return to Preferences.
- **Dark, light, or system theme**, with the Ayu palette.
- **English and Spanish (Mexico).**
- **Starts at login**, if you want.
- **Updates itself, if you accept.** Signed versions only, and never without a click.
- **Private.** No account, ads, analytics, or cloud. Your settings stay on your Mac. The only connection is to the [updates](#updates) on GitHub, and you can turn off the automatic search.

<p align="center">
  <img src="docs/assets/readme/preferences-general.png" width="49%" alt="General preferences in the dark theme">
  <img src="docs/assets/readme/preferences-light.png" width="49%" alt="General preferences in the light theme">
</p>
<p align="center">
  <img src="docs/assets/readme/preferences-shortcuts.png" width="60%" alt="Shortcut preferences, with a custom shortcut for Left">
</p>

## Install

### Download the app

1. Open the [Screen size vlv 2.1.0 release](https://github.com/VlV-515/screen-size-vlv/releases/tag/v2.1.0).
2. Download `screen-size-vlv-2.1.0-macos-arm64-unsigned.zip` and `screen-size-vlv-2.1.0-macos-arm64-unsigned.zip.sha256`.
3. Optional but recommended: verify the download from the folder that contains both files.

   ```bash
   shasum -a 256 -c screen-size-vlv-2.1.0-macos-arm64-unsigned.zip.sha256
   ```

4. Unzip the archive and move `Screen size vlv.app` to `/Applications`.
5. Control-click the app and choose **Open** on the first launch if macOS Gatekeeper asks for confirmation.
6. Grant Accessibility access when the app requests it, then use a shortcut or the menu bar icon.

The download is for Macs with Apple silicon. On an Intel Mac, build from source.

> **Signing status:** v2.1.0 is ad-hoc signed for local distribution. It is not Developer ID signed or notarized by Apple, so Gatekeeper may warn on the first launch. Do not disable system-wide security settings; use Finder's **Open** confirmation for this app after checking that you downloaded it from the release above.

### SourceForge mirror

[Screen size vlv on SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary distribution channel. GitHub Releases remains the primary source for release notes and the matching source tag. When the v2.1.0 mirror files are available, download the same versioned ZIP and `.sha256` checksum there and follow the exact installation steps above.

### Build from source

Requirements:

- macOS 13 Ventura or newer
- Rust 1.88 or newer, from rustup
- Node.js 22 or newer
- Xcode Command Line Tools

```bash
git clone https://github.com/VlV-515/screen-size-vlv.git
cd screen-size-vlv
./scripts/package-app.sh
```

The packaged app is written to `dist/Screen size vlv.app`. Open it from Finder after packaging.

## First run

macOS protects the windows of other apps, so Screen size vlv needs **Accessibility** access to move them.

1. Open the app, then open it again to show **Preferences**. You can also use the menu bar icon.
2. In **General**, click **Request Accessibility Access**.
3. Turn on Screen size vlv in **System Settings > Privacy & Security > Accessibility**.
4. Go to any window and press a shortcut.

The permission stays when you update. Only when you come from 2.1.0 or earlier, or from a build without the same certificate, remove Screen size vlv from that list and add it again.

## Updates

On opening, and every 6 hours, the app asks GitHub for the latest release. When there is a new one, the menu bar menu says so. Nothing is downloaded or installed until you choose **Update and restart** in **Preferences > Updates**, and only versions signed by the author are accepted.

The app sends nothing about you or your windows, though GitHub sees your IP address, like any site. You can turn the search off there, and still use **Check now**. Version 2.1.0 and earlier do not have this: install the next one by hand.

## Performance

Moving a window takes about 10 ms, and the app uses about 15 MB of memory in the background. Preferences run in their own process, so closing the window gives all its memory back. [See the measurements](docs/benchmarks.md), including what got heavier since the Swift version.

## What it does not do

It places one window at a time, and that is on purpose. There are no quarters, thirds, grids, margins, saved layouts, window history, Spaces control, per-app rules, scripting, or settings import and export.

## Releases and versioning

GitHub Releases are the primary download channel. Each release uses semantic versioning (`MAJOR.MINOR.PATCH`) and includes:

- a versioned macOS ZIP
- a SHA-256 checksum file
- a signed update and `latest.json`, which installed apps read
- release notes
- the matching Git tag, such as `v2.1.0`

[SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary mirror for Screen size vlv. It must contain the exact GitHub release ZIP and checksum—not a separate build. GitHub Releases remains the primary source for release notes and source tags.

The version lives in `package.json`, and `Cargo.toml` must match. For maintainers, build the release artifacts with:

```bash
./scripts/package-release.sh
```

This produces:

```text
dist/screen-size-vlv-2.1.0-macos-arm64-unsigned.zip
dist/screen-size-vlv-2.1.0-macos-arm64-unsigned.zip.sha256
```

See [docs/release.md](docs/release.md) for the reproducible release workflow and signing policy.

## Development

```bash
npm ci
npm run check && npm test
cargo test --workspace
./scripts/package-app.sh
```

| Folder | Contents |
| --- | --- |
| `crates/core` | Placement, shortcut, settings, and text rules, without `unsafe` |
| `crates/agent` | The background app: hotkeys, window placement, overlay, menu bar |
| `crates/macos` | macOS services that both processes use |
| `src-tauri`, `src` | Preferences, in Tauri and Svelte |
| `Support` | Icon sources; `scripts/generate-app-icon.py` renders them |
| `docs` | Architecture, commands, local testing, and releases |
| `legacy/swift` | The last Swift version, 1.2.0 |

Please open an issue before you propose a broad feature, so the app stays small.

## License

Screen size vlv is free software released under the [MIT License](LICENSE). Use it, study it, fork it, and make it yours.
