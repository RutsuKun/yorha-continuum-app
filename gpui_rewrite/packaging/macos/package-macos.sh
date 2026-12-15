#!/usr/bin/env bash
set -euo pipefail

# Packages YoRHa Continuum (GPUI Rust) as a macOS .app + .dmg with Sparkle 2
# Preserves the exact CFBundleIdentifier, SUFeedURL, and SUPublicEDKey so existing
# macOS Electron users upgrade seamlessly via Sparkle 2!

CHANNEL="${1:-stable}"
ARCH="${2:-arm64}" # arm64 or x64

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
REPO_ROOT="$(cd "$ROOT_DIR/.." && pwd)"

CARGO_VERSION="$(awk '/\[workspace\.package\]/{f=1;next}/^\[/{f=0}f&&/version/{gsub(/.*=[[:space:]]*"|".*/,"");print;exit}' "$ROOT_DIR/Cargo.toml")"
VERSION="${APP_VERSION:-${CARGO_VERSION:-3.0.0}}"

if [ "$ARCH" = "arm64" ]; then
  RUST_TARGET="aarch64-apple-darwin"
  APPCAST_NAME="appcast-arm64.xml"
  DMG_SUFFIX="-arm64"
else
  RUST_TARGET="x86_64-apple-darwin"
  APPCAST_NAME="appcast.xml"
  DMG_SUFFIX=""
fi

PRODUCT_NAME="YoRHa Continuum"
BUNDLE_ID="yorha.continuum.app"
FEED_URL="https://launcher-updates.yasupa.de/${CHANNEL}/mac/${APPCAST_NAME}"

case "$CHANNEL" in
  beta)
    PRODUCT_NAME="YoRHa Continuum Beta"
    BUNDLE_ID="yorha.continuum.beta"
    ;;
  dev)
    PRODUCT_NAME="YoRHa Continuum Dev"
    BUNDLE_ID="yorha.continuum.dev"
    ;;
esac

echo "Building yorha-continuum for ${RUST_TARGET} (channel=${CHANNEL}, version=${VERSION})..."
APP_RELEASE_CHANNEL="$CHANNEL" APP_VERSION="$VERSION" \
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --target "$RUST_TARGET"

OUT_DIR="$ROOT_DIR/dist/macos/${CHANNEL}/${ARCH}"
APP_BUNDLE="$OUT_DIR/${PRODUCT_NAME}.app"
rm -rf "$APP_BUNDLE"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Frameworks" "$APP_BUNDLE/Contents/Resources"

cp "$ROOT_DIR/target/${RUST_TARGET}/release/yorha-continuum" "$APP_BUNDLE/Contents/MacOS/yorha-continuum"
cp "$REPO_ROOT/build/icons/mac/icon.icns" "$APP_BUNDLE/Contents/Resources/icon.icns"

# Embed Sparkle 2 framework (prepared by repo's `npm run prepare:sparkle`)
SPARKLE_SRC="$REPO_ROOT/native/sparkle/vendor/Sparkle.framework"
if [ -d "$SPARKLE_SRC" ]; then
  cp -R "$SPARKLE_SRC" "$APP_BUNDLE/Contents/Frameworks/Sparkle.framework"
else
  echo "WARNING: Sparkle.framework not found at $SPARKLE_SRC (run 'npm run prepare:sparkle' first)"
fi

# Read Sparkle EdDSA public key from macOS Keychain
SPARKLE_PUBKEY="${SUPublicEDKey:-}"
if [ -z "$SPARKLE_PUBKEY" ] && [ -x "$REPO_ROOT/native/sparkle/vendor/bin/generate_keys" ]; then
  SPARKLE_PUBKEY="$("$REPO_ROOT/native/sparkle/vendor/bin/generate_keys" -p 2>/dev/null || true)"
fi

cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${PRODUCT_NAME}</string>
  <key>CFBundleDisplayName</key><string>${PRODUCT_NAME}</string>
  <key>CFBundleIdentifier</key><string>${BUNDLE_ID}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>yorha-continuum</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>SUFeedURL</key><string>${FEED_URL}</string>
  <key>SUPublicEDKey</key><string>${SPARKLE_PUBKEY}</string>
  <key>SUEnableAutomaticChecks</key><true/>
  <key>SUAllowsAutomaticUpdates</key><false/>
  <key>SUAutomaticallyUpdate</key><false/>
</dict>
</plist>
EOF

# Ad-hoc or Developer ID codesign
SIGN_ID="${CODESIGN_IDENTITY:--}"
codesign --force --deep --sign "$SIGN_ID" "$APP_BUNDLE"

DMG_PATH="$OUT_DIR/${PRODUCT_NAME}-${VERSION}${DMG_SUFFIX}.dmg"
hdiutil create -volname "${PRODUCT_NAME}" -srcfolder "$APP_BUNDLE" -ov -format UDZO "$DMG_PATH"

# Generate Sparkle 2 appcast if generate_appcast is available
if [ -x "$REPO_ROOT/native/sparkle/vendor/bin/generate_appcast" ]; then
  "$REPO_ROOT/native/sparkle/vendor/bin/generate_appcast" \
    --download-url-prefix "https://launcher-updates.yasupa.de/${CHANNEL}/mac/" \
    "$OUT_DIR"
  if [ "$ARCH" = "arm64" ] && [ -f "$OUT_DIR/appcast.xml" ]; then
    mv "$OUT_DIR/appcast.xml" "$OUT_DIR/appcast-arm64.xml"
  fi
fi

echo "Done: $DMG_PATH"
