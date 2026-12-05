#!/usr/bin/env bash
# Linux reliz fayllari va manba kod arxivi. Bitta buyruq:
#
#   bash scripts/release.sh                  # versiya apps/onec-mod/Cargo.toml dan
#   bash scripts/release.sh 0.2.0            # versiyani aniq berish (Cargo.toml bilan mos bo'lishi shart)
#   bash scripts/release.sh --windows-cli    # + Windows uchun 1C_mod_cli.exe (mingw, cross-compile)
#   bash scripts/release.sh --source-only    # faqat manba kod arxivi
#   bash scripts/release.sh --skip-build     # cargo build'siz, tayyor target/ dan paketlash
#   bash scripts/docker-build.sh             # hammasini Docker konteynerda (Qt va mingw o'rnatmasdan)
#
# Natija releases/<versiya>/ ichida:
#   1C_mod-<v>-linux-x86_64.tar.gz       oyna: 1C_mod, libv8dark.so, qml/, icons/, README, litsenziyalar
#   1C_mod_cli-<v>-linux-x86_64          CLI, bitta fayl, Qt kerak emas (list, run, convert, mcp)
#   1C_mod_cli-<v>-windows-x86_64.exe    CLI Windows uchun (--windows-cli bilan)
#   1C_mod-<v>-source.zip / .tar.gz      shu commit'dagi manba kod (git archive, target/ va .env yo'q)
#   SHA256SUMS                           hamma fayllarning sha256 yig'indisi
#
# Talablar: Rust stable, Qt 6.5+ (qmake6 PATH'da), git, sha256sum; --windows-cli uchun
# x86_64-w64-mingw32-gcc va `rustup target add x86_64-pc-windows-gnu`.
# Muhit: CARGO_TARGET_DIR (default: target), RELEASES_DIR (default: releases/<versiya>).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

skip_build=0
source_only=0
windows_cli=0
version=""
for arg in "$@"; do
    case "$arg" in
        --skip-build) skip_build=1 ;;
        --source-only) source_only=1 ;;
        --windows-cli) windows_cli=1 ;;
        -h | --help) sed -n '2,22p' "$0"; exit 0 ;;
        -*) echo "noma'lum parametr: $arg" >&2; exit 2 ;;
        *) version="${arg#v}" ;;
    esac
done

cargo_version="$(grep -m1 '^version' apps/onec-mod/Cargo.toml | cut -d'"' -f2)"
if [[ -z "$version" ]]; then
    version="$cargo_version"
elif [[ "$version" != "$cargo_version" ]]; then
    echo "versiya $version, lekin apps/onec-mod/Cargo.toml da $cargo_version. Avval Cargo.toml ni yangilang." >&2
    exit 1
fi

target_dir="${CARGO_TARGET_DIR:-target}"
out="${RELEASES_DIR:-releases/$version}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# Manba kod: aynan shu commit (HEAD), ishchi papkadagi saqlanmagan o'zgarishlarsiz.
# Monorepo ichida bo'lsa ham faqat 1C_mod papkasi olinadi (HEAD:<prefix>).
source_archive() {
    local name="1C_mod-$version-source"
    local prefix top
    prefix="$(git rev-parse --show-prefix)"
    top="$(git rev-parse --show-toplevel)"
    if [[ -n "$(git status --porcelain -- .)" ]]; then
        echo "diqqat: commit qilinmagan o'zgarishlar bor, ular manba arxiviga kirmaydi" >&2
    fi
    rm -f "$out/$name.zip" "$out/$name.tar.gz"
    # git archive ildizdan ishlatiladi: ichki papkadan chaqirilsa yo'llarni yana bir bor qisqartiradi
    git -C "$top" archive --format=zip --prefix="$name/" -o "$out/$name.zip" "HEAD:$prefix"
    git -C "$top" archive --format=tar.gz --prefix="$name/" -o "$out/$name.tar.gz" "HEAD:$prefix"
    echo "manba:   $out/$name.zip"
}

linux() {
    if [[ $skip_build -eq 0 ]]; then
        cargo build --release --locked -p onec-mod -p onec-mod-cli -p onec-v8dark
    fi
    local rel="$target_dir/release"
    local name="1C_mod-$version-linux-x86_64"
    local stage="$out/$name"
    rm -rf "$stage" "$out/$name.tar.gz"
    mkdir -p "$stage"
    cp "$rel/onec-mod" "$stage/1C_mod"
    cp "$rel/libv8dark.so" "$stage/"
    cp -r ui/qml ui/icons "$stage/"
    cp README.md README.ru.md LICENSE-MIT LICENSE-APACHE "$stage/"
    chmod +x "$stage/1C_mod"
    tar -C "$out" -czf "$out/$name.tar.gz" "$name"
    rm -rf "$stage"
    echo "linux:   $out/$name.tar.gz"

    local cli="$out/1C_mod_cli-$version-linux-x86_64"
    cp "$rel/onec-mod-cli" "$cli"
    chmod +x "$cli"
    echo "linux:   $cli"
}

windows_cli_build() {
    local triple=x86_64-pc-windows-gnu
    if [[ $skip_build -eq 0 ]]; then
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}" \
            cargo build --release --locked --target "$triple" -p onec-mod-cli
    fi
    local exe="$out/1C_mod_cli-$version-windows-x86_64.exe"
    cp "$target_dir/$triple/release/onec-mod-cli.exe" "$exe"
    echo "windows: $exe"
}

checksums() {
    (
        cd "$out"
        local files=()
        for f in *; do [[ -f "$f" && "$f" != SHA256SUMS ]] && files+=("$f"); done
        rm -f SHA256SUMS
        sha256sum -- "${files[@]}" > SHA256SUMS
    )
    echo "sha256:  $out/SHA256SUMS"
}

source_archive
if [[ $source_only -eq 0 ]]; then
    linux
    if [[ $windows_cli -eq 1 ]]; then windows_cli_build; fi
fi
checksums
