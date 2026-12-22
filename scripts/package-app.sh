#!/usr/bin/env bash
# Builds a release version and leaves it signed in "dist/Screen size vlv.app".
set -euo pipefail

APP_BUNDLE_NAME="Screen size vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILT_APP="$ROOT_DIR/target/release/bundle/macos/$APP_BUNDLE_NAME.app"
APP_DIR="$ROOT_DIR/dist/$APP_BUNDLE_NAME.app"

# rustup installs here; a shell opened before the install does not have it in PATH.
if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null; then
  echo "Rust is missing. Install it with rustup." >&2
  exit 1
fi

cd "$ROOT_DIR"
VERSION="$(node -p "require('./package.json').version")"
CARGO_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
if [[ "$VERSION" != "$CARGO_VERSION" ]]; then
  echo "Versions differ: package.json has $VERSION, Cargo.toml has $CARGO_VERSION" >&2
  exit 1
fi

[[ -d node_modules ]] || npm ci

# Signing happens below, once, on the final copy.
env -u APPLE_SIGNING_IDENTITY npm run tauri build -- --bundles app

mkdir -p "$ROOT_DIR/dist"
rm -rf "$APP_DIR"
ditto "$BUILT_APP" "$APP_DIR"
codesign --force --deep --sign - "$APP_DIR"
codesign --verify --deep --strict "$APP_DIR"

echo "Packaged $APP_DIR"
echo "Version $VERSION"
echo "Signature: ad-hoc only. No Developer ID. Not notarized."
