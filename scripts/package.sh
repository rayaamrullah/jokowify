#!/usr/bin/env bash
# Build the web bundle into release/, ready to upload to Arweave as a folder.
# Works in Git Bash on Windows too. Needs trunk (and wasm-opt) on PATH.
#
# Upload release/, not dist/. trunk owns dist/: a `trunk serve` or an
# interrupted build leaves it half written (a .stage folder, no index.html),
# and Arweave keeps whatever you upload forever.
set -euo pipefail
cd "$(dirname "$0")/.."

rm -rf dist release
trunk build --release --public-url ./

mkdir release
# Copy only real, non-empty files; skip trunk's dotfiles (.stage, .trunk-lock).
(cd dist && find . -type f -size +0 ! -path './.*' -print0) |
  while IFS= read -r -d '' f; do
    mkdir -p "release/$(dirname "$f")"
    cp "dist/$f" "release/$f"
  done

fail() { echo "error: $*" >&2; exit 1; }
[ -f release/index.html ] || fail "release/index.html is missing"
ls release/*_bg.wasm >/dev/null 2>&1 || fail "no .wasm in release/"
ls release/jokowify-*.js >/dev/null 2>&1 || fail "no app .js in release/"
[ -f release/worker.js ] || fail "release/worker.js is missing"
if find release -name '.*' | grep -q .; then fail "hidden files in release/"; fi
# Every file index.html points at must be there.
for ref in $(grep -oE '(href|src)="\./[^"]+"' release/index.html | sed -E 's/.*"\.\/([^"]+)"/\1/'); do
  [ -f "release/$ref" ] || fail "index.html references $ref but it is not in release/"
done

echo
echo "release/ is ready:"
(cd release && find . -type f -printf '%10s  %P\n' | sort -k2)
echo
echo "Upload the release folder with index.html as the index, for example:"
echo "  console.ar.io/deploy  (drag the release folder in)"
echo "  npx @ardrive/turbo-sdk upload-folder --folder-path release --index-file index.html --wallet-file <wallet.json>"
echo "Then point the ArNS name at the manifest id it prints."
