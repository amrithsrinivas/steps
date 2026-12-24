#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release -p steps
bundle=dist/steps.app/Contents
mkdir -p "$bundle/MacOS" "$bundle/Resources/examples" "$bundle/Resources/fonts"
cp packaging/Info.plist "$bundle"
cp docs/third-party.txt "$bundle/Resources"

# Build the Dock and Finder icon from the same artwork as the toolbar.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
icons="$work/steps.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
    sips -Z "$size" assets/brand/motor.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    sips -Z "$((size * 2))" assets/brand/motor.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$work/steps.icns"
icon_name=$(plutil -extract CFBundleIconFile raw "$bundle/Info.plist")
rm -f "$bundle/Resources/steps.icns" "$bundle/Resources/StepsMotor.icns"
cp "$work/steps.icns" "$bundle/Resources/$icon_name"
cp assets/fonts/*.txt "$bundle/Resources/fonts/"
cp examples/*.steps "$bundle/Resources/examples"
cp target/release/steps "$bundle/MacOS/steps.new"
mv "$bundle/MacOS/steps.new" "$bundle/MacOS/steps"
codesign --force --sign - dist/steps.app
codesign --verify --deep --strict dist/steps.app
# Notify Launch Services after replacing resources inside an existing bundle.
touch dist/steps.app
echo "Built $PWD/dist/steps.app"
