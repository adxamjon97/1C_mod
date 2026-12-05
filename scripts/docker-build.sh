#!/usr/bin/env bash
# Docker konteynerda reliz yig'ish (hostda Rust, Qt va mingw kerak emas, faqat Docker):
#
#   bash scripts/docker-build.sh            # versiya Cargo.toml dan
#   bash scripts/docker-build.sh 0.2.0      # aniq versiya
#
# Natija releases/<versiya>/: 1C_mod linux tar.gz, 1C_mod_cli linux va windows .exe, manba zip, SHA256SUMS.
# Cargo keshi Docker volume'larda saqlanadi, ikkinchi yig'ish tezroq.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE="${IMAGE:-1c-mod-build:latest}"

docker build -t "$IMAGE" "$ROOT/docker"

# Monorepo ichida bo'lsa git ildizini ulaymiz (manba arxivi uchun .git kerak).
top="$(git -C "$ROOT" rev-parse --show-toplevel)"
prefix="$(git -C "$ROOT" rev-parse --show-prefix)"

# root sifatida ishlaydi (cargo kesh volume'i uchun), oxirida fayllar egasini hostdagi
# foydalanuvchiga qaytaradi.
docker run --rm \
    -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" \
    -e CARGO_TARGET_DIR="/src/${prefix}target/docker" \
    -v "$top:/src" \
    -v 1c-mod-cargo-registry:/opt/cargo/registry \
    -v 1c-mod-cargo-git:/opt/cargo/git \
    -w "/src/${prefix%/}" \
    --entrypoint bash \
    "$IMAGE" -c '
        bash scripts/release.sh --windows-cli "$@"; status=$?
        chown -R "$HOST_UID:$HOST_GID" releases target/docker 2>/dev/null || true
        exit $status' release "$@"
