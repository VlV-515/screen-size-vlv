# Release workflow

GitHub Releases are the primary public download channel for Screen size vlv.

## Version policy

The project uses semantic versioning: `MAJOR.MINOR.PATCH`.

- `MAJOR`: breaking changes to documented behavior or distribution.
- `MINOR`: backwards-compatible features.
- `PATCH`: backwards-compatible fixes and documentation changes.

The current public version is `1.2.0`. Its bundle version and short version are both `1.2.0`.

## Build the assets

From the committed release state:

```bash
swift build
./scripts/package-release.sh 1.2.0
```

The command creates:

```text
dist/screen-size-vlv-1.2.0-macos-unsigned.zip
dist/screen-size-vlv-1.2.0-macos-unsigned.zip.sha256
```

Verify the checksum from `dist` so the checksum file stays portable:

```bash
cd dist
shasum -a 256 -c screen-size-vlv-1.2.0-macos-unsigned.zip.sha256
```

Inspect the signed bundle before publishing:

```bash
codesign --verify --deep --strict --verbose=2 'dist/Screen size vlv.app'
plutil -p 'dist/Screen size vlv.app/Contents/Info.plist'
```

## Signing policy

The v1.2.0 release is ad-hoc signed only. It is not signed with an Apple Developer ID certificate and it is not notarized. This must be stated in the README and release notes. Do not claim notarization, a clean Gatekeeper launch, or App Store availability until those properties have been independently verified.

## Publish GitHub Release

Use the exact committed source that generated the assets:

```bash
git tag v1.2.0
git push origin main
git push origin v1.2.0
gh release create v1.2.0 \
  dist/screen-size-vlv-1.2.0-macos-unsigned.zip \
  dist/screen-size-vlv-1.2.0-macos-unsigned.zip.sha256 \
  --title "Screen size vlv 1.2.0" \
  --notes-file .github/release-notes/v1.2.0.md
```

Verify the published release:

```bash
gh release view v1.2.0 --json assets,url,publishedAt,tagName,name
```

## SourceForge mirror

[Screen size vlv on SourceForge](https://sourceforge.net/projects/screen-size-vlv/) is the secondary distribution channel. GitHub Releases remains the primary source for release notes and source tags.

Prepare the exact GitHub release payload before uploading it:

```bash
./scripts/prepare-sourceforge-release.sh 1.2.0
```

Upload only the ZIP, checksum, and release notes in `dist/sourceforge/v1.2.0/`. The mirror must use the same files and clearly state GitHub Releases as the primary source.
