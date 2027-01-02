#!/bin/sh
# RG-21 : échoue si l'exe demande une DLL qui n'est pas fournie par Windows.
# Usage : check-dlls.sh <exe> [DLL permise en plus]
set -eu

# À compléter seulement avec des DLL présentes sur tout Windows 10 ou 11.
allowed='advapi32|bcrypt|bcryptprimitives|combase|comctl32|comdlg32|credui|crypt32|dwmapi|gdi32|imm32'
allowed="$allowed|kernel32|msvcrt|ntdll|ole32|oleaut32|opengl32|propsys|secur32|shell32|shlwapi"
allowed="$allowed|user32|userenv|uxtheme|winmm|ws2_32|api-ms-win-[a-z0-9-]+"
# RG-23 : la DLL de connexion n'est permise que si elle est demandée, donc pour updater.exe.
allowed="$allowed${2:+|$2}"

dlls=$(x86_64-w64-mingw32-objdump -p "$1" | sed -n 's/.*DLL Name: //p')
if [ -z "$dlls" ]; then
    echo "Aucune DLL lue dans $1 : contrôle impossible." >&2
    exit 1
fi

unknown=$(echo "$dlls" | grep -viE "^($allowed)\.dll$" || true)
if [ -n "$unknown" ]; then
    echo "DLL non fournie par Windows (RG-21) :" >&2
    echo "$unknown" >&2
    exit 1
fi
