#!/bin/sh
# Remonta os corpos do jogo em .. (bevy/modelos) a partir de ../origem, com o Blender e sem janela. As criaturas
# digitais são só código. `criatura`, o pano antigo, saiu do jogo: só se grava pedindo pelo nome.
# Uso: ./construir.sh [vilao|jogador|criatura|glitch|processo|janelas|daemon|daemon_pequeno|revolver|revolver_atlas|pe_de_cabra...]. Não precisa do preparar.sh nem da rede.
set -eu
cd "$(dirname "$0")"
[ $# -gt 0 ] || set -- vilao jogador glitch processo janelas daemon daemon_pequeno revolver revolver_atlas pe_de_cabra
for who in "$@"; do
	case $who in
	vilao)
		blender -b --factory-startup --python-exit-code 1 -P personagem.py -- demonio
		blender -b --factory-startup --python-exit-code 1 -P demonio.py -- 2
		blender -b --factory-startup --python-exit-code 1 -P demonio.py -- 1
		;;
	criatura | glitch | processo | janelas | daemon | daemon_pequeno | revolver | revolver_atlas | pe_de_cabra) blender -b --factory-startup --python-exit-code 1 -P "$who.py" ;;
	*) blender -b --factory-startup --python-exit-code 1 -P personagem.py -- "$who" ;;
	esac
done
