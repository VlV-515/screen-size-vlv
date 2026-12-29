# Release workflow

GitHub Releases are the primary public download channel for Screen size vlv.

## Version policy

The project uses semantic versioning: `MAJOR.MINOR.PATCH`.

- `MAJOR`: breaking changes to documented behavior or distribution.
- `MINOR`: backwards-compatible features.
- `PATCH`: backwards-compatible fixes and documentation changes.

The version lives in `package.json`, and `version` in `Cargo.toml` must match; packaging stops if they differ. The current version is `2.2.0`.

## Build the assets

From the committed release state:

```bash
npm run check && npm test
cargo test --workspace
./scripts/package-release.sh
```

The file name carries the architecture of the Mac that builds it. The command creates:

```text
dist/screen-size-vlv-2.2.0-macos-arm64-unsigned.zip
dist/screen-size-vlv-2.2.0-macos-arm64-unsigned.zip.sha256
```

Verify the checksum from `dist` so the checksum file stays portable:

```bash
cd dist
shasum -a 256 -c screen-size-vlv-2.2.0-macos-arm64-unsigned.zip.sha256
```

Inspect the signed bundle before publishing:

```bash
codesign --verify --deep --strict --verbose=2 'dist/Screen size vlv.app'
plutil -p 'dist/Screen size vlv.app/Contents/Info.plist'
```

Then sign the update for the apps already installed. It asks for the password of the [key](#key-for-updates), and refuses an app without a certificate:

```bash
./scripts/package-update.sh
```

```text
dist/screen-size-vlv-2.2.0-macos-arm64.app.tar.gz
dist/latest.json
```

The app shows the notes up to `## Before updating` or `## Install`.

## Key for updates

Create it once, outside the repository, with a password:

```bash
mkdir -p ~/.tauri
npx tauri signer generate -w ~/.tauri/screen-size-vlv.key
```

Copy the content of `~/.tauri/screen-size-vlv.key.pub` to `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`. That half is public. While it is empty, the app does not look for updates.

**Keep a copy of `screen-size-vlv.key` and its password outside this Mac, and never publish them.** Without them no installed app can be updated again, and anyone who has them can sign updates. The first version with a key is installed by hand; the next ones arrive on their own.

To use another file, set `TAURI_SIGNING_PRIVATE_KEY_PATH`.

## Signing policy

macOS ties the Accessibility permission to the signature. Without a certificate every build is another app and loses it, so create one once, only for this Mac:

```bash
./scripts/local-certificate.sh
```

`package-app.sh` uses it from then on, and every version keeps the permission. The change from a build without it asks one last time. To check a build, compare this line with the one of the installed app. It must have the same `certificate leaf`:

```bash
codesign -d -r- 'dist/Screen size vlv.app'
```

**Do not delete `Screen size vlv local` from Keychain Access.** A new certificate is another signature, and everyone would have to give the permission again. Its key cannot be exported, so releases always come from this Mac. It lasts ten years.

Releases up to v2.1.0 are ad-hoc signed. From v2.2.0 they use the local certificate. None is signed with an Apple Developer ID certificate or notarized, so macOS warns on the first launch. This must be stated in the README and release notes. Do not claim notarization, a clean Gatekeeper launch, or App Store availability until those properties have been independently verified.

## Publish GitHub Release

Use the exact committed source that generated the assets:

```bash
git tag v2.2.0
git push origin main
git push origin v2.2.0
gh release create v2.2.0 \
  dist/screen-size-vlv-2.2.0-macos-arm64-unsigned.zip \
  dist/screen-size-vlv-2.2.0-macos-arm64-unsigned.zip.sha256 \
  dist/screen-size-vlv-2.2.0-macos-arm64.app.tar.gz dist/latest.json \
  --title "Screen size vlv 2.2.0" \
  --notes-file .github/release-notes/v2.2.0.md
```

Installed apps read `latest.json` from the release marked as latest, so a release without it leaves them without updates. Drafts and prereleases are not offered.

Verify the published release:

```bash
gh release view v2.2.0 --json assets,url,publishedAt,tagName,name
```

## SourceForge mirror

[Screen size vlv on SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary distribution channel. GitHub Releases remains the primary source for release notes and source tags.

Prepare the exact GitHub release payload before uploading it:

```bash
./scripts/prepare-sourceforge-release.sh
```

Upload only the ZIP, checksum, and release notes in `dist/sourceforge/v2.2.0/`. The mirror must use the same files and clearly state GitHub Releases as the primary source.
