# Levantamento: o que há só na raylib

Base: `39fa12e`. Escrito antes de apagar qualquer arquivo. **Conclusão: sem surpresa.** Nada que o jogador do jogo publicado usa se perde, e nenhum teste some sem substituto ou motivo.

## 1. O que existe só na raylib

| O quê | No Bevy | Quem usa |
| --- | --- | --- |
| Gráficos Leve, Alto (baixa, média, alta), automático que baixa sozinho | as mesmas opções e a mesma regra (`Settings::look`, `lighten`); quem desenha é o Bevy | jogador |
| Desenho próprio do Alto (`high/render`, `shaders`, `gl`) e do Leve (`gfx/renderer`, `shaders`) | tem o dele | só a raylib |
| Rodar sem placa de vídeo (OpenGL 3.3 por software) | **não tem**: pede Vulkan | ninguém no jogo publicado: `release.yml` só gera o Bevy |
| Telas (título, opções, pausa, captura, fim, celular, planta, papéis, painéis, mochila, baú, exame) | as mesmas; menus em `nucleo/src/gfx/screens.rs` | jogador |
| Teclas e mouse | todas, mais `G` para mirar e as da câmera | jogador |
| Tela cheia ou janela, em qualquer proporção | igual (`Frame`) | jogador |
| `settings.cfg` e `save.cfg` | mesmo formato, em `deploy-de-sexta-bevy/`. A pasta `deploy-de-sexta-rust/` nunca foi lida pelo Bevy e fica no disco | jogador |
| `nomes.cfg` ao lado do programa (UTF-8 e ANSI) | igual | jogador |
| Sons | mesmos arquivos e mesmo misturador; a saída é o `cpal` | jogador |
| `--graficos`, `--janela` | `DEPLOY_GRAFICOS`, `DEPLOY_TELA`, `DEPLOY_JANELA`, e as opções do jogo | ferramenta |
| `shots`, `measure`, `bench` | `fotos`, `medir` e `janela`, `percurso`: as mesmas cenas, de `game/tools.rs` | ferramenta |
| `plan planta.png`: o andar construído, visto de cima | **não tem**. Não depende de placa: passa a ser `deploy-de-sexta-bevy planta [arquivo]` | ferramenta |
| `amostra` (vídeo, troca de gráficos, paredes descartadas) | não tem; mede só o desenho da raylib | ferramenta |
| `test_package.sh`, `test_screen.py`, `test_window.py`, `test_look.py` (xvfb) | não tem; conferem a janela e o pacote da raylib | ferramenta |
| `package.sh`, `build_windows.sh`, `env.sh`, `build.rs`, `oldlibc.rs`, `LEIA-ME.txt` | `release.yml` faz os pacotes | ferramenta |

## 2. O que o Bevy usa de `rust/src`

| Módulo | Usado | Só da raylib |
| --- | --- | --- |
| `rules`, `world`, `audio`, `math`, `names` | inteiros | nada |
| `game` | `preferences`, `save_file`, `session`, `tools` | `mod`, `window`, `window_tests`, `blueprint` (este fica, veja acima) |
| `gfx` | `close_up`, `coarse`, `early`, `exam_screen`, `font`, `frame`, `hud`, `interface`, `letters`, `loading`, `objects`, `pack_screen`, `packed`, `paint`, `paper`, `pen`, `phone`, `relief`, `scrap`, `sheets`, `turntable` | `mod`, `renderer`, `rl`, `shaders` |
| `high` | `bodies`, `details`, `dynamics`, `textures` | `mod`, `gl`, `render`, `shaders`, `tool` |
| raiz | — | `main`, `oldlibc`; `roles_tests` é teste e passa ao núcleo |

São cerca de 5.000 linhas de Rust só da raylib. Dentro dos módulos usados, sobram sem uso `show_loading`, `paint_sheet`, `lay_phone_screen`, `perspective`, `look_to` e `of_light`.

## 3. Testes

| Onde | Rápidos | Lentos | Total |
| --- | --- | --- | --- |
| `rust/` | 544 | 33 | 577 |
| `bevy/nucleo` | 553 | 34 | 587 |
| `bevy/src` | 72 | 2 | 74 |

Tudo passou, com os lentos (`--include-ignored`), dos dois lados. **572 dos 577 de `rust/` já rodam pelo núcleo, com os mesmos nomes, inclusive todos os 33 lentos dos robôs.** Nenhum desenha de verdade; os de `rust/` só pedem a raylib para ligar o programa. Os cinco que faltam:

| Teste | Destino |
| --- | --- |
| `roles_tests::roles_no_file_is_named_after_who_plays_them` | passa ao núcleo |
| `window_the_mouse_points_at_the_row_under_it_in_any_shape` | passa ao núcleo (só usa `Frame` e `Session`) |
| `window_shift_and_ctrl_count_on_both_sides` | já existe em `bevy/src/entrada.rs`, com as teclas do Bevy |
| `window_r_throws_a_click_fires_and_q_slams` | já existe em `bevy/src/entrada.rs` |
| `high::gl::a_video_card_is_told_from_the_processor_by_its_name` | sai com o código que testa: lê o nome da placa no OpenGL |

## 4. Como as telas pintadas chegam ao Bevy

As telas (`rust/src/gfx`) chamam `rl::rectangle`, `draw_texture`, `texture_from` etc. No núcleo, `gfx/rl.rs` tem as mesmas funções, mas anota retângulos e figuras em folhas; `bevy/src/interface.rs` leva as folhas e as figuras à placa. `high.rs` faz o mesmo com as texturas (`gl::fill_layer`). Para continuarem iguais ficam: esses dois arquivos, `screens.rs`, e todos os módulos usados do quadro acima. `gfx/rl.rs` deixa de ser imitação e passa a ser a única.

## 5. Estrutura final

**Nenhum arquivo muda de lugar.** `rust/src` continua onde está e `bevy/nucleo` continua a ligá-lo por `#[path]`. Mover as ~150 fontes não muda nada para quem joga, quebraria o histórico e os caminhos escritos nos relatos e na documentação, e daria conflito com os outros worktrees abertos.

```
rust/   regras, andar, falas, som e telas (biblioteca; sem Cargo.toml), docs/ e sounds/
bevy/   o jogo; nucleo/ compila rust/src; test.sh
```

`cd bevy && ./test.sh` (rápidos e clippy) e `./test.sh --tudo` (também os lentos).

Será apagado: os arquivos "só da raylib" de `rust/src` (menos `blueprint.rs`), `rust/{Cargo.toml,Cargo.lock,build.rs,build_windows.sh,env.sh,package.sh,test.sh,test_package.sh,test_screen.py,test_window.py,test_look.py,LEIA-ME.txt,rust-toolchain.toml,.gitignore}`.
