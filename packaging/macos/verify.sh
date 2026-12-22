#!/usr/bin/env bash
# Verify the packaged macOS DMG for ArtCraft Native without rebuilding or modifying it.
#
# Usage: packaging/macos/verify.sh [--arch aarch64|x86_64|universal]
#
# Options:
#   --arch   Target architecture(s): host arch by default (aarch64 on arm64, else x86_64),
#            or universal
#
# Checks:
#   - $DIST/artcraft-native-$VERSION-macos-$ARCH.dmg exists and its signature verifies
#   - Mounted and ditto-copied ArtCraft.app pass `codesign --verify --strict --deep`
#   - Every Mach-O inside ArtCraft.app has the exact expected `lipo -archs` set
#   - When Developer ID + notarization secrets are configured, `stapler validate` and
#     `spctl --assess` are also required on both the DMG and ArtCraft.app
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
while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch)
      if [[ $# -lt 2 ]]; then echo "missing value for --arch" >&2; exit 2; fi
      ARCH="$2"; shift 2 ;;
    -h | --help) sed -n '2,15p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
case "$ARCH" in
  universal | aarch64 | x86_64) ;;
  *) echo "unknown --arch $ARCH" >&2; exit 2 ;;
esac

DMG="$DIST/artcraft-native-$VERSION-macos-$ARCH.dmg"
if [[ ! -f "$DMG" ]]; then
  echo "error: missing $DMG" >&2
  exit 1
fi

IDENTITY="${MACOS_SIGN_IDENTITY:--}"
STRICT=0
if [[ "$IDENTITY" != "-" ]] && [[ -n "${APPLE_ID:-}" ]] && [[ -n "${APPLE_PASSWORD:-}" ]] && [[ -n "${APPLE_TEAM_ID:-}" ]]; then
  STRICT=1
fi

echo "==> verifying $(basename "$DMG") ($ARCH, strict=$STRICT)"
codesign --verify --strict --verbose=2 "$DMG"
if [[ "$STRICT" = 1 ]]; then
  retry xcrun stapler validate "$DMG"
  retry spctl --assess --type open --context context:primary-signature -vv "$DMG"
fi

verify_dmg_app "$DMG" "$STRICT" "$ARCH"

if [[ "$STRICT" = 1 ]]; then
  result="signed (Developer ID, hardened runtime), notarized and stapled; Mach-O archs verified ($ARCH)"
else
  result="DMG and ArtCraft.app signatures and Mach-O archs ($ARCH) verified; Developer ID and notarization not required (no signing secrets)"
fi
echo "==> verified: $result"
if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
  echo "- macOS \`$(basename "$DMG")\`: $result" >>"$GITHUB_STEP_SUMMARY"
fi
