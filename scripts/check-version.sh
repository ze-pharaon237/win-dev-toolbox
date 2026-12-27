#!/bin/sh
# ADR 0003 : échoue si la version n'est pas supérieure à celle de la branche de base.
# Usage : check-version.sh <Cargo.toml de la base> <Cargo.toml actuel>
set -eu

# Lit « version » dans la section [workspace.package], au format X.Y.Z seulement.
read_version() {
    version=$(awk '/^\[/ { inside = ($0 == "[workspace.package]") }
        inside && /^version *=/ { split($0, part, "\""); print part[2] }' "$1")
    if ! echo "$version" | grep -qxE '(0|[1-9][0-9]*)(\.(0|[1-9][0-9]*)){2}'; then
        echo "Version absente ou qui n'est pas au format X.Y.Z dans $1 : « $version »" >&2
        exit 1
    fi
    echo "$version"
}

base=$(read_version "$1")
current=$(read_version "$2")

highest=$(printf '%s\n%s\n' "$base" "$current" | sort -t . -k 1,1n -k 2,2n -k 3,3n | tail -n 1)
if [ "$current" = "$base" ] || [ "$highest" != "$current" ]; then
    echo "La version $current doit être supérieure à $base." >&2
    echo "Change-la dans Cargo.toml puis lance « make lock », ou mets le label « sans-release » sur la PR." >&2
    exit 1
fi
echo "Version : $base -> $current"
