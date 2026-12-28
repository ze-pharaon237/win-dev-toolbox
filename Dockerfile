# RG-24 : images figées par leur empreinte.

# Image de l'installeur et du .zip : NSIS n'existe pas pour Alpine (ADR 0012).
FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS packaging
RUN apt-get update \
 && apt-get install --yes --no-install-recommends nsis=3.11-1 zip \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /app

# Image de développement : Rust, et MinGW pour produire l'exe Windows.
FROM rust:1.100.1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS dev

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
