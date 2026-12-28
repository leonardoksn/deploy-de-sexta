#!/bin/sh
# Compila o jogo para Windows a partir do Linux.
# Pede o alvo x86_64-pc-windows-gnu do rustup, o mingw-w64 e a raylib 6.2 para mingw (veja o README).
set -eu
cd "$(dirname "$0")"
. ./env.sh
mingw="${MINGW:-$HOME/.local/mingw/usr}"
export RAYLIB_LINK="${RAYLIB_LINK_WINDOWS:-$HOME/.local/raylib/link-windows}"
PATH="$mingw/bin:$PATH"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$mingw/bin/x86_64-w64-mingw32-gcc-win32"
cargo build --release --locked --target x86_64-pc-windows-gnu
# Com correções de endereço de 32 bits, o Windows estraga o programa ao abrir (veja o build.rs).
headers="$("$mingw/bin/x86_64-w64-mingw32-objdump" -p target/x86_64-pc-windows-gnu/release/deploy-de-sexta.exe)"
if printf '%s\n' "$headers" | grep HIGHLOW > /dev/null; then
	echo "o .exe tem correções de endereço de 32 bits e fecharia ao abrir"
	exit 1
fi
mkdir -p build
cp target/x86_64-pc-windows-gnu/release/deploy-de-sexta.exe build/
ls -l build/deploy-de-sexta.exe
