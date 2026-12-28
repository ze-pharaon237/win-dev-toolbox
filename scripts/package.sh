#!/bin/sh
# F-15, RG-48 : fabrique l'installeur et le .zip à partir des exe de dist/ (ADR 0012).
set -eu

folder=ngblays-dev-toolbox
version=$(sh scripts/read-version.sh Cargo.toml)
name="NgBlays-DevToolBox-$version"

# Dossier à part : dist/ peut contenir les réglages et les journaux d'un essai.
work=target/package
rm -rf "$work"
mkdir -p "$work/$folder"
cp dist/NgBlays-DevToolBox.exe dist/updater.exe "$work/$folder/"
cp LICENSE "$work/$folder/LICENSE.txt"

# Les versions précédentes ne doivent pas être confondues avec celle-ci.
rm -f dist/NgBlays-DevToolBox-*-setup.exe dist/NgBlays-DevToolBox-*.zip

# -WX : un avertissement est une erreur, par exemple un texte absent dans une langue (RG-60).
makensis -V2 -WX -INPUTCHARSET UTF8 \
    "-DVERSION=$version" "-DSOURCE=$PWD/$work/$folder" "-DOUTPUT=$PWD/dist/$name-setup.exe" \
    installer/installer.nsi

(cd "$work" && zip -q -r -X "$name.zip" "$folder")
mv "$work/$name.zip" dist/
