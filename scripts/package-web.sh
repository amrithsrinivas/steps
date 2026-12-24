#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

# Keep size optimizations local to the web release.
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
export CARGO_PROFILE_RELEASE_LTO=fat
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
trunk build --release --locked --skip-version-check

mkdir -p dist/web/fonts
cp assets/fonts/*.txt dist/web/fonts/
python3 authoring/notices.py --web

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd dist/web && zip -qr "$tmp/steps-web.zip" . -x '*.DS_Store')
mv "$tmp/steps-web.zip" dist/steps-web.zip
echo "Site in dist/web and archive in dist/steps-web.zip"
