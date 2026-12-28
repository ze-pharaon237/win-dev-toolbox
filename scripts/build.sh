#!/bin/sh
# Produit les deux exe Windows dans dist/ (RG-21). L'installeur et le .zip viennent ensuite : package.sh.
set -eu

target=x86_64-pc-windows-gnu

cargo build --locked --release --target "$target"

# RG-12, RG-23 : seul updater.exe peut utiliser WinHTTP.
sh scripts/check-dlls.sh "target/$target/release/NgBlays-DevToolBox.exe"
sh scripts/check-dlls.sh "target/$target/release/updater.exe" winhttp

# ADR 0018 : sans l'option « clipboard » d'eframe, copier et coller resteraient dans l'appli.
for call in GetClipboardData SetClipboardData; do
    if ! x86_64-w64-mingw32-objdump -p "target/$target/release/NgBlays-DevToolBox.exe" | grep -qw "$call"; then
        echo "L'exe n'utilise pas le presse-papiers de Windows : $call." >&2
        exit 1
    fi
done

mkdir -p dist
for exe in NgBlays-DevToolBox.exe updater.exe; do
    cp "target/$target/release/$exe" "dist/$exe"
done
