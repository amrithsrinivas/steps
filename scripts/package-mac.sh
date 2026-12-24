#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release -p steps
bundle=dist/steps.app/Contents
mkdir -p "$bundle/MacOS" "$bundle/Resources/examples" "$bundle/Resources/fonts"
cp packaging/Info.plist "$bundle"
cp packaging/steps.icns docs/third-party.txt "$bundle/Resources"
cp assets/fonts/*.txt "$bundle/Resources/fonts/"
cp examples/*.steps "$bundle/Resources/examples"
cp target/release/steps "$bundle/MacOS/steps.new"
mv "$bundle/MacOS/steps.new" "$bundle/MacOS/steps"
codesign --force --sign - dist/steps.app
codesign --verify --deep --strict dist/steps.app
echo "Built $PWD/dist/steps.app"
