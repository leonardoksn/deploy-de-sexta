# Um jogo só, no Bevy

O programa em raylib saiu. As regras, o andar, as falas, o som e as telas continuam em `rust/src`, agora só como a biblioteca que `bevy/nucleo` compila. Para quem joga o Bevy nada mudou: 29 fotos saem idênticas, byte a byte, antes e depois. O levantamento, feito antes de apagar, está em [`levantamento.md`](levantamento.md); não houve surpresa.

## O que saiu

- **O programa:** janela, entrada, desenho e shaders da raylib e do OpenGL (`main`, `oldlibc`, `game/window`, `gfx/{renderer,rl,shaders}`, `high/{render,shaders,gl,tool}` e os `mod.rs` só dele).
- **Compilação e pacotes:** `rust/{Cargo.toml,Cargo.lock,build.rs,build_windows.sh,env.sh,package.sh,test.sh,LEIA-ME.txt,rust-toolchain.toml,.gitignore}`.
- **Testes de janela em Python:** `test_package.sh`, `test_screen.py`, `test_window.py`, `test_look.py`. Só conferiam a janela e o pacote da raylib.
- **Sobras nos módulos que ficaram:** `show_loading`, `on_window`, `paint_sheet`, `lay_phone_screen`, `of_light`, `Mat4`, e os `allow(dead_code)` que existiam porque o programa antigo não usava tudo.

Com o programa some também o conserto do PR #3 (ASLR no `.exe` da raylib, em `rust/build.rs` e `rust/build_windows.sh`). O executável do Bevy não passa por aqueles arquivos.

## O que ficou

- Todas as regras, sem mudança. Nenhum plugin decide regra.
- A planta do andar visto de cima, que era `deploy-de-sexta plan`, agora é `deploy-de-sexta-bevy planta [arquivo]`. É a única função acrescentada.
- `CREDITS.md` e `.gitignore` não precisaram mudar: não citavam a raylib, e os caminhos deles continuam valendo. Em `release.yml` só mudou um comentário: os dois pacotes já eram do Bevy.

## Testes

| | Antes | Depois |
| --- | --- | --- |
| `rust/`, com a raylib | 577 (33 lentos) | — |
| `bevy/nucleo` | 587 (34 lentos) | **589** (34 lentos) |
| `bevy/src` | 74 (2 lentos) | **74** (2 lentos) |

`./test.sh --tudo` passou inteiro: 663 testes, com as partidas dos robôs, e o clippy. Comparando nome a nome, nada sumiu do núcleo, e dos 577 de `rust/` só três não estão nele:

| Teste | Por quê |
| --- | --- |
| `window_shift_and_ctrl_count_on_both_sides` | `bevy/src/entrada.rs` já tem o mesmo, com as teclas do Bevy |
| `window_r_throws_a_click_fires_and_q_slams` | idem |
| `a_video_card_is_told_from_the_processor_by_its_name` | testava a leitura do nome da placa no OpenGL, que saiu |

Os dois que só rodavam em `rust/` e valem para o Bevy passaram ao núcleo: o dos nomes próprios nos arquivos e o do mouse nos menus.

## Fotos

No modo `fotos` comum, o mesmo binário já dá arquivos diferentes a cada vez, porque animação e câmera seguem o relógio de verdade. Para comparar arquivos, os dois lados foram compilados com o mesmo remendo temporário, [`relogio-fixo.patch`](relogio-fixo.patch), que dá a cada foto o mesmo relógio e a mesma contagem de quadros. **Ele não está nos commits do jogo.** Com ele, duas rodadas do "antes" são iguais, e o "depois" é igual ao "antes" em 29 de 29 ([`fotos.txt`](fotos.txt), feito por `compara.py`). As cenas: título, pausa, opções, celular, planta, papéis, painéis, mochila, baú, vilão, confronto, incêndio, captura e vitória.

![Algumas das cenas comparadas](fotos.jpg)

## O que o jogador perde

Quem joga a versão publicada, nada. Quem ainda usasse o programa em raylib perde:

- **rodar sem placa de vídeo**: o Bevy pede Vulkan;
- as opções e a partida salva em `deploy-de-sexta-rust/`, que o Bevy nunca leu. Os arquivos continuam no disco.

## Estrutura e comandos

```
rust/          src/ (regras, andar, falas, som, telas), docs/, sounds/ — sem Cargo.toml
bevy/          o jogo
bevy/nucleo/   compila rust/src por #[path], sem cópia
```

**Nenhum arquivo foi movido**, então não há commit de `git mv`: mover mudaria centenas de caminhos sem ganho e daria conflito nos outros worktrees. A junção com `leonardoksn/desempenho` (`0d49a79`), simulada com `git merge-tree`, sai sem conflito.

```sh
cd bevy
cargo run --release     # joga
./test.sh               # testes rápidos e clippy
./test.sh --tudo        # também as partidas simuladas
```

## Conferido e não conferido

- `cargo check --release --target x86_64-pc-windows-gnu` passa. O `.exe` não foi gerado nem aberto.
- A janela de verdade não foi aberta nesta tarefa, só o modo sem janela e os testes.
- De `terceira-pessoa` copiei só `bevy/target/release` e o alvo do Windows. O disco tinha 49 GB livres e é ext4, sem cópia por referência; `debug` (10 GB) e `rust/target` não eram precisos.
