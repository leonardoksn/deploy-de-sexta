# De onde vêm os personagens

O jogo leva dois arquivos: `vilao.glb` e `jogador.glb`, um por papel. Os dois são uma malha de poucos polígonos
presa a um esqueleto com animações, por `gerador/personagem.py`.

## Malhas e texturas

- **Vilão (o corpo suspenso):** Tripo H3.1 pela Atlas Cloud (2026-12-28), a partir de uma imagem de conceito de uma
  criatura original. A primeira imagem foi gerada só de texto (Nano Banana 2, também na Atlas Cloud) e a escolhida é uma
  edição dela no mesmo serviço. Nenhuma foto, nenhuma pessoa real e nenhum personagem de outro jogo. O modelo saiu com
  11.592 triângulos; `gerador/reduzir.py` o leva a 1.700 e textura de 256 px e 48 cores, escurece a pele para a lanterna
  do jogo e reforça a ferrugem (`origem/vilao-tripo.glb`). O original
  está em `artifacts/monstro/modelo/tripo-original.glb`. As quatro argolas dos cabos são feitas aqui, por código. As
  imagens de conceito estão em `artifacts/monstro/conceito/`. Substitui o Plantonista, que está no histórico do git.
- **Jogador:** mesmo serviço, cerca de 1.000 triângulos e textura de 256 px e 48 cores, a partir de imagens de
  referência feitas de fotos do próprio autor do projeto (`origem/jogador-tripo.glb`). **As fotos não estão no
  repositório.**

## Esqueleto e movimentos

- `parado` do vilão: a pose pendurada, feita por código em `gerador/personagem.py`.
- `parado` (do jogador), `andando` e `correndo`: Mixamo (Adobe), `Breathing Idle`, `walking` e `running`; os FBX não são
  redistribuídos. Estão em `origem/vilao-movimentos.glb` e `origem/jogador-movimentos.glb`. O esqueleto e o clip
  `agarrando` do vilão vêm do corpo anterior, montado com o MakeHuman (CC0, tabela abaixo).
- `gerador/personagem.py` ajusta escala (jogador 1,86 m; vilão 2,16 m) e ossos, calcula os pesos, desfaz a pose de A,
  inclina o tronco do vilão e, no jogador, faz os movimentos de agachar e mirar por cinemática inversa.
- Os nós `cabo_ombro_l`, `cabo_ombro_r`, `cabo_costas_l` e `cabo_costas_r` do `vilao.glb` são os pontos de amarração, presos
  às clavículas e a `spine_03`. Os cabos em si são do jogo (`bevy/src/cabos.rs`).
- Os seis agarrões em par saem de `gerador/agarrao.py`, medidos nos dois corpos. **Os do vilão ainda são os do corpo
  anterior**, assim como `andando`, `correndo` e `agarrando`: o corpo suspenso ganha os dele numa próxima fase.

## Como refazer

Pede o Blender 5.3. Sem rede, a partir de `origem/`:

```sh
gerador/construir.sh            # grava vilao.glb e jogador.glb
```

Se o corpo de um dos dois mudou, meça o agarrão de novo (os comandos estão no fim do `construir.sh`). Para um
modelo novo do Tripo: `blender -b --factory-startup -P gerador/reduzir.py -- grande.glb origem/vilao-tripo.glb`,
depois acerte as juntas em `WHO`, no `personagem.py`. Conferir: `-P gerador/renders.py -- pasta [vilao|jogador]`; o vilão com
os cabos: `-P gerador/pendurado.py -- pasta`.

## MakeHuman e outros assets (só o esqueleto do vilão e personagens fora do jogo)

`gerador/montar.py` e `corpo.py` montavam os corpos anteriores; `preparar.sh` baixa o que eles usam.

### Assets

| O quê | De onde | Autor | Licença |
| --- | --- | --- | --- |
| Malha do corpo, formas do rosto e do corpo, esqueleto `game_engine` | dados do [MPFB 2.0.18](https://extensions.blender.org/add-ons/mpfb/) | equipe do MakeHuman | CC0 ([página da licença](https://static.makehumancommunity.org/about/license.html)) |
| Peles `middleage_caucasian_male` e `young_caucasian_male2`; olhos `high-poly` com `brown_eye`; `teeth_base`; `tongue01`; `eyelashes02`; `eyebrow006` e `eyebrow010`; cabelos `short02` e `short04`; sapatos `shoes04` e `shoes05`; roupa `male_casualsuit02` | [`makehuman_system_assets_cc0.zip`](https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip) | equipe do MakeHuman | CC0 |
| Terno `toigo_male_suit_tie_and_jacket` | [`suits01_cc0.zip`](https://files.makehumancommunity.org/asset_packs/suits01/suits01_cc0.zip), [página original](http://www.makehumancommunity.org/node/1265) | MargaretToigo | CC0 |
| Expressões do rosto | [`faceunits01.zip`](https://files.makehumancommunity.org/functional/faceunits01.zip) | Mika Suominen | CC0 |

A licença de cada asset está escrita no `packs/*.json` dentro do próprio pacote, e foi conferida ali. O mesmo pacote de ternos traz peças vizinhas com cabeçalho AGPL (várias `toigo_male_elegant_suit_*`); nenhuma foi usada, e nenhum arquivo dos assets acima menciona AGPL.

Os sha256 dos quatro arquivos baixados estão em `gerador/preparar.sh`, que recusa um arquivo diferente.

O código do MPFB é GPL-3.0-or-later e o Blender é GPL. Servem para montar os arquivos e não vão junto com o jogo.

## Referência de estilo

"Heather Mason", de deankagura
(<https://sketchfab.com/3d-models/heather-mason-db579b4213ad4d05a348462da7937b31>), CC BY 4.0; a personagem é da
Konami. Nenhuma malha ou textura dela está nos modelos; só aparece renderizada em `artifacts/ps2/`.

## Movimentos fora do jogo (Universal Animation Library)

- **Universal Animation Library**, versão Standard (gratuita), de Quaternius.
  <https://quaternius.com/packs/universalanimationlibrary.html>, baixada em 26/12/2026 de
  <https://quaternius.itch.io/universal-animation-library>.
- Licença: **CC0 1.0** (domínio público), <https://creativecommons.org/publicdomain/zero/1.0/>.
- Arquivo: `Universal Animation Library[Standard].zip`, SHA-256
  `cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724`; usado só
  `Unreal-Godot/UAL1_Standard.glb`.
- Clips: `Idle_Loop`, `Walk_Loop`, `Jog_Fwd_Loop`, `Crouch_Idle_Loop`, `Crouch_Fwd_Loop`.
- `gerador/extrair_ual.py` copia os números para `gerador/movimentos_ual.npz`; `gerador/ual.py` passa para o
  esqueleto e ajusta (passada, altura do quadril, abertura dos braços).

## Gestos, mancar e esconderijo (2026-12-26)

Tudo feito aqui, por código no Blender; nenhum material de fora entrou. A malha, o esqueleto e os demais clips são os
de antes.

- `gerador/gestos.py`: `iluminar`, `ler`, `beber`, `mancando_parado`, `mancando`, `mancando_correndo`, `esconder` e `escondido`
  (a respiração).
  Grava as poses em `gerador/movimentos_gestos.npz`, que o `personagem.py` lê.
- `gerador/objetos.py`: o celular e a caneca, presos às mãos (malhas `celular` e `caneca` do `jogador.glb`, e o nó `facho`, de
  onde sai a lanterna).
- `gerador/personagem.py`: o `agachado` (um joelho no chão, topo da cabeça a 75 cm) e o `agachado_andando` (105 cm). A regra
  de visão conta com essa altura (`HEAD_CROUCHED`, em `rust/src/world/villain.rs`).

Ações que levam tempo (2026-12-27), também só por código: `cafe`, `cracha`, `chave`, `barra`, `alavanca`, `fusivel`,
`gaveta`, `pe_de_cabra`, `revistar`, `imprimir` e `extintor`, em `gestos.py`, com o `cracha`, a `chave`, o `fusivel`, o
`pe_de_cabra` e o `extintor` de `objetos.py`. O clip não tem duração própria no jogo: anda com o progresso da ação
(`rust/src/world/acts.rs`). Prévias de frente e de lado: `-P gerador/gestos.py -- pasta [clips]`.

Para refazer o `jogador.glb` (por exemplo, depois de juntar dois ramos que o mudaram), de `bevy/modelos/`:

```sh
blender -b --factory-startup --python-exit-code 1 -P gerador/personagem.py -- jogador
# só se alguma pose de gesto mudou, e depois o comando de cima outra vez:
blender -b --factory-startup --python-exit-code 1 -P gerador/gestos.py -- --dados
```

O `gestos.py` parte do `jogador.glb` que existe: se a pose `agachado` mudou, rode `personagem.py`, `gestos.py --dados` e `personagem.py`,
nessa ordem.
