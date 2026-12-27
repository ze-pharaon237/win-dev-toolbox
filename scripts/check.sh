#!/bin/sh
# Contrôles de « make check » (RG-22). S'arrête au premier échec.
set -eu

echo "== Formatage"
cargo fmt --all --check

# Deux passages : le code propre à Windows n'est pas vu depuis Linux.
echo "== Lint"
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings

echo "== Tests"
cargo test --locked --workspace

echo "== Dépendances"
sh scripts/check-network.sh

echo "OK"
