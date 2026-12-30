#!/bin/sh
# L'exe de l'appli seul, pour un essai. Compilé plus vite que celui d'une version (profil « trial »),
# donc trois fois plus gros et moins optimisé. Le reste de dist/ ne change pas.
set -eu

target=x86_64-pc-windows-gnu

cargo build --locked --profile trial --package ngblays-devtoolbox --target "$target"

mkdir -p dist
cp "target/$target/trial/NgBlays-DevToolBox.exe" dist/
