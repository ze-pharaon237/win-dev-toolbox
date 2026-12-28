#!/bin/sh
# ADR 0003 : échoue si la version n'est pas supérieure à celle de la branche de base.
# Usage : check-version.sh <Cargo.toml de la base> <Cargo.toml actuel>
set -eu

base=$(sh scripts/read-version.sh "$1")
current=$(sh scripts/read-version.sh "$2")

highest=$(printf '%s\n%s\n' "$base" "$current" | sort -t . -k 1,1n -k 2,2n -k 3,3n | tail -n 1)
if [ "$current" = "$base" ] || [ "$highest" != "$current" ]; then
    echo "La version $current doit être supérieure à $base." >&2
    echo "Change-la dans Cargo.toml puis lance « make lock », ou mets le label « sans-release » sur la PR." >&2
    exit 1
fi
echo "Version : $base -> $current"
