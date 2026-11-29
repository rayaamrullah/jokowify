#!/usr/bin/env bash
# Build the web bundle and zip it for Arweave / ar.io upload.
set -euo pipefail
cd "$(dirname "$0")/.."

trunk build --release --public-url ./

rm -f jokowify-web.zip
python3 - <<'PY'
import shutil
shutil.make_archive("jokowify-web", "zip", ".", "dist")
print("wrote jokowify-web.zip")
PY

echo
echo "Upload the dist/ folder (or the zip) as a folder manifest."
echo "Everything uses relative paths, so any gateway can serve it."
echo "ar.io: point an ArNS name at the manifest id when the upload finishes."
