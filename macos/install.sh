#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin ]] || exit 1
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
destination="${MILUAN_INSTALL_DIR:-$HOME/Applications}"
app="$destination/奇境手册.app"
if [[ -e "$app" ]]; then
  [[ "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" == "com.mkdef.miluan" ]] || { echo "目标目录已有同名应用。"; exit 1; }
fi
cargo build --release --locked
cargo test --release --locked --quiet
mkdir -p "$destination" work
stage=$(mktemp -d "$PWD/work/bundle.XXXXXXXX")
bundle="$stage/奇境手册.app"
res="$bundle/Contents/Resources"
mkdir -p "$bundle/Contents/MacOS" "$res" "$stage/Miluan.iconset"
cp target/release/miluan "$bundle/Contents/MacOS/"
plutil -lint macos/Info.plist
cp macos/Info.plist "$bundle/Contents/"
version=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml | head -1)
test -n "$version"
plutil -replace CFBundleShortVersionString -string "$version" "$bundle/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$bundle/Contents/Info.plist"
for n in 16 32 128 256 512; do
  sips -z "$n" "$n" data/miluan.png --out "$stage/Miluan.iconset/icon_${n}x${n}.png" >/dev/null
  sips -z "$((2*n))" "$((2*n))" data/miluan.png --out "$stage/Miluan.iconset/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$stage/Miluan.iconset" -o "$res/Miluan.icns"
codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
MILUAN_HOME="$stage/check" "$bundle/Contents/MacOS/miluan" --check-data
if [[ -d "$app" ]]; then mv "$app" "$stage/previous.app"; fi
if ! mv "$bundle" "$app"; then
  if [[ -d "$stage/previous.app" ]]; then mv "$stage/previous.app" "$app"; fi
  exit 1
fi
echo "已安装到 $app"
