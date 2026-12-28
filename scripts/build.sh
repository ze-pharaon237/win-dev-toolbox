#!/bin/sh
# Produit les deux exe Windows dans dist/ (RG-21). L'installeur et le .zip viennent ensuite : package.sh.
set -eu

target=x86_64-pc-windows-gnu

cargo build --locked --release --target "$target"

# RG-12, RG-23 : seul updater.exe peut utiliser WinHTTP.
sh scripts/check-dlls.sh "target/$target/release/NgBlays-DevToolBox.exe"
sh scripts/check-dlls.sh "target/$target/release/updater.exe" winhttp

mkdir -p dist
for exe in NgBlays-DevToolBox.exe updater.exe; do
    cp "target/$target/release/$exe" "dist/$exe"
done
