#!/bin/sh
# Monta os personagens em .. (bevy/modelos) com o Blender, sem abrir janela. Uso: ./construir.sh [daniel monstro michel]
# Precisa do que preparar.sh baixa para MODELOS_CACHE (o padrão é ~/.cache/deploy-de-sexta-modelos).
set -eu
# SAIDA=<pasta> grava em outro lugar; RASCUNHO=4 pinta com um quarto do tamanho.
cd "$(dirname "$0")"
export MODELOS_CACHE="${MODELOS_CACHE:-$HOME/.cache/deploy-de-sexta-modelos}"
export BLENDER_USER_RESOURCES="$MODELOS_CACHE/blender"
[ $# -gt 0 ] || set -- daniel monstro michel
pids=
for who in "$@"; do
	blender -b --python-exit-code 1 --python montar.py -- "$who" "${SAIDA:-$PWD/..}" > "$MODELOS_CACHE/$who.log" 2>&1 &
	pids="$pids $!"
done
failed=0
for pid in $pids; do wait "$pid" || failed=1; done
for who in "$@"; do grep -vE '^\[|^$|Blender|OBJ import|WARNING' "$MODELOS_CACHE/$who.log" | tail -25; done
exit $failed
