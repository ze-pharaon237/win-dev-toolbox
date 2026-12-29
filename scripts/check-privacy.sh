#!/bin/sh
# RG-12, RG-13 : pendant un parcours complet, aucune connexion Internet et aucune écriture hors du
# dossier de l'appli (ADR 0011). « strace » note chaque appel au système.
set -eu

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
folder="$work/app"
mkdir "$folder"

# « -y » écrit le chemin de chaque dossier déjà ouvert : unlinkat(3</dossier>, "fichier", 0).
observe() {
    strace -f -y -qq -e trace=%file,socket -o "$work/trace" "$@"
}

# Affiche les appels interdits. Tout ce qui n'est pas une lecture connue compte comme une écriture.
find_violations() {
    awk -v folder="$folder" '
        BEGIN {
            split("access faccessat faccessat2 stat lstat newfstatat statx statfs readlink readlinkat execve getcwd chdir", names, " ")
            for (i in names) reads[names[i]] = 1
        }
        {
            call = $0
            sub(/^[0-9]+ +/, "", call)
            # Les autres lignes sont des signaux, ou la fin d un appel déjà lu.
            if (call !~ /^[a-z0-9_]+\(/) next
            name = call
            sub(/\(.*/, "", name)
            if (name == "socket") {
                if (call ~ /AF_INET/) print "réseau : " call
                next
            }
            if (name in reads) next
            if (name ~ /^open/ && call !~ /O_WRONLY|O_RDWR|O_CREAT|O_TRUNC|O_APPEND/) next
            # Les chemins sont entre guillemets. Un renommage en a deux.
            count = split(call, part, "\"")
            bad = count < 2
            for (i = 2; i <= count; i += 2) {
                path = part[i]
                # Un chemin relatif à un dossier ouvert est complété. Sans dossier connu, il est refusé.
                if (path !~ /^\// && match(part[i - 1], /<\/[^<>]*>, $/))
                    path = substr(part[i - 1], RSTART + 1, RLENGTH - 4) "/" path
                inside = index(path "/", folder "/") == 1 && path !~ /\/\.\.(\/|$)/
                if (!inside && path != "/dev/null") bad = 1
            }
            if (bad) print "écriture : " call
        }
    ' "$work/trace"
}

# Le contrôle lui-même est vérifié : sans cela, une faute de frappe laisserait tout passer.
expect_violation() {
    kind=$1
    shift
    observe "$@" >/dev/null 2>&1 || true
    if ! find_violations | grep -q "^$kind : "; then
        echo "Le contrôle de confidentialité ne repère plus : $kind." >&2
        exit 1
    fi
}
expect_violation "réseau" wget -q -T 1 -O /dev/null http://127.0.0.1:9/
expect_violation "écriture" touch "$work/elsewhere"
expect_violation "écriture" mv "$work/elsewhere" "$folder/moved"
rm -f "$folder/moved"

# Les chemins relatifs à un dossier ouvert : dehors, inconnu ou remontant, ils doivent être repérés.
expect_relative() {
    expected=$1
    echo "1 $2" >"$work/trace"
    if [ "$(find_violations | wc -l)" -ne "$expected" ]; then
        echo "Le contrôle de confidentialité lit mal : $2" >&2
        exit 1
    fi
}
expect_relative 1 "unlinkat(3<$work>, \"file\", 0) = 0"
expect_relative 1 "unlinkat(3, \"file\", 0) = 0"
expect_relative 1 "unlinkat(3<$folder>, \"../file\", 0) = 0"
expect_relative 1 "renameat(3<$folder>, \"file\", 4<$work>, \"file\") = 0"
expect_relative 0 "unlinkat(3<$folder/scan>, \"file\", 0) = 0"

tests=$(cargo test --locked --package ngblays-devtoolbox --no-run 2>&1 |
    sed -n 's/^ *Executable .*(\(.*\))$/\1/p')
JOURNEY_FOLDER="$folder" observe "$tests" --ignored --exact \
    app::journey_test::the_full_journey_keeps_the_text_private >"$work/output" 2>&1 || {
    cat "$work/output" >&2
    exit 1
}
# Sans ces deux preuves, le parcours n'a pas eu lieu ou n'a pas été observé.
grep -q "1 passed" "$work/output"
grep -q "\"$folder/settings.toml\"" "$work/trace"

found=$(find_violations)
if [ -n "$found" ]; then
    echo "L'appli sort de son dossier ou utilise le réseau (RG-12, RG-13) :" >&2
    echo "$found" >&2
    exit 1
fi
echo "Aucune connexion, aucune écriture hors du dossier."
