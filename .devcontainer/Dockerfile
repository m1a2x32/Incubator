FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends i2c-tools pkg-config \
    && rm -rf /var/lib/apt/lists/*

USER vscode
RUN rustup component add rustfmt clippy
