#!/bin/sh
# Produit l'exe Windows dans dist/ (RG-21). L'installeur et le .zip viennent ensuite : package.sh.
set -eu

target=x86_64-pc-windows-gnu
exe=NgBlays-DevToolBox.exe

cargo build --locked --release --target "$target"
sh scripts/check-dlls.sh "target/$target/release/$exe"

mkdir -p dist
cp "target/$target/release/$exe" "dist/$exe"
