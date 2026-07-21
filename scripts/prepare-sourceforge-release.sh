#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-}"
if [[ -z "$VERSION" ]]; then
  echo "Usage: ./scripts/prepare-sourceforge-release.sh <version>" >&2
  exit 64
fi

APP_NAME="screen-size-vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
SOURCEFORGE_DIR="$DIST_DIR/sourceforge/v$VERSION"
ARCHIVE_NAME="$APP_NAME-$VERSION-macos-unsigned.zip"

if [[ ! -f "$DIST_DIR/$ARCHIVE_NAME" || ! -f "$DIST_DIR/$ARCHIVE_NAME.sha256" ]]; then
  "$ROOT_DIR/scripts/package-release.sh" "$VERSION"
fi

rm -rf "$SOURCEFORGE_DIR"
mkdir -p "$SOURCEFORGE_DIR"
cp "$DIST_DIR/$ARCHIVE_NAME" "$SOURCEFORGE_DIR/$ARCHIVE_NAME"
cp "$DIST_DIR/$ARCHIVE_NAME.sha256" "$SOURCEFORGE_DIR/$ARCHIVE_NAME.sha256"
cp "$ROOT_DIR/.github/release-notes/v$VERSION.md" "$SOURCEFORGE_DIR/README-v$VERSION.md"

echo "Prepared $SOURCEFORGE_DIR"
echo "Create a SourceForge project before uploading these exact release files."
