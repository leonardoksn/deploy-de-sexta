#!/bin/sh
# Roda os testes rápidos (regras, telas e Bevy) e o clippy; com --tudo, também os lentos (partidas simuladas).
# Sai com 0 se tudo passar. Aceita os argumentos de `cargo test`.
set -eu
cd "$(dirname "$0")"
if [ "${1:-}" = "--tudo" ]; then
    shift
    # O `--` separa os argumentos do cargo dos argumentos dos testes e só pode aparecer uma vez.
    case " $* " in
        *" -- "*) set -- "$@" --include-ignored ;;
        *) set -- "$@" -- --include-ignored ;;
    esac
fi
cargo test -q --release --workspace --locked "$@"
cargo clippy -q --release --workspace --all-targets --locked -- -D warnings
