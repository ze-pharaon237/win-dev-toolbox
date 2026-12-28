#!/bin/sh
# ADR 0003 : affiche la version de [workspace.package], au format X.Y.Z seulement.
# Usage : read-version.sh <Cargo.toml>
set -eu

version=$(awk '/^\[/ { inside = ($0 == "[workspace.package]") }
    inside && /^version *=/ { split($0, part, "\""); print part[2] }' "$1")
if ! echo "$version" | grep -qxE '(0|[1-9][0-9]*)(\.(0|[1-9][0-9]*)){2}'; then
    echo "Version absente ou qui n'est pas au format X.Y.Z dans $1 : « $version »" >&2
    exit 1
fi
echo "$version"
