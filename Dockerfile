# Image de développement : Rust, et MinGW pour produire l'exe Windows.
# RG-24 : version figée par son empreinte.
FROM rust:1.100.1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32

RUN apk add --no-cache mingw-w64-gcc \
 && rustup component add rustfmt clippy \
 && rustup target add x86_64-pc-windows-gnu

# F-17 : observe les fichiers et le réseau pendant les tests de confidentialité (ADR 0011).
RUN apk add --no-cache strace

# Le cache de cargo reste dans target/, seul le dossier du projet est monté (RG-25).
ENV HOME=/tmp \
    CARGO_HOME=/app/target/cargo-home \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc

WORKDIR /app
