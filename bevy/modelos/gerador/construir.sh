#!/bin/sh
# Remonta os quatro corpos do jogo em .. (bevy/modelos) a partir de ../origem, com o Blender e sem janela.
# Uso: ./construir.sh [vilao|jogador|criatura...]. Não precisa do preparar.sh nem da rede.
set -eu
cd "$(dirname "$0")"
[ $# -gt 0 ] || set -- vilao jogador criatura
for who in "$@"; do
	case $who in
	vilao)
		blender -b --factory-startup --python-exit-code 1 -P personagem.py -- demonio
		blender -b --factory-startup --python-exit-code 1 -P demonio.py -- 2
		blender -b --factory-startup --python-exit-code 1 -P demonio.py -- 1
		;;
	criatura) blender -b --factory-startup --python-exit-code 1 -P criatura.py ;;
	*) blender -b --factory-startup --python-exit-code 1 -P personagem.py -- "$who" ;;
	esac
done
