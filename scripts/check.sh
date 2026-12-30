#!/bin/sh
# Contrôles de « make check » (RG-22). S'arrête au premier échec.
# Avec « ci » : sans les tests d'interface et de confidentialité (ADR 0001).
set -eu

echo "== Formatage"
cargo fmt --all --check

# Deux passages : le code propre à Windows n'est pas vu depuis Linux.
echo "== Lint"
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings

echo "== Tests"
if [ "${1:-}" = ci ]; then
    cargo test --locked --workspace -- --skip app::app_test:: --skip app::app_updates_test:: \
        --skip tools::jwt::jwt_test:: --skip tools::ansible_vault::ansible_vault_test:: \
        --skip tools::trivy::trivy_test:: --skip tools::notepad::notepad_test::
else
    cargo test --locked --workspace
    echo "== Confidentialité"
    sh scripts/check-privacy.sh
fi

echo "== Dépendances"
sh scripts/check-network.sh

echo "OK"
