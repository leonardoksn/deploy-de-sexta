# Deploy de Sexta

Jogo de terror 3D inspirado na vida de dev, escrito em **Rust**, com visual entre o PS1 e o PS2. Para Linux e Windows.

Versão atual: **0.11.0** ([releases](https://github.com/leonardoksn/deploy-de-sexta/releases)).

Sexta à noite, você é o protagonista, preso no escritório com o vilão, o gerente, que quer só um minutinho. Para sair:

1. **Sabotar** três dos quatro sistemas que o vilão usa: quadro geral (obrigatório), rede, ponto e e-mail, e telão. As respostas estão em pistas pelo andar e mudam a cada partida.
2. **Pegar a pistola** na caixa vermelha do corredor principal, que só então abre, e derrubar o vilão.
3. **Pegar o crachá** no bolso dele. O escritório começa a pegar fogo.
4. **Fugir** pela escada, ao lado da Recepção, antes que o fogo feche o caminho.

Cada sabotagem deixa o vilão mais esperto. Ele vê, ouve, revista esconderijos e tranca portas atrás de si. Você se defende com barulho, escuridão e o que couber em quatro espaços de mochila. O depósito e a despensa são salas seguras, com impressora para salvar e baú.

As regras completas, com todos os números, estão em [`rust/README.md`](rust/README.md).

## Jogar

Baixe o pacote da [última release](https://github.com/leonardoksn/deploy-de-sexta/releases), extraia e abra `deploy-de-sexta`. A pasta `modelos/` tem de ficar ao lado do programa. Precisa de um driver Vulkan (no Windows, uma placa de vídeo com driver atual). **O executável de Windows é compilado no GitHub Actions e nunca foi aberto num Windows.**

Use fones de ouvido.

## Controles

| Tecla | Ação |
| --- | --- |
| WASD e mouse | andar e olhar |
| Shift | correr |
| Ctrl ou C | agachar |
| E | usar, abrir, ler, guardar na mochila |
| Ctrl ou C + E | entrar embaixo de uma mesa |
| Espaço ou botão esquerdo | usar o que está na mão; atirar |
| G ou botão direito | mirar, com a arma, em terceira pessoa |
| R | arremessar a caneca ou o grampeador |
| Q | bater a porta ao lado |
| F | lanterna |
| Tab | celular |
| M | planta de papel do andar, depois de achá-la |
| B, 1 a 4 | mochila; pôr um item na mão |
| V, X | trocar entre primeira e terceira pessoa; recentrar a câmera |
| F12 | gravar um print com o estado da partida |
| Esc | pausa e opções |

## Como trocar o vilão ou o protagonista

Os dois são papéis: nada no código nem nos textos depende de quem os ocupa. Hoje o `vilao` é Plantonista e o `jogador` é Leo.

1. **Nome:** `vilao` e `jogador` em `rust/src/names.cfg` (ou num `nomes.cfg` ao lado do programa, sem compilar). Vale para objetivos, avisos, legendas e mensagens; a gagueira de medo é montada do nome. A chave antiga `gerente` continua valendo.
2. **Corpo:** `bevy/modelos/vilao.glb` e `bevy/modelos/jogador.glb`, com os mesmos nomes de animação. Como remontar: `bevy/modelos/FONTES.md`. O crachá com foto que se lê de perto é desenhado em `rust/src/gfx/exam_screen.rs`.
3. **Voz:** as legendas mudam sozinhas, o áudio não. As falas em inglês que dizem um nome estão em `docs/audios.md`.

## Compilar

Pede o [rustup](https://rustup.rs) (a versão do Rust, 1.101.0, está fixada em `rust-toolchain.toml`) e um driver Vulkan. No Linux, também as bibliotecas de som, controle e janela:

```sh
sudo pacman -S --needed alsa-lib systemd-libs wayland libxkbcommon                      # Arch
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev             # Ubuntu

cd bevy
cargo run --release
```

## Estrutura

São dois programas com as mesmas regras. O publicado é o do Bevy.

| Pasta | O que tem |
| --- | --- |
| [`bevy/`](bevy/README.md) | o jogo publicado: janela, luzes, câmera, personagens e interface no Bevy 0.20.1 |
| `bevy/nucleo/` | liga os arquivos de `rust/src` ao Bevy, sem copiá-los |
| [`rust/`](rust/README.md) | as regras, o andar, as falas e o som; também a versão com raylib, que roda sem placa de vídeo |
| `assets/` | fontes, texturas e sons, embutidos no programa ao compilar |
| `tools/` | scripts em Python que geram os assets |
| `docs/` | licença de cada áudio, desenhos e planos das funções |
| `artifacts/` | relatos e fotos de cada etapa (ignorada pelo git; o que está lá foi incluído à força) |

As versões antigas em Godot e em Blood saíram do repositório; continuam no histórico do git, até o commit `fb0ef4d`.

## Testar

```sh
cd bevy && cargo test --release --workspace    # regras e front-end do Bevy
cd rust && ./test.sh                           # testes rápidos e clippy; pede a raylib (veja rust/README.md)
cd rust && ./test.sh --tudo                    # também as partidas simuladas
```

## Publicar

Um push de tag `vX.Y.Z-rust` dispara [`release.yml`](.github/workflows/release.yml), que compila para Windows e Linux e anexa os pacotes à release de mesmo nome, que já tem de existir. A versão é a mesma em `bevy/Cargo.toml` e `rust/Cargo.toml`; um teste confere.

## Créditos e licenças

Em [`CREDITS.md`](CREDITS.md), [`docs/audios.md`](docs/audios.md) e [`bevy/modelos/FONTES.md`](bevy/modelos/FONTES.md). O repositório é privado: **parte dos áudios não tem licença e precisa ser trocada antes de abrir o jogo ao público.**
