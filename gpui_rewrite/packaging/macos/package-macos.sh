#!/usr/bin/env bash
set -euo pipefail

# Packages YoRHa Continuum (GPUI Rust) as a macOS .app + .dmg with Sparkle 2.
# Preserves the exact CFBundleIdentifier, SUFeedURL, and SUPublicEDKey so existing
# macOS Electron users upgrade seamlessly via Sparkle 2.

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
elif [ "$ARCH" = "x64" ]; then
  RUST_TARGET="x86_64-apple-darwin"
  APPCAST_NAME="appcast.xml"
else
  echo "ERROR: Unsupported architecture '$ARCH' (expected 'arm64' or 'x64')" >&2
  exit 1
fi

PRODUCT_NAME="YoRHa Continuum"
ARTIFACT_PREFIX="yorha-continuum"
BUNDLE_ID="yorha.continuum.app"
ICON_DIR="icons"
IS_NEXUS=0

case "$CHANNEL" in
  stable)
    ;;
  beta)
    PRODUCT_NAME="YoRHa Continuum Beta"
    ARTIFACT_PREFIX="yorha-continuum-beta"
    BUNDLE_ID="yorha.continuum.beta"
    ICON_DIR="icons-beta"
    ;;
  dev)
    PRODUCT_NAME="YoRHa Continuum Dev"
    ARTIFACT_PREFIX="yorha-continuum-dev"
    BUNDLE_ID="yorha.continuum.dev"
    ICON_DIR="icons-dev"
    ;;
  nexus)
    PRODUCT_NAME="YoRHa Network"
    ARTIFACT_PREFIX="yorha-network"
    BUNDLE_ID="yorha.network.app"
    ICON_DIR="icons"
    IS_NEXUS=1
    ;;
  *)
    echo "ERROR: Unknown channel '$CHANNEL' (expected stable, beta, dev, or nexus)" >&2
    exit 1
    ;;
esac

FEED_URL="https://launcher-updates.yasupa.de/${CHANNEL}/mac/${APPCAST_NAME}"

# Ensure Sparkle 2 framework & tools are prepared for non-Nexus builds.
SPARKLE_VENDOR="$REPO_ROOT/native/sparkle/vendor"
SPARKLE_SRC="$SPARKLE_VENDOR/Sparkle.framework"
GENERATE_KEYS="$SPARKLE_VENDOR/bin/generate_keys"
GENERATE_APPCAST="$SPARKLE_VENDOR/bin/generate_appcast"

if [ "$IS_NEXUS" -eq 0 ]; then
  if [ ! -d "$SPARKLE_SRC" ] || [ ! -x "$GENERATE_APPCAST" ]; then
    echo "Preparing Sparkle 2 framework and tools..."
    node "$REPO_ROOT/scripts/prepare-sparkle.mjs"
  fi
  if [ ! -d "$SPARKLE_SRC" ]; then
    echo "ERROR: Sparkle.framework not found at $SPARKLE_SRC (run 'npm run prepare:sparkle')" >&2
    exit 1
  fi

  SPARKLE_PUBKEY="${SUPublicEDKey:-}"
  if [ -z "$SPARKLE_PUBKEY" ] && [ -x "$GENERATE_KEYS" ]; then
    SPARKLE_PUBKEY="$("$GENERATE_KEYS" -p 2>/dev/null | tr -d '[:space:]' || true)"
  fi
  if [ -z "$SPARKLE_PUBKEY" ]; then
    echo "ERROR: Sparkle EdDSA public key (SUPublicEDKey) not found." >&2
    echo "Set SUPublicEDKey in the environment or run 'npm run sparkle:keys' once on this Mac." >&2
    exit 1
  fi
fi

echo "Building yorha-continuum for ${RUST_TARGET} (channel=${CHANNEL}, version=${VERSION})..."
APP_RELEASE_CHANNEL="$CHANNEL" \
APP_VERSION="$VERSION" \
YORHA_MANIFESTS_BUILD_TS="$(date +%s)" \
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --target "$RUST_TARGET"

OUT_DIR="$ROOT_DIR/dist/macos/${CHANNEL}/${VERSION}/${ARCH}"
APP_BUNDLE="$OUT_DIR/${PRODUCT_NAME}.app"
rm -rf "$APP_BUNDLE"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Frameworks" "$APP_BUNDLE/Contents/Resources"

BIN_DEST="$APP_BUNDLE/Contents/MacOS/yorha-continuum"
cp "$ROOT_DIR/target/${RUST_TARGET}/release/yorha-continuum" "$BIN_DEST"
chmod +x "$BIN_DEST"
install_name_tool -add_rpath "@executable_path/../Frameworks" "$BIN_DEST" 2>/dev/null || true

ICON_SRC="$REPO_ROOT/build/${ICON_DIR}/mac/icon.icns"
if [ ! -f "$ICON_SRC" ]; then
  echo "ERROR: macOS app icon not found at $ICON_SRC" >&2
  exit 1
fi
cp "$ICON_SRC" "$APP_BUNDLE/Contents/Resources/icon.icns"

if [ "$IS_NEXUS" -eq 1 ]; then
  NEXUS_SRC="$REPO_ROOT/build/nexus-mods"
  if [ ! -f "$NEXUS_SRC/bundled-manifest.json" ]; then
    echo "ERROR: Bundled Nexus mods not found at $NEXUS_SRC (run 'npm run prepare:nexus-mods')" >&2
    exit 1
  fi
  cp -PR "$NEXUS_SRC" "$APP_BUNDLE/Contents/Resources/nexus-mods"
else
  # Preserve framework symlinks strictly (cp -R without -P breaks macOS frameworks).
  ditto "$SPARKLE_SRC" "$APP_BUNDLE/Contents/Frameworks/Sparkle.framework"
fi

if [ "$IS_NEXUS" -eq 1 ]; then
  SPARKLE_PLIST_ENTRIES=""
else
  SPARKLE_PLIST_ENTRIES="  <key>SUFeedURL</key><string>${FEED_URL}</string>
  <key>SUPublicEDKey</key><string>${SPARKLE_PUBKEY}</string>
  <key>SUEnableAutomaticChecks</key><true/>
  <key>SUAllowsAutomaticUpdates</key><false/>
  <key>SUAutomaticallyUpdate</key><false/>"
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
${SPARKLE_PLIST_ENTRIES}
</dict>
</plist>
EOF

# Sign nested Sparkle 2 components inside-out (avoiding deprecated --deep which breaks XPC services).
SIGN_ID="${CODESIGN_IDENTITY:--}"
SIGN_ARGS=(--force --sign "$SIGN_ID")
if [ "$SIGN_ID" != "-" ]; then
  SIGN_ARGS+=(--options runtime --timestamp)
fi

sign_if_exists() {
  local target="$1"
  if [ -e "$target" ]; then
    codesign "${SIGN_ARGS[@]}" "$target"
  fi
}

if [ "$IS_NEXUS" -eq 0 ]; then
  SPARKLE_DST="$APP_BUNDLE/Contents/Frameworks/Sparkle.framework"
  sign_if_exists "$SPARKLE_DST/Versions/B/XPCServices/Installer.xpc"
  sign_if_exists "$SPARKLE_DST/Versions/B/XPCServices/Downloader.xpc"
  sign_if_exists "$SPARKLE_DST/Versions/B/Autoupdate"
  sign_if_exists "$SPARKLE_DST/Versions/B/Updater.app"
  sign_if_exists "$SPARKLE_DST"
fi

codesign "${SIGN_ARGS[@]}" "$APP_BUNDLE"
codesign --verify --deep --strict "$APP_BUNDLE"

DMG_NAME="${ARTIFACT_PREFIX}_macos_${VERSION}_${ARCH}.dmg"
DMG_PATH="$OUT_DIR/${DMG_NAME}"
rm -f "$DMG_PATH"
hdiutil create -volname "${PRODUCT_NAME}" -srcfolder "$APP_BUNDLE" -ov -format UDZO "$DMG_PATH"

if [ "$SIGN_ID" != "-" ]; then
  codesign --force --sign "$SIGN_ID" --timestamp "$DMG_PATH"
fi

# Generate Sparkle 2 appcast from a clean temp dir containing only the DMG,
# then inject CHANGELOG.md release notes and <sparkle:criticalUpdate>.
if [ "$IS_NEXUS" -eq 0 ] && [ -x "$GENERATE_APPCAST" ]; then
  APPCAST_TMP="$(mktemp -d "${TMPDIR:-/tmp}/yorha-sparkle-appcast.XXXXXX")"
  trap 'rm -rf "$APPCAST_TMP"' EXIT

  ln "$DMG_PATH" "$APPCAST_TMP/$DMG_NAME" 2>/dev/null || cp "$DMG_PATH" "$APPCAST_TMP/$DMG_NAME"

  "$GENERATE_APPCAST" \
    --download-url-prefix "https://launcher-updates.yasupa.de/${CHANNEL}/mac/" \
    "$APPCAST_TMP"

  GENERATED_XML="$APPCAST_TMP/appcast.xml"
  if [ ! -f "$GENERATED_XML" ]; then
    echo "ERROR: generate_appcast did not produce appcast.xml" >&2
    exit 1
  fi

  FINAL_APPCAST="$OUT_DIR/${APPCAST_NAME}"
  cp "$GENERATED_XML" "$FINAL_APPCAST"

  if command -v node >/dev/null 2>&1; then
    node --input-type=module -e '
      import fs from "node:fs";
      import { pathToFileURL } from "node:url";
      const [changelogScript, appcastScript, repoRoot, version, appcastPath] = process.argv.slice(1);
      const { getChangelogForVersion } = await import(pathToFileURL(changelogScript).href);
      const { updateAppcastXml } = await import(pathToFileURL(appcastScript).href);
      let changelog = "";
      try {
        const entry = await getChangelogForVersion(repoRoot, version);
        changelog = entry.markdown;
      } catch (err) {
        console.warn(`Warning: ${err.message} (continuing without changelog notes)`);
      }
      const raw = fs.readFileSync(appcastPath, "utf8");
      const updated = updateAppcastXml(raw, version, changelog);
      fs.writeFileSync(appcastPath, updated, "utf8");
    ' \
      "$REPO_ROOT/scripts/changelog.mjs" \
      "$REPO_ROOT/scripts/generate-sparkle-appcast.mjs" \
      "$REPO_ROOT" \
      "$VERSION" \
      "$FINAL_APPCAST"
  fi

  echo "Generated Sparkle appcast: $FINAL_APPCAST"
fi

echo "Done: $DMG_PATH"
