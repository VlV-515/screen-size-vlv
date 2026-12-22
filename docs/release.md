# Release workflow

GitHub Releases are the primary public download channel for Screen size vlv.

## Version policy

The project uses semantic versioning: `MAJOR.MINOR.PATCH`.

- `MAJOR`: breaking changes to documented behavior or distribution.
- `MINOR`: backwards-compatible features.
- `PATCH`: backwards-compatible fixes and documentation changes.

The version lives in `package.json`, and `version` in `Cargo.toml` must match; packaging stops if they differ. The current version is `2.0.0`.

## Build the assets

From the committed release state:

```bash
npm run check && npm test
cargo test --workspace
./scripts/package-release.sh
```

The file name carries the architecture of the Mac that builds it. The command creates:

```text
dist/screen-size-vlv-2.0.0-macos-arm64-unsigned.zip
dist/screen-size-vlv-2.0.0-macos-arm64-unsigned.zip.sha256
```

Verify the checksum from `dist` so the checksum file stays portable:

```bash
cd dist
shasum -a 256 -c screen-size-vlv-2.0.0-macos-arm64-unsigned.zip.sha256
```

Inspect the signed bundle before publishing:

```bash
codesign --verify --deep --strict --verbose=2 'dist/Screen size vlv.app'
plutil -p 'dist/Screen size vlv.app/Contents/Info.plist'
```

## Signing policy

The v2.0.0 release is ad-hoc signed only. It is not signed with an Apple Developer ID certificate and it is not notarized. This must be stated in the README and release notes. Do not claim notarization, a clean Gatekeeper launch, or App Store availability until those properties have been independently verified.

## Publish GitHub Release

Use the exact committed source that generated the assets:

```bash
git tag v2.0.0
git push origin main
git push origin v2.0.0
gh release create v2.0.0 \
  dist/screen-size-vlv-2.0.0-macos-arm64-unsigned.zip \
  dist/screen-size-vlv-2.0.0-macos-arm64-unsigned.zip.sha256 \
  --title "Screen size vlv 2.0.0" \
  --notes-file .github/release-notes/v2.0.0.md
```

Verify the published release:

```bash
gh release view v2.0.0 --json assets,url,publishedAt,tagName,name
```

## SourceForge mirror

[Screen size vlv on SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary distribution channel. GitHub Releases remains the primary source for release notes and source tags.

Prepare the exact GitHub release payload before uploading it:

```bash
./scripts/prepare-sourceforge-release.sh
```

Upload only the ZIP, checksum, and release notes in `dist/sourceforge/v2.0.0/`. The mirror must use the same files and clearly state GitHub Releases as the primary source.
