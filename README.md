# Screen size vlv

<p align="center">
  <img src="Support/AppIcon.png" width="160" alt="Screen size vlv app icon">
</p>

<p align="center">
  <strong>Put the frontmost Mac window exactly where you want it—left, right, centered, or full screen—with a single global shortcut.</strong><br>
  A free, native, actively maintained alternative for the classic SizeUp-style everyday workflow.
</p>

<p align="center">
  <a href="https://github.com/VlV-515/screen-size-vlv/releases/tag/v1.2.0">Download v1.2.0</a> ·
  <a href="https://sourceforge.net/projects/screen-size-vlv/">SourceForge</a> ·
  <a href="#install">Install</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#what-it-does-not-do">Limits</a> ·
  <a href="https://github.com/VlV-515/screen-size-vlv">View source</a>
</p>

<p align="center">
  <img alt="macOS 13+" src="https://img.shields.io/badge/macOS-13%2B-555555?logo=apple&logoColor=white">
  <img alt="Swift 5.9+" src="https://img.shields.io/badge/Swift-5.9%2B-F05138?logo=swift&logoColor=white">
  <img alt="Version 1.2.0" src="https://img.shields.io/badge/version-1.2.0-0A84FF">
  <img alt="Native macOS app" src="https://img.shields.io/badge/SwiftUI%20%2B%20AppKit-native-0A84FF">
  <img alt="Price free" src="https://img.shields.io/badge/price-free-2EA44F">
  <img alt="License MIT" src="https://img.shields.io/badge/license-MIT-7C3AED">
</p>

## Why Screen size vlv?

Window management should feel immediate. Screen size vlv stays out of your way until you need it, then moves the frontmost window with a shortcut that works across your Mac. It is a focused replacement for the core workflow people loved in classic SizeUp: split a window left or right, center it at a useful size, or fill the usable screen.

It is built as a small native macOS app—not a subscription, not an account, and not a browser wrapper. The project is free, open source, and actively maintained for macOS 13 and later.

No account. No ads. No cloud. No tracking. Just faster window placement.

## See it in action

<p align="center">
  <img src="docs/assets/readme/action-left.png" width="48%" alt="A Finder window moved to the left half of the screen with the Left overlay">
  <img src="docs/assets/readme/action-right.png" width="48%" alt="A Finder window moved to the right half of the screen with the Right overlay">
</p>

<p align="center">
  <img src="docs/assets/readme/action-center.png" width="48%" alt="A Finder window centered with the Center overlay">
  <img src="docs/assets/readme/action-full-screen.png" width="48%" alt="A Finder window expanded to the usable screen with the Full Screen overlay">
</p>

<p align="center">
  <img src="docs/assets/readme/preferences-general.png" width="36%" alt="General preferences for Screen size vlv">
  <img src="docs/assets/readme/preferences-shortcuts.png" width="36%" alt="Shortcut preferences for Screen size vlv">
</p>

## Features

- **Left and right tiling**: place the frontmost window on the left or right half of its current display.
- **Smart center**: center the window while keeping its current size, or resize it to an absolute pixel size or a percentage of the visible display.
- **Usable full screen**: expand a window to the display's visible area, respecting the menu bar and Dock instead of entering the app's macOS full-screen mode.
- **Global shortcuts**: use Screen size vlv from any app, then record your own keyboard shortcuts whenever you prefer.
- **Menu bar controls**: run every action from the menu bar as well as from its shortcut; hide the icon if you want a quieter setup.
- **Visual confirmation**: an optional, non-interactive overlay makes every action obvious without stealing focus.
- **Per-display placement**: the target is calculated from the screen containing the frontmost window.
- **Launch at login**: optionally let macOS start it when you sign in.
- **English and Spanish (Mexico)**: switch the interface language from Preferences.
- **About screen**: find the app version, MIT license, GitHub profile, and project repository in Preferences or the menu bar.
- **Local preferences**: shortcut, language, appearance, and center-sizing choices stay on your Mac.
- **Native by design**: Swift, SwiftUI, AppKit, Carbon global hotkeys, Accessibility APIs, and ServiceManagement—no Electron and no background account.

## Install

### Download the app

1. Open the [Screen size vlv 1.2.0 release](https://github.com/VlV-515/screen-size-vlv/releases/tag/v1.2.0).
2. Download `screen-size-vlv-1.2.0-macos-unsigned.zip` and `screen-size-vlv-1.2.0-macos-unsigned.zip.sha256`.
3. Optional but recommended: verify the download from the folder that contains both files.

   ```bash
   shasum -a 256 -c screen-size-vlv-1.2.0-macos-unsigned.zip.sha256
   ```

4. Unzip the archive and move `Screen size vlv.app` to `/Applications`.
5. Control-click the app and choose **Open** on the first launch if macOS Gatekeeper asks for confirmation.
6. Grant Accessibility access when the app requests it, then use a shortcut or the menu bar icon.

> **Signing status:** v1.2.0 is ad-hoc signed for local distribution. It is not Developer ID signed or notarized by Apple, so Gatekeeper may warn on the first launch. Do not disable system-wide security settings; use Finder's **Open** confirmation for this app after checking that you downloaded it from the release above.

### SourceForge mirror

[Screen size vlv on SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary distribution channel. GitHub Releases remains the primary source for release notes and the matching source tag. When the v1.2.0 mirror files are available, download the same versioned ZIP and `.sha256` checksum there and follow the exact installation steps above.

### Build from source

Requirements:

- macOS 13 Ventura or newer
- Swift 5.9 or newer
- Xcode Command Line Tools

```bash
git clone https://github.com/VlV-515/screen-size-vlv.git
cd screen-size-vlv
swift build
./scripts/package-app.sh 1.2.0
```

The packaged app is written to `dist/Screen size vlv.app`. Open it from Finder after packaging.

## First run and Accessibility

macOS protects the ability to move windows belonging to other apps. Screen size vlv asks for **Accessibility** permission only so it can read and set the frame of the frontmost window.

1. Launch Screen size vlv.
2. Click the menu bar icon and choose **Preferences…**, or enable **Show preferences on launch** before your next launch.
3. In **General > Accessibility**, click **Request Accessibility Access**.
4. In macOS System Settings, enable Screen size vlv under **Privacy & Security > Accessibility**.
5. Return to any regular app window and press a shortcut.

The permission is checked by the packaged `.app` bundle, not just a development executable launched through SwiftPM.

## Shortcuts

| Action | Default shortcut | Behavior |
| --- | --- | --- |
| Left | `⌃⌘←` | Fits the frontmost window to the left half of its current display. |
| Right | `⌃⌘→` | Fits the frontmost window to the right half of its current display. |
| Center | `⌃⌘↓` | Centers the window, optionally resizing it first. |
| Full Screen | `⌃⌘↑` | Fits the window to the visible area of its current display. |

Open **Preferences > Shortcuts** to:

- Enable or disable all shortcuts.
- Record a new shortcut for any action.
- Clear an individual shortcut.
- Restore the defaults.
- Choose whether **Center** resizes the window, then set an absolute size (pixels) or relative width and height (percent of the visible display).

If a shortcut is cleared, that action remains available from the menu bar.

## How it behaves

Screen size vlv acts on the focused window of the frontmost app. It uses that window's center point to choose the display, then calculates the target frame from that display's **visible** frame.

- **Left / Right** use one half of the available width and the full available height.
- **Center** can preserve the current size, use a configured width and height, or use percentages of the current display.
- **Full Screen** fills the area available to normal windows; it does not toggle the target app into macOS full-screen Spaces.
- The visual overlay is optional. It is non-activating and ignores mouse input, so the window you were working with keeps focus.
- Global shortcuts can be turned off without quitting the app.

## Preferences

### General

- **Language:** English (default) or Spanish (Mexico).
- **Application:** start at login and optionally show Preferences when the app starts.
- **Appearance:** show or hide the menu bar icon, preference tooltips, and visual action overlay.
- **Accessibility:** see the current permission state, request access, or quit the app.

### Shortcuts

- Configure all four actions independently.
- Turn all global shortcuts on or off.
- Set Center to resize absolutely or relative to the display.
- Restore the original shortcut set in one click.

### About

- See the current app version and MIT license.
- Open the VLV GitHub profile, the project repository, or the license directly.
- Open it from **About Screen size vlv** in the menu bar.

## Data, imports, and exports

Screen size vlv is local-first:

- Preferences are stored locally with macOS user defaults.
- The app does not require an account and does not upload your settings.
- The app has no cloud sync, analytics, or remote configuration.
- **There is no import, export, backup, or restore file format in v1.2.0.** Settings cannot currently be transferred between Macs through the app.

Reinstalling the app normally does not by itself clear the local preference domain; deleting that macOS preference data resets the app's settings.

## What it does not do

This first release deliberately stays small. It is for fast placement of one frontmost window, not a complete desktop-orchestration suite.

Not included in v1.2.0:

- Window quarters, thirds, custom grids, margins, gaps, or saved layouts.
- Multi-window layout commands or window history / SnapBack.
- Spaces, Stage Manager, or virtual-desktop management.
- Per-app rules, automation workflows, or scripting APIs.
- Cloud accounts, subscriptions, telemetry, advertising, or in-app purchases.
- Settings import/export, backups, or sync.
- A notarized Developer ID build, Homebrew Cask, or Mac App Store distribution.

These omissions are intentional: Screen size vlv focuses on the four placements that are useful all day, with a small native footprint and a clear maintenance path for modern macOS.

## Releases and versioning

GitHub Releases are the primary download channel. Each release uses semantic versioning (`MAJOR.MINOR.PATCH`) and includes:

- a versioned macOS ZIP
- a SHA-256 checksum file
- release notes
- the matching Git tag, such as `v1.2.0`

[SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary mirror for Screen size vlv. It must contain the exact GitHub release ZIP and checksum—not a separate build. GitHub Releases remains the primary source for release notes and source tags.

For maintainers, build the release artifacts with:

```bash
./scripts/package-release.sh 1.2.0
```

This produces:

```text
dist/screen-size-vlv-1.2.0-macos-unsigned.zip
dist/screen-size-vlv-1.2.0-macos-unsigned.zip.sha256
```

See [docs/release.md](docs/release.md) for the reproducible release workflow and signing policy.

## Contributing and development

The app is intentionally straightforward to inspect and build:

```bash
swift build
./scripts/package-app.sh 1.2.0
git diff --check
```

- `Sources/ScreenSizeVLv`: application lifecycle, Accessibility window placement, global shortcuts, overlay, preferences, and localization.
- `Support`: bundle metadata and app icon.
- `scripts`: packaging and release helpers.
- `docs`: architecture, local testing, commands, and release documentation.

Please open an issue before proposing a broad feature so the focused scope stays deliberate.

## License

Screen size vlv is free software released under the [MIT License](LICENSE). Use it, study it, fork it, and make it yours.
