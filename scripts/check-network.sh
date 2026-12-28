#!/bin/sh
# RG-23 : échoue si une bibliothèque réseau connue entre dans les dépendances de l'appli, ou de
# updater.exe, qui ne passe que par WinHTTP (ADR 0013). L'usage direct du réseau de Rust ou de
# Windows est refusé par crates/app/clippy.toml et par des tests.
set -eu

forbidden='reqwest|ureq|hyper|hyper-util|h2|h3|isahc|attohttpc|minreq|surf|curl|curl-sys'
forbidden="$forbidden|tiny_http|smol|async-io|async-std"
forbidden="$forbidden|socket2|mio|tokio|async-net|quinn|tungstenite|websocket"
forbidden="$forbidden|rustls|native-tls|openssl|openssl-sys|schannel"
forbidden="$forbidden|hickory-resolver|trust-dns-resolver|libp2p|ssh2|russh|webbrowser"

# Garde les lignes « nom vX.Y.Z » dont le nom est interdit.
find_forbidden() {
    grep -E "^($forbidden) v" || true
}

# Le filtre lui-même est vérifié : sans cela, une faute de frappe laisserait tout passer.
if [ -z "$(echo 'ureq v3.0.0' | find_forbidden)" ]; then
    echo "Le filtre des bibliothèques réseau ne fonctionne plus." >&2
    exit 1
fi

# Seulement les cibles compilées : « all » ajouterait des bibliothèques réservées au web.
tree=""
for package in ngblays-devtoolbox updater; do
    for target in x86_64-pc-windows-gnu x86_64-unknown-linux-musl; do
        tree="$tree
$(cargo tree --locked --package "$package" --edges normal,build --target "$target" --prefix none)"
    done
done
found=$(echo "$tree" | find_forbidden | sort -u)
if [ -n "$found" ]; then
    echo "Bibliothèque réseau interdite (RG-23) :" >&2
    echo "$found" >&2
    exit 1
fi
