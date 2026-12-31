# Revólver pelo Atlas Cloud

Pedido do dono (30/12/2026): "o modelo da arma use o atlascloud". Está pronto e **não está ligado ao jogo**.

Comece por `fotos/lado-a-lado-estudio.jpg` e `fotos/comparacao-tudo.jpg`: em cada par, à esquerda o revólver feito em código, à direita este.

## O que é do serviço e o que é código

A malha do serviço vem inteira, com o tambor, o cão e o gatilho fundidos à armação.

- **Do serviço:** o corpo (armação, cano, mira, guarda-mato e cabo), reduzido, e a pele: o gasto, a ferrugem e o brilho.
- **De código, com a pele do serviço:** o tambor (só a volta dele), o cão e o gatilho. Têm a forma e o eixo dos do revólver em código.
- **Só de código:** as seis balas, as faces de trás e da frente do tambor, os furos das câmaras e as paredes de dentro da janela.
- **Retoque de cor:** a madeira do cabo do serviço parecia osso sob a lanterna. Pintei-a de castanho, com o claro e escuro dela.

O tambor abre 92 graus para a esquerda, e cada bala aparece e some sozinha. A foto do exame tem quatro balas e duas câmaras vazias.

## Medidas

| | Em código | Serviço |
| --- | --- | --- |
| Triângulos | 1.290 | 1.769 (a malha crua tinha 19.018) |
| Textura | nenhuma, cor nos cantos | 256 x 256, 48 cores |
| `.glb` | `revolver.glb` | `revolver_atlas.glb`, 234 KB |

Os nomes das partes e o ponto da mão são os mesmos. O tamanho difere menos de 4 mm em cada lado, fechado e aberto; um teste cobra isso.

## Como trocar

O jogo desenha a arma pela malha em Rust, não pelo `.glb`. Onde estiver

    malha.revolver(onde, balas, aberto)

escreva

    malha.revolver_atlas(onde, balas, aberto)

Para voltar, desfaça. A tela de exame só sabia usar cor lisa; ensinei-a a vestir esta textura (`rust/src/gfx/turntable.rs`). O resto do jogo não muda.

Para refazer os arquivos: `bevy/modelos/gerador/construir.sh revolver_atlas`.

## Gasto

| Item | US$ |
| --- | --- |
| Uma imagem de conceito, a partir do nosso render do revólver em código | 0,08 |
| Uma malha 3D, a partir desse conceito | 0,22 |
| Repetições | 0,00 |
| **Total** (teto: 0,60) | **0,30** |

São os preços de tabela que conferi antes de pagar; não li o extrato da conta. Os pedidos estão em `pedidos.json`, sem chave e sem endereços.

## O que não ficou provado

- Só vi fotos paradas: não vi a arma em movimento, atirando nem recarregando.
- De longe e no escuro os dois revólveres são quase iguais. A diferença aparece de lado, no armário e no exame.
- Na mão apontada, o brilho da lanterna estoura no punho. Acontece nos dois modelos.
- As fotos do jogo usam um remendo no branch local `foto-arma-atlas`, que não é para juntar. A legenda "Grampeador" no exame vem dele.
- Não medi o custo por quadro dos triângulos a mais.
- Não rodei as partidas simuladas (`--tudo`).
