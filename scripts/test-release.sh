#!/usr/bin/env bash
# scripts/release.sh testlari, Qt va cargo'siz (soxta binarlar bilan). Ishga tushirish:
#   bash scripts/test-release.sh
set -euo pipefail

SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fails=0

check() { # check <tavsif> <buyruq...>
    local what="$1"; shift
    if "$@" >/dev/null 2>&1; then echo "ok   $what"; else echo "FAIL $what"; fails=$((fails + 1)); fi
}

# Loyihaning kichik nusxasi: $1 = git ildizi, $2 = loyiha papkasi (monorepo holati uchun ichkarida)
make_repo() {
    local repo="$1" proj="$2"
    mkdir -p "$proj/apps/onec-mod" "$proj/ui" "$proj/scripts"
    cp "$SRC/scripts/release.sh" "$proj/scripts/"
    cp "$SRC/apps/onec-mod/Cargo.toml" "$proj/apps/onec-mod/"
    cp -r "$SRC/ui/qml" "$SRC/ui/icons" "$proj/ui/"
    cp "$SRC"/README.md "$SRC"/README.ru.md "$SRC"/LICENSE-MIT "$SRC"/LICENSE-APACHE "$proj/"
    printf '/target\n/releases\n.env\n' > "$proj/.gitignore"
    git -C "$repo" init -q
    git -C "$repo" -c user.email=t@t -c user.name=t add -A
    git -C "$repo" -c user.email=t@t -c user.name=t commit -qm init
    # commit'dan keyin: arxivga tushmasligi kerak bo'lganlar
    mkdir -p "$proj/target/release"
    mkdir -p "$proj/target/x86_64-pc-windows-gnu/release"
    echo gui > "$proj/target/release/onec-mod"
    echo cli > "$proj/target/release/onec-mod-cli"
    echo so > "$proj/target/release/libv8dark.so"
    echo exe > "$proj/target/x86_64-pc-windows-gnu/release/onec-mod-cli.exe"
    echo "SECRET=1" > "$proj/.env"
    echo "draft" > "$proj/uncommitted.txt"
}

version="$(grep -m1 '^version' "$SRC/apps/onec-mod/Cargo.toml" | cut -d'"' -f2)"

for layout in standalone monorepo; do
    if [[ $layout == standalone ]]; then repo="$tmp/a"; proj="$repo"; else repo="$tmp/b"; proj="$repo/projects/1C_mod"; fi
    make_repo "$repo" "$proj"
    out="$(bash "$proj/scripts/release.sh" --skip-build --windows-cli 2>&1)" || { echo "$out"; echo "FAIL [$layout] release.sh"; fails=$((fails + 1)); continue; }
    d="$proj/releases/$version"
    lin="1C_mod-$version-linux-x86_64"
    srcn="1C_mod-$version-source"

    check "[$layout] linux tar.gz bor" test -f "$d/$lin.tar.gz"
    check "[$layout] tar ichida 1C_mod (oyna)" bash -c "tar -tzf '$d/$lin.tar.gz' | grep -qx '$lin/1C_mod'"
    check "[$layout] tar ichida 1C_mod bajariladigan" bash -c "tar -tvzf '$d/$lin.tar.gz' | grep ' $lin/1C_mod\$' | grep -q '^-rwx'"
    check "[$layout] 1C_mod_cli linux bor va bajariladigan" test -x "$d/1C_mod_cli-$version-linux-x86_64"
    check "[$layout] 1C_mod_cli linux = onec-mod-cli" grep -qx cli "$d/1C_mod_cli-$version-linux-x86_64"
    check "[$layout] 1C_mod_cli windows .exe bor" grep -qx exe "$d/1C_mod_cli-$version-windows-x86_64.exe"
    check "[$layout] tar ichida libv8dark.so" bash -c "tar -tzf '$d/$lin.tar.gz' | grep -qx '$lin/libv8dark.so'"
    check "[$layout] tar ichida qml/Main.qml" bash -c "tar -tzf '$d/$lin.tar.gz' | grep -qx '$lin/qml/Main.qml'"
    check "[$layout] tar ichida icons/" bash -c "tar -tzf '$d/$lin.tar.gz' | grep -q '^$lin/icons/.*\.svg$'"
    check "[$layout] source zip bor" test -f "$d/$srcn.zip"
    check "[$layout] source tar.gz bor" test -f "$d/$srcn.tar.gz"
    check "[$layout] zip ildizida Cargo.toml" bash -c "unzip -Z1 '$d/$srcn.zip' | grep -qx '$srcn/apps/onec-mod/Cargo.toml'"
    check "[$layout] zip'da scripts/release.sh" bash -c "unzip -Z1 '$d/$srcn.zip' | grep -qx '$srcn/scripts/release.sh'"
    check "[$layout] zip'da target/ yo'q" bash -c "! unzip -Z1 '$d/$srcn.zip' | grep -q '/target/'"
    check "[$layout] zip'da .env yo'q" bash -c "! unzip -Z1 '$d/$srcn.zip' | grep -q '\.env$'"
    check "[$layout] zip'da commit qilinmagan fayl yo'q" bash -c "! unzip -Z1 '$d/$srcn.zip' | grep -q uncommitted"
    check "[$layout] zip'da projects/ prefiksi yo'q" bash -c "! unzip -Z1 '$d/$srcn.zip' | grep -q '/projects/'"
    check "[$layout] staging papka tozalangan" test ! -d "$d/$lin"
    check "[$layout] SHA256SUMS to'g'ri" bash -c "cd '$d' && sha256sum -c SHA256SUMS"
    check "[$layout] SHA256SUMS da 5 ta fayl" bash -c "[ \$(wc -l < '$d/SHA256SUMS') -eq 5 ]"
    check "[$layout] commit qilinmagan o'zgarish haqida ogohlantirish" grep -q "commit qilinmagan" <<<"$out"
done

proj="$tmp/a"
check "versiya Cargo.toml dan farq qilsa xato" bash -c "! bash '$proj/scripts/release.sh' --skip-build 99.0.0"
check "v prefiksli to'g'ri versiya qabul qilinadi" bash "$proj/scripts/release.sh" --skip-build "v$version"
check "--windows-cli'siz .exe yo'q" bash -c "rm -rf '$proj/releases' && bash '$proj/scripts/release.sh' --skip-build && ! ls '$proj/releases/$version' | grep -q exe"
rm -rf "$proj/releases"
bash "$proj/scripts/release.sh" --source-only >/dev/null 2>&1 || true
check "--source-only linux paket qilmaydi" bash -c "! ls '$proj/releases/$version' | grep -q linux"
check "--source-only manba zip qiladi" test -f "$proj/releases/$version/1C_mod-$version-source.zip"
rm -rf "$tmp/out"
RELEASES_DIR="$tmp/out" bash "$proj/scripts/release.sh" --skip-build >/dev/null 2>&1 || true
check "RELEASES_DIR boshqa papkaga yozadi" test -f "$tmp/out/1C_mod-$version-linux-x86_64.tar.gz"
check "noma'lum parametr xato beradi" bash -c "! bash '$proj/scripts/release.sh' --bogus"

if [[ $fails -gt 0 ]]; then echo "$fails ta test o'tmadi"; exit 1; fi
echo "hammasi o'tdi"
