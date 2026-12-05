# Konteynerda reliz yig'ish: Linux (oyna + CLI) va Windows CLI (mingw).
# Ishlatish: bash scripts/docker-build.sh   (natija releases/<versiya>/ da)
# Windows oynasi (1C_mod.exe + Qt DLL) konteynerda yig'ilmaydi: MSVC Qt faqat Windows'da,
# u GitHub Actions windows runner'ida yoki `pwsh scripts/release.ps1` bilan yig'iladi.
FROM ubuntu:22.04

ARG QT_VERSION=6.8.3
ARG RUST_TOOLCHAIN=stable
ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl git pkg-config python3-pip \
        libgl1-mesa-dev libxkbcommon-dev libfontconfig1-dev libfreetype6-dev libegl1-mesa-dev \
        gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 \
    && rm -rf /var/lib/apt/lists/*

RUN pip3 install --no-cache-dir aqtinstall \
    && aqt install-qt linux desktop "$QT_VERSION" linux_gcc_64 --outputdir /opt/qt \
    && rm -rf /root/.cache
ENV PATH="/opt/qt/${QT_VERSION}/gcc_64/bin:${PATH}" \
    QMAKE="/opt/qt/${QT_VERSION}/gcc_64/bin/qmake6" \
    LD_LIBRARY_PATH="/opt/qt/${QT_VERSION}/gcc_64/lib"

ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH="/opt/cargo/bin:${PATH}"
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain "$RUST_TOOLCHAIN" \
    && rustup target add x86_64-pc-windows-gnu \
    && chmod -R a+w /opt/cargo /opt/rustup
ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc

WORKDIR /src
# Manba papka /src ga ulanadi; git "dubious ownership" xatosiz ishlashi uchun:
RUN git config --system --add safe.directory '*'
ENTRYPOINT ["bash", "scripts/release.sh", "--windows-cli"]
