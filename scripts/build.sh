#!/bin/sh
# Produit l'exe Windows dans dist/ (RG-21).
set -eu

target=x86_64-pc-windows-gnu
exe=NgBlays-DevToolBox.exe

cargo build --locked --release --target "$target"
sh scripts/check-dlls.sh "target/$target/release/$exe"

mkdir -p dist
cp "target/$target/release/$exe" "dist/$exe"
ls -l "dist/$exe"

# RG-25 : les fichiers produits appartiennent à mon compte, pas à root.
if [ -n "$(find . -path ./.git -prune -o -user 0 -print | head -n 1)" ]; then
    echo "Des fichiers du projet appartiennent à root (RG-25)." >&2
    exit 1
fi
