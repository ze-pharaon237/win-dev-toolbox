#!/bin/sh
# Faux Trivy pour les tests : il rejoue des réponses enregistrées avec le vrai, sans réseau. À côté de
# lui, le dossier « fake/ » dit quoi répondre à chaque étape (db, java-db ou scan) et garde ce qu'il a reçu.
fake="$(dirname "$0")/fake"
# RG-249 : deux faux Trivy en même temps se voient à ce dossier.
if mkdir "$fake/running" 2>/dev/null; then trap 'rmdir "$fake/running"' EXIT; else echo "$*" >>"$fake/overlaps"; fi
echo "$*" >>"$fake/calls"
env >"$fake/env"

step=scan
while [ $# -gt 0 ]; do
    case "$1" in
    --cache-dir) cache=$2 ;;
    --output) output=$2 ;;
    --download-db-only) step=db ;;
    --download-java-db-only) step=java-db ;;
    esac
    file=$1
    shift
done

if [ -f "$fake/$step.err" ]; then cat "$fake/$step.err" >&2; fi
: >"$fake/$step.started"
while [ -e "$fake/$step.wait" ]; do sleep 0.02; done
if [ -f "$fake/$step.exit" ]; then exit "$(cat "$fake/$step.exit")"; fi

if [ "$step" = scan ]; then
    cp "$file" "$fake/scanned"
    cp "$fake/scan.json" "$output"
else
    # Sans « -p », qui essaie aussi de créer les dossiers parents, hors du dossier de l'appli.
    [ -d "$cache/$step" ] || mkdir "$cache/$step"
    echo "nouvelle base" >"$cache/$step/trivy.db"
    cp "$fake/metadata.json" "$cache/$step/metadata.json"
fi
