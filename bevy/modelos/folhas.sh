#!/bin/sh
# Monta as folhas e o vídeo lado a lado: o corpo de hoje à esquerda, os novos à direita.
# Uso: folhas.sh <pasta com o que `sala-bevy modelos` e `modelos-video` gravaram> <pasta de saída>
set -eu
de="$1"
para="$2"
letra="$(fc-match -f '%{file}' 'DejaVu Sans:bold')"
mkdir -p "$para"
folha() {
    saida="$1"
    shift
    montage -font "$letra" -pointsize 26 -fill white -background '#101214' -geometry 800x600+6+6 "$@" -quality 90 "$para/$saida"
}
for cena in perto media lanterna; do
    folha "daniel-$cena.jpg" -tile 3x1 \
        -label 'atual' "$de/daniel-$cena-atual.png" \
        -label 'novo: Daniel' "$de/daniel-$cena-novo.png" \
        -label 'novo: monstro' "$de/daniel-$cena-novo-monstro.png"
    folha "michel-$cena.jpg" -tile 2x1 \
        -label 'atual' "$de/michel-$cena-atual.png" -label 'novo: Michel' "$de/michel-$cena-novo.png"
done
folha rostos.jpg -tile 2x2 \
    -label 'novo: Daniel' "$de/rosto-daniel-novo.png" -label 'novo: monstro' "$de/rosto-monstro-novo.png" \
    -label 'atual: Michel' "$de/michel-rosto-atual.png" -label 'novo: Michel' "$de/michel-rosto-novo.png"
folha perseguicao.jpg -tile 2x2 \
    -label 'atual: corre' "$de/daniel-corre-atual.png" -label 'novo: corre' "$de/daniel-corre-novo-monstro.png" \
    -label 'atual: agarra' "$de/daniel-agarra-atual.png" -label 'novo: agarra' "$de/daniel-agarra-novo-monstro.png"
folha movimentos.jpg -tile 4x3 $(for m in parado andando correndo; do for k in 0 1 2 3; do echo "-label $m-$k $de/movimento-$m-$k.png"; done; done)
montage -background '#101214' -geometry +0+8 -tile 1x "$para/daniel-perto.jpg" "$para/daniel-media.jpg" "$para/daniel-lanterna.jpg" \
    "$para/michel-perto.jpg" "$para/michel-media.jpg" "$para/michel-lanterna.jpg" -resize 1600x -quality 88 "$para/folha-comparativa.jpg"
if [ -f "$de/novo.mp4" ]; then
    ffmpeg -v error -y -i "$de/atual.mp4" -i "$de/novo.mp4" -i "$de/movimentos.mp4" -filter_complex "
        [0]scale=800:600,drawtext=fontfile=$letra:text='atual':x=16:y=12:fontsize=26:fontcolor=white:box=1:boxcolor=black@0.5[a];
        [1]scale=800:600,drawtext=fontfile=$letra:text='novo':x=16:y=12:fontsize=26:fontcolor=white:box=1:boxcolor=black@0.5[b];
        [a][b]hstack[c];
        [2]scale=800:600,pad=1600:600:400:0:0x101214,drawtext=fontfile=$letra:text='novos, andando e correndo':x=16:y=12:fontsize=22:fontcolor=white[d];
        [c][d]concat=n=2:v=1[v]" -map "[v]" -c:v libx264 -crf 22 -preset slow -pix_fmt yuv420p -movflags +faststart "$para/video-comparativo.mp4"
fi
