#!/usr/bin/env bash
# Build the web bundle and get dist/ ready to upload to Arweave as a folder.
# Works in Git Bash on Windows too. Needs trunk on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

rm -rf dist
trunk build --release --public-url ./

# trunk leaves an empty lock file behind. Zero-byte files can make an upload
# fail and have no business being on the permaweb anyway.
find dist -type f -size 0 -print -delete

echo
echo "dist/ is ready:"
du -ah dist | sort -k2
echo
echo "Upload it as a folder with index.html as the index, for example:"
echo "  npx @ardrive/turbo-sdk upload-folder --folder-path dist --index-file index.html --wallet-file <wallet.json>"
echo "Then point the ArNS name at the manifest id it prints."
