#!/bin/sh
# Contrôle ce que « make build » vient de produire dans dist/ (RG-21, RG-25, RG-46, RG-48).
set -eu

fail() {
    echo "$1" >&2
    exit 1
}

folder=ngblays-dev-toolbox
setup=$(ls dist/NgBlays-DevToolBox-*-setup.exe)
zip=$(ls dist/NgBlays-DevToolBox-*.zip)

sh scripts/check-dlls.sh "$setup"

# RG-46 : le manifeste dit à Windows de ne pas demander de droits administrateur.
# « strings » d'abord : le grep d'Alpine ne lit pas les fichiers binaires.
x86_64-w64-mingw32-strings "$setup" | grep -q 'requestedExecutionLevel level="asInvoker"' ||
    fail "L'installeur demande des droits administrateur (RG-46)."

# RG-48, RG-261 : le .zip contient les deux exe, Trivy et les deux licences, rien d'autre.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unzip -q "$zip" -d "$work"
found=$(cd "$work" && find . -type f | sort)
expected=$(printf '%s\n' "./$folder/LICENSE.txt" \
    "./$folder/LICENSE-trivy.txt" "./$folder/NgBlays-DevToolBox.exe" \
    "./$folder/trivy.exe" "./$folder/updater.exe" | sort)
[ "$found" = "$expected" ] || fail "Contenu inattendu dans le .zip (RG-48) : $found"
for exe in NgBlays-DevToolBox.exe updater.exe; do
    cmp "$work/$folder/$exe" "dist/$exe"
done
cmp "$work/$folder/trivy.exe" target/trivy/trivy.exe

# RG-261 : l'installeur aussi contient Trivy. Compressé, il dépasse 20 Mo à lui seul.
[ "$(wc -c <"$setup")" -gt 20000000 ] || fail "Trivy n'est pas dans l'installeur (RG-261)."

# RG-25 : les fichiers produits appartiennent à mon compte, pas à root.
[ -z "$(find . -path ./.git -prune -o -user 0 -print | head -n 1)" ] ||
    fail "Des fichiers du projet appartiennent à root (RG-25)."

ls -l dist/NgBlays-DevToolBox.exe dist/updater.exe "$setup" "$zip"
