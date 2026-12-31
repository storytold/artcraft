#!/bin/bash
#
# storyteller-docs (Netlify) runs this from the repository root and publishes ./build.
# The committed frontend/api.json is generated from a local docs-cli export, which is not tracked.
# The --check step below validates the committed file and does not need the export.
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

cd "$REPO_ROOT"

python3 script/openapi/generate_public_openapi.py --check

mkdir -p ./build
cp ./frontend/api_docs.html ./build/index.html
cp ./frontend/api.json ./build/api.json
