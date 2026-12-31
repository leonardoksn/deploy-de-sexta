# De onde vêm os personagens

O jogo leva cinco arquivos: `vilao.glb`, `vilao_2.glb`, `jogador.glb`, `glitch.glb` e `daemon_pequeno.glb`. Os dois primeiros são uma malha de poucos polígonos
presa a um esqueleto por `gerador/personagem.py`; o manto e as poses do vilão vêm depois, em `gerador/demonio.py`.

## Malhas e texturas

- **Vilão (o demônio):** Tripo H3.1 pela Atlas Cloud (2026-12-28), a partir de uma imagem de conceito gerada só de texto
  (Nano Banana 2, no mesmo serviço). O dono do projeto mostrou uma ilustração de outra pessoa para dizer o tipo de corpo
  que queria; ela não foi enviada a serviço nenhum nem está no repositório, e a criatura é outra. Nenhuma foto, nenhuma
  pessoa real e nenhum personagem de outro jogo. `gerador/reduzir.py` leva o modelo de 11.824 triângulos a 2.050 e textura
  de 256 px e 48 cores (`origem/demonio-tripo.glb`). O manto (384 triângulos, outra textura de 256 px e 48 cores), as
  tiras da cintura, as garras dos pés e a fenda acesa são feitos por código. O original, os pedidos e as imagens estão em `artifacts/monstro/demonio/`.
- **Jogador:** mesmo serviço, cerca de 1.000 triângulos e textura de 256 px e 48 cores, a partir de imagens de
  referência feitas de fotos do próprio autor do projeto (`origem/jogador-tripo.glb`). **As fotos não estão no
  repositório.**

- **Criatura menor:** mesmo serviço (2026-12-30), a partir de uma imagem gerada só de texto (Nano Banana 2). Nenhuma foto,
  nenhuma pessoa real, nenhum personagem de outro jogo e nenhuma imagem de referência enviada. `gerador/criatura.py` leva o
  modelo de 11.694 triângulos (`origem/criatura-tripo.glb`) a 1.150, repinta em 256 px e 40 cores, e faz por código os
  ossos, as animações e o uniforme (224 triângulos, 128 x 64 px). O pedido e a imagem estão em `artifacts/ato1-corpos/conceito/`.
- **Vilão, segunda forma** (`vilao_2.glb`): malha, textura, manto e chifres escritos em código, em `gerador/corpo_2.py`, com
  o esqueleto da primeira em outras medidas. As proporções e os tons foram medidos num desenho do dono do jogo; nenhum
  pixel dele está no arquivo, e ele não saiu do computador.

- **Revólver do vigilante e pé de cabra:** `revolver.glb` e `pe_de_cabra.glb`, só código
  (`gerador/revolver.py`, `gerador/pe_de_cabra.py` e o que têm em comum, `gerador/pecas.py`), sem textura nem origem de
  fora. Cada script grava também `rust/src/world/<nome>_malha.rs`, que é o que o jogo desenha.
- **Criaturas digitais** (no jogo, `glitch.glb` e `daemon_pequeno.glb`; os outros são protótipos): `glitch.glb`, `processo.glb`, `janelas.glb`, `daemon.glb` e
  `daemon_pequeno.glb`. Malha,
  textura, ossos e animações são só código: `gerador/digital.py` é o que elas têm em comum, e cada uma tem o seu arquivo.
  Seguem uma imagem do dono do projeto, que não está no repositório e não foi enviada a serviço nenhum; nenhum pedaço dela
  está nas texturas. O material `tela` é a tela acesa e `tela_apagada`, o vidro atrás dela. O olho dos dois `daemon` é de
  `gerador/olho.py`; o pequeno tem ainda a pele `borda`, fora da névoa, e uma luz, `clarao`. `gerador/estudio.py` as fotografa.

## Esqueleto e movimentos

- Vilão: o esqueleto humano mais doze ossos do manto, que só mudam de lugar, e vinte do casulo em que ele se fecha na
  troca de forma; fora dela, o casulo é pequeno demais para se ver. O feitio dele é calculado por
  `gerador/casulo.py` sobre os dois corpos encolhidos e guardado em `gerador/casulo.npy`. `parado`, `andando` e `correndo` são os do
  Mixamo com os braços abertos; todas as outras (o aviso, o golpe, a queda, o rastejar...) são poses chave escritas em
  `gerador/demonio.py`, sem captura de movimento. A lista e os tempos estão em `artifacts/monstro/animacoes/relato.md`.
  A segunda forma tem as da primeira e mais cinco, os gestos do mercado: `artifacts/forma2/nota.md`.
- `parado` (do jogador), `andando` e `correndo`: Mixamo (Adobe), `Breathing Idle`, `walking` e `running`; os FBX não são
  redistribuídos. Estão em `origem/vilao-movimentos.glb` e `origem/jogador-movimentos.glb`. Os do vilão
  passaram por um corpo montado com o MakeHuman (CC0, tabela abaixo).
- `gerador/personagem.py` ajusta escala (1,86 m) e ossos, calcula os pesos, desfaz a pose de A e faz os movimentos de agachar e mirar por cinemática inversa.
- Os seis agarrões em par saem de `gerador/agarrao.py`, medidos no jogador e num **corpo antigo** do vilão
  (`origem/vilao-tripo.glb`). O demônio não tem a metade dele.

## Como refazer

Pede o Blender 5.3. Sem rede, a partir de `origem/`:

```sh
gerador/construir.sh            # grava todos os do jogo; com nomes, só esses (ex.: glitch processo janelas daemon)
```

Para um modelo novo do vilão: `blender -b --factory-startup -P gerador/reduzir.py -- grande.glb origem/demonio-tripo.glb`,
depois acerte as juntas em `WHO['demonio']`, no `personagem.py`. Conferir: `-P gerador/quieto.py -- pasta [clip[:quadro]] [altura]`.
Não rode `personagem.py -- vilao` nem o `agarrao.py`: são do corpo anterior, e o primeiro grava por cima do `vilao.glb`.

## MakeHuman e outros assets (personagens fora do jogo)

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

## Revólver pelo serviço de modelos (2026-12-30)

`revolver_atlas.glb`, a outra versão do `revolver.glb`, ainda sem uso no jogo.

- Conceito: Nano Banana 2, pela Atlas Cloud, a partir de um render nosso do `revolver.glb` e de texto. Nenhuma imagem de terceiros.
- Malha: Tripo H3.1, pela Atlas Cloud, a partir desse conceito. A malha crua é `origem/revolver-tripo.glb`.
- `gerador/revolver_atlas.py`: reduz o corpo, põe o tambor, as balas, o cão e o gatilho feitos por código e grava o `.glb`, a malha em Rust
  e a textura. Nota, pedidos e fotos em `artifacts/arma-atlas/`.
