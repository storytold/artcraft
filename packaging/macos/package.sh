#!/usr/bin/env bash
# Build, sign and (optionally) notarize the macOS release artifact for ArtCraft Native:
#
#   $DIST/artcraft-native-<version>-macos-<arch>.dmg    ArtCraft.app on a drag-to-Applications DMG
#
# Usage: packaging/macos/package.sh [--arch aarch64|x86_64|universal] [--skip-build | --build-only]
#
# Options:
#   --arch         Target architecture(s): host arch by default (aarch64 on arm64, else x86_64),
#                  or universal
#   --skip-build   Package binary already present in $CARGO_TARGET_DIR/<target>/release
#   --build-only   Compile targets and exit before signing/packaging
#
# Signing (env):
#   MACOS_SIGN_IDENTITY   codesign identity (name or SHA-1). Default "-" = ad-hoc signing.
#   MACOS_KEYCHAIN        keychain holding MACOS_SIGN_IDENTITY (optional)
# Notarization (env; requires a real identity plus all three):
#   APPLE_ID, APPLE_PASSWORD, APPLE_TEAM_ID
set -euo pipefail
# shellcheck source=../env.sh
. "$(dirname "${BASH_SOURCE[0]}")/../env.sh"
HERE="$ROOT/packaging/macos"
# shellcheck source=dmg.sh
. "$HERE/dmg.sh"

case "$(uname -m)" in
  arm64) ARCH=aarch64 ;;
  *) ARCH=x86_64 ;;
esac
SKIP_BUILD=0
BUILD_ONLY=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch)
      if [[ $# -lt 2 ]]; then echo "missing value for --arch" >&2; exit 2; fi
      ARCH="$2"; shift 2 ;;
    --skip-build) SKIP_BUILD=1; shift ;;
    --build-only) BUILD_ONLY=1; shift ;;
    -h | --help) sed -n '2,18p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
case "$ARCH" in
  universal) TARGETS=(aarch64-apple-darwin x86_64-apple-darwin) ;;
  aarch64) TARGETS=(aarch64-apple-darwin) ;;
  x86_64) TARGETS=(x86_64-apple-darwin) ;;
  *) echo "unknown --arch $ARCH" >&2; exit 2 ;;
esac
if [[ "$SKIP_BUILD" = 1 ]] && [[ "$BUILD_ONLY" = 1 ]]; then
  echo "--skip-build and --build-only can't be used together" >&2
  exit 2
fi

# Validate version and build SHA before Info.plist sed substitution and XML generation.
for value in "$VERSION" "${ARTCRAFT_NATIVE_BUILD_SHA:-unknown}"; do
  case "$value" in
    *[!0-9A-Za-z._+-]*)
      echo "error: version and build SHA may contain only letters, digits, '.', '_', '+' and '-': $value" >&2
      exit 2
      ;;
  esac
done
SHORT_VERSION="${VERSION%%[-+]*}"
case "$VERSION" in
  [0-9]*) ;;
  *) echo "error: version must start with a digit: $VERSION" >&2; exit 2 ;;
esac
if [[ -z "$SHORT_VERSION" ]]; then
  echo "error: empty short version derived from $VERSION" >&2
  exit 2
fi

# Keep in sync with LSMinimumSystemVersion in Info.plist.in.
export MACOSX_DEPLOYMENT_TARGET=11.0
IDENTITY="${MACOS_SIGN_IDENTITY:--}"
mkdir -p "$CARGO_TARGET_DIR"
WORK="$(mktemp -d "$CARGO_TARGET_DIR/macos-package-$ARCH.XXXXXX")"
# Set KEEP_WORK=1 to preserve the assembled app directory for debugging on exit.
trap 'if [[ "${KEEP_WORK:-0}" = 1 ]]; then echo "keeping work dir: $WORK" >&2; else rm -rf "$WORK"; fi' EXIT
APP="$WORK/ArtCraft.app"
# Use the artcraft-native slug deliberately while the Tauri app (artcraft) and native app coexist.
DMG="$DIST/artcraft-native-$VERSION-macos-$ARCH.dmg"

NOTARIZE=0
SIGNING=adhoc
if [[ "$IDENTITY" = "-" ]]; then
  warn "macOS: ad-hoc signing (no MACOS_SIGN_IDENTITY); artifacts are not notarized"
elif [[ -n "${APPLE_ID:-}" ]] && [[ -n "${APPLE_PASSWORD:-}" ]] && [[ -n "${APPLE_TEAM_ID:-}" ]]; then
  NOTARIZE=1
  SIGNING=notarized
else
  SIGNING=signed
  warn "macOS: APPLE_ID / APPLE_PASSWORD / APPLE_TEAM_ID incomplete; signed but not notarized"
fi

echo "==> ArtCraft Native $VERSION for macOS ($ARCH), identity: $IDENTITY, notarize: $NOTARIZE"

# ---- build -------------------------------------------------------------------------------------
if [[ "$SKIP_BUILD" = 0 ]]; then
  args=()
  for t in "${TARGETS[@]}"; do args+=(--target "$t"); done
  (cd "$ROOT" && cargo build --release --locked -p artcraft_native --bin artcraft-native "${args[@]}")
fi

if [[ "$BUILD_ONLY" = 1 ]]; then
  echo "==> built; signing and packaging come next"
  exit 0
fi

mkdir -p "$WORK/bin"
inputs=()
for t in "${TARGETS[@]}"; do
  bin="$CARGO_TARGET_DIR/$t/release/artcraft-native"
  if [[ ! -f "$bin" ]]; then
    echo "error: missing built binary $bin" >&2
    exit 1
  fi
  inputs+=("$bin")
done
if [[ "${#inputs[@]}" -eq 1 ]]; then
  cp "${inputs[0]}" "$WORK/bin/artcraft-native"
else
  lipo -create -output "$WORK/bin/artcraft-native" "${inputs[@]}"
fi
lipo -info "$WORK/bin/artcraft-native"
assert_macho_archs "$WORK/bin/artcraft-native" "$ARCH"

# ---- signing helpers ---------------------------------------------------------------------------
sign() {
  local ts=(--timestamp)
  [[ "$IDENTITY" = "-" ]] && ts=(--timestamp=none)
  local kc=()
  [[ -n "${MACOS_KEYCHAIN:-}" ]] && kc=(--keychain "$MACOS_KEYCHAIN")
  codesign --force --sign "$IDENTITY" ${kc[@]+"${kc[@]}"} "${ts[@]}" "$@"
}

notarize() {
  local file="$1" out id status
  echo "==> notarizing $(basename "$file") (this can take a few minutes)"
  out="$(xcrun notarytool submit "$file" --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" \
    --team-id "$APPLE_TEAM_ID" --wait --timeout 1h --output-format json)" || true
  echo "$out"
  id="$(printf '%s' "$out" | plutil -extract id raw -o - - 2>/dev/null || true)"
  status="$(printf '%s' "$out" | plutil -extract status raw -o - - 2>/dev/null || true)"
  if [[ "$status" != "Accepted" ]]; then
    if [[ -n "$id" ]]; then
      xcrun notarytool log "$id" --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID" || true
    fi
    echo "error: notarization of $(basename "$file") failed (status: ${status:-unknown})" >&2
    exit 1
  fi
}

# ---- ArtCraft.app ------------------------------------------------------------------------------
echo "==> assembling $APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/Licenses"
cp "$WORK/bin/artcraft-native" "$APP/Contents/MacOS/ArtCraft"
ICON_SRC="$ROOT/crates/desktop/artcraft/icons/icon.icns"
if [[ ! -f "$ICON_SRC" ]]; then
  echo "error: missing app icon $ICON_SRC" >&2
  exit 1
fi
cp "$ICON_SRC" "$APP/Contents/Resources/ArtCraft.icns"
copy_docs "$APP/Contents/Resources/Licenses"

sed -e "s/@APP_ID@/$APP_ID/g" -e "s/@VERSION@/$VERSION/g" -e "s/@SHORT_VERSION@/$SHORT_VERSION/g" \
  -e "s/@BUILD_SHA@/${ARTCRAFT_NATIVE_BUILD_SHA:-unknown}/g" -e "s/@MIN_MACOS@/$MACOSX_DEPLOYMENT_TARGET/g" \
  "$HERE/Info.plist.in" >"$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
printf 'APPL????' >"$APP/Contents/PkgInfo"

# Sign inside-out: nested executable first, then the bundle itself.
sign --options runtime --entitlements "$HERE/entitlements.plist" "$APP/Contents/MacOS/ArtCraft"
sign --options runtime --entitlements "$HERE/entitlements.plist" "$APP"
codesign --verify --strict --deep --verbose=2 "$APP"

if [[ "$NOTARIZE" = 1 ]]; then
  ditto -c -k --keepParent "$APP" "$WORK/ArtCraft-notarize.zip"
  notarize "$WORK/ArtCraft-notarize.zip"
  retry xcrun stapler staple "$APP"
  retry xcrun stapler validate "$APP"
  spctl --assess --type execute -vvv "$APP"
fi

# ---- DMG ---------------------------------------------------------------------------------------
echo "==> building $DMG"
STAGE="$WORK/dmg"
mkdir -p "$STAGE"
ditto "$APP" "$STAGE/ArtCraft.app"
ln -s /Applications "$STAGE/Applications"
if [[ -f "$HERE/dmg/background.tiff" ]] && [[ -f "$HERE/dmg/dmg-layout.DS_Store" ]]; then
  mkdir -p "$STAGE/.background"
  cp "$HERE/dmg/background.tiff" "$STAGE/.background/background.tiff"
  cp "$HERE/dmg/dmg-layout.DS_Store" "$STAGE/.DS_Store"
fi
rm -f "$DMG"
retry hdiutil create -volname "ArtCraft" -srcfolder "$STAGE" -fs HFS+ -format UDZO -imagekey zlib-level=9 -ov "$DMG"
sign "$DMG"
codesign --verify --strict --verbose=2 "$DMG"
if [[ "$NOTARIZE" = 1 ]]; then
  notarize "$DMG"
  retry xcrun stapler staple "$DMG"
  retry xcrun stapler validate "$DMG"
  spctl --assess --type open --context context:primary-signature -vvv "$DMG"
fi

verify_dmg_app "$DMG" "$NOTARIZE" "$ARCH"

if [[ -n "${GITHUB_OUTPUT:-}" ]]; then echo "signing=$SIGNING" >>"$GITHUB_OUTPUT"; fi
echo "==> done (signing: $SIGNING)"
ls -lh "$DMG"
