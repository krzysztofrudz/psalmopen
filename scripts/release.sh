#!/usr/bin/env bash
set -euo pipefail
shopt -s nullglob

version=$(jq -er .version package.json)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
grep -Fxq "version = \"$version\"" src-tauri/Cargo.toml
test -s "docs/releases/v$version.md"

stage() {
  local name=$1
  shift
  if [[ $# != 1 || ! -s $1 ]]; then
    echo "Expected one non-empty package for $name" >&2
    exit 1
  fi
  cp "$1" "release/$name"
}

mkdir release
for arch in arm64 x86_64; do
  name="PsalmOpen-macos-$arch.zip"
  stage "$name" packages/*-apple-darwin/"$name"
  unzip -tq "release/$name"
done
stage PsalmOpen-windows-x64-setup.exe packages/psalmopen-x86_64-pc-windows-msvc/*.exe
stage PsalmOpen-linux-amd64.deb packages/psalmopen-x86_64-unknown-linux-gnu/bundle/deb/*.deb
cd release
test "$(dpkg-deb -f PsalmOpen-linux-amd64.deb Architecture)" = amd64
test "$(dpkg-deb -f PsalmOpen-linux-amd64.deb Version)" = "$version"
sha256sum PsalmOpen-* > SHA256SUMS.txt
sha256sum --check SHA256SUMS.txt
