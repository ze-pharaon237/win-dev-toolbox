#!/bin/sh
# F-15, RG-48 : fabrique l'installeur et le .zip à partir de l'exe de dist/ (ADR 0012).
set -eu

exe=NgBlays-DevToolBox.exe
folder=ngblays-dev-toolbox
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\([0-9.]*\)"/\1/p' Cargo.toml)
if [ -z "$version" ]; then
    echo "Version illisible dans Cargo.toml." >&2
    exit 1
fi
name="NgBlays-DevToolBox-$version"

# Dossier à part : dist/ peut contenir les réglages et les journaux d'un essai.
work=target/package
rm -rf "$work"
mkdir -p "$work/$folder"
cp "dist/$exe" "$work/$folder/$exe"
cp LICENSE "$work/$folder/LICENSE.txt"

# Les versions précédentes ne doivent pas être confondues avec celle-ci.
rm -f dist/NgBlays-DevToolBox-*-setup.exe dist/NgBlays-DevToolBox-*.zip

# -WX : un avertissement est une erreur, par exemple un texte absent dans une langue (RG-60).
makensis -V2 -WX -INPUTCHARSET UTF8 \
    "-DVERSION=$version" "-DSOURCE=$PWD/$work/$folder" "-DOUTPUT=$PWD/dist/$name-setup.exe" \
    installer/installer.nsi

(cd "$work" && zip -q -r -X "$name.zip" "$folder")
mv "$work/$name.zip" dist/
