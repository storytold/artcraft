# shellcheck shell=bash
# Shared helpers for packaging/macos/package.sh and packaging/macos/verify.sh
# after packaging/env.sh has been sourced.

# Retry a command up to five times, 15s apart, for transient hdiutil / notarization failures.
retry() {
  local attempt
  for attempt in 1 2 3 4 5; do
    "$@" && return 0
    [ "$attempt" = 5 ] || { echo "retrying ($attempt/5): $*" >&2; sleep 15; }
  done
  return 1
}

# Assert that a Mach-O binary contains the exact architecture set for $2 (universal|aarch64|x86_64).
assert_macho_archs() {
  local bin="$1" arch="$2" want_archs have_archs
  case "$arch" in
    universal) want_archs="arm64 x86_64" ;;
    aarch64) want_archs="arm64" ;;
    x86_64) want_archs="x86_64" ;;
    *)
      echo "error: unsupported macOS arch for lipo check: $arch" >&2
      return 1
      ;;
  esac
  have_archs="$(lipo -archs "$bin" | tr ' ' '\n' | awk 'NF' | sort | paste -sd ' ' -)"
  if [ "$have_archs" != "$want_archs" ]; then
    echo "error: $(basename "$bin") architectures mismatch (want: '$want_archs', got: '$have_archs')" >&2
    return 1
  fi
  if [ "$arch" != "universal" ]; then
    case "$(lipo -info "$bin")" in
      "Non-fat file:"*) ;;
      *) echo "error: $(basename "$bin") is not a thin Mach-O" >&2; return 1 ;;
    esac
  fi
}

# Verify every Mach-O executable/library inside an .app bundle matches $2.
assert_app_macho_archs() {
  local app="$1" arch="$2" file found=0
  while IFS= read -r -d '' file; do
    case "$(file -b "$file")" in
      *Mach-O*)
        assert_macho_archs "$file" "$arch"
        found=1
        ;;
    esac
  done < <(find "$app" -type f -print0)
  if [ "$found" != 1 ]; then
    echo "error: no Mach-O binaries found inside $app" >&2
    return 1
  fi
}

# Verify the mounted ArtCraft.app inside $1 and a ditto-copied ArtCraft.app.
# Integrity and exact Mach-O architectures are always required; stapling and Gatekeeper
# assessment are checked strictly when $2 = 1.
verify_dmg_app() (
  set -euo pipefail
  image="$1"
  strict="${2:-0}"
  arch="${3:-}"
  check_work="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/artcraft-dmg-check.XXXXXX")"
  mounted=0
  # Invoked by the EXIT trap, including failures under errexit.
  # shellcheck disable=SC2317,SC2329
  cleanup_dmg_check() {
    local check_exit=$?
    trap - EXIT
    if [ "$mounted" = 1 ]; then
      if ! retry hdiutil detach "$check_work/mounted"; then
        echo "error: could not detach $check_work/mounted; leaving directory intact" >&2
        exit 1
      fi
    fi
    rm -rf "$check_work"
    exit "$check_exit"
  }
  trap cleanup_dmg_check EXIT

  mkdir -p "$check_work/mounted" "$check_work/copied"
  retry hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$check_work/mounted" "$image"
  mounted=1

  check_app() {
    local app="$1"
    if [ -L "$app" ] || [ ! -d "$app" ]; then
      echo "error: missing ArtCraft.app directory: $app" >&2
      return 1
    fi
    if [ -n "$arch" ]; then
      assert_app_macho_archs "$app" "$arch"
    fi
    codesign --verify --strict --deep --verbose=2 "$app"
    if [ "$strict" = 1 ]; then
      retry xcrun stapler validate "$app"
      retry spctl --assess --type execute -vvv "$app"
    fi
  }

  check_app "$check_work/mounted/ArtCraft.app"
  ditto "$check_work/mounted/ArtCraft.app" "$check_work/copied/ArtCraft.app"
  check_app "$check_work/copied/ArtCraft.app"
)
