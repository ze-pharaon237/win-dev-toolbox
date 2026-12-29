#!/bin/sh
# RG-261 : met dans target/trivy/ la version de Trivy livrée avec l'appli. La version et l'empreinte sont
# écrites ici, et ne changent qu'à la main : une version piratée a été publiée en mars 2026.
set -eu

version=0.77.0
# Celle du .zip, relevée sur la page officielle de la version.
digest=a9edb7f1fa8cc1617368dc9012a949448f37e0649f3995028bf15d0915115ceb

folder=target/trivy
archive="$folder/trivy-$version.zip"
url="https://github.com/aquasecurity/trivy/releases/download/v$version/trivy_${version}_windows-64bit.zip"

# Usage : is_expected <fichier> <empreinte>
is_expected() {
    echo "$2  $1" | sha256sum -c -s 2>/dev/null
}

mkdir -p "$folder"
# Un fichier déjà téléchargé est contrôlé de nouveau à chaque fois.
if ! [ -f "$archive" ]; then
    wget -q -O "$archive.part" "$url"
    mv "$archive.part" "$archive"
fi

# Le contrôle lui-même est vérifié : sans cela, une faute de frappe laisserait tout passer.
if is_expected "$archive" "$(echo "$digest" | tr 'a9' '9a')"; then
    echo "Le contrôle de l'empreinte de Trivy ne fonctionne plus (RG-261)." >&2
    exit 1
fi
if ! is_expected "$archive" "$digest"; then
    echo "Le fichier de Trivy $version n'est pas celui attendu (RG-261) : $archive" >&2
    echo "Rien n'est construit avec lui. Supprime-le pour le télécharger de nouveau." >&2
    exit 1
fi

unzip -q -o "$archive" trivy.exe LICENSE -d "$folder"
