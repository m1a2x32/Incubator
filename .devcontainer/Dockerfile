FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends i2c-tools pkg-config gcc \
       gcc-arm-linux-gnueabihf libc6-dev-armhf-cross \
    && if [ "$(dpkg --print-architecture)" != arm64 ]; then \
         apt-get install -y --no-install-recommends \
           gcc-aarch64-linux-gnu libc6-dev-arm64-cross; \
       fi \
    && rm -rf /var/lib/apt/lists/*

USER vscode
RUN rustup component add rustfmt clippy \
    && rustup target add aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf
