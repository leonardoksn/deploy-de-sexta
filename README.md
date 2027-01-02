# Deploy de Sexta

Jogo de terror 3D escrito em **Rust**, com visual entre o PS1 e o PS2. Para Linux e Windows.

Versão atual: **0.11.0** ([releases](https://github.com/leonardoksn/deploy-de-sexta/releases)).

Sexta. O sistema parou às 21:47, e às 22:40 você volta ao escritório, porque o plantão não atende. A porta da escada bate atrás de você. O andar está sem luz e sem rede. Numa sala, um servidor velho repete a mesma linha há onze anos: "sem resposta". Para sair:

1. **Religar a rede**, nos servidores. Ela solta a porta do norte. É também quando alguma coisa responde.
2. **Religar a energia**, no quadro geral da copa. As luzes voltam, e com elas você é visto de mais longe.
3. **Refazer o crachá**, que ficou em casa: o relógio de ponto do RH imprime a segunda via.
4. **Soltar a trava da saída**, que volta sozinha: quem a segura é uma máquina velha no andar de cima, que pede um disco, um pendrive e três momentos de uma noite antiga.
5. **Sair.** Quem tira o pendrive fica trancado com o dono da sala. Vencido, as portas se abrem, e o resto do andar vem atrás: é correr até a escada e descer.

As respostas dos painéis estão em papéis pelo andar, mudam a cada partida e pedem sempre duas informações.

O que está no andar vê, ouve, revista esconderijos e golpeia: o corpo dele, o som e a marca no chão avisam antes do golpe. Você se defende saindo da frente, com barulho, escuridão e o que couber em quatro espaços de mochila (seis, com a bolsa que ficou na despensa). Nenhuma sala é segura: no depósito e na despensa há uma impressora que salva a partida, e só com ele longe.

As regras completas, com todos os números, estão em [`rust/README.md`](rust/README.md).

## Jogar

Baixe o pacote da [última release](https://github.com/leonardoksn/deploy-de-sexta/releases), extraia e abra `deploy-de-sexta`. A pasta `modelos/` tem de ficar ao lado do programa. Precisa de um driver Vulkan (no Windows, uma placa de vídeo com driver atual). **O executável de Windows é compilado no GitHub Actions e nunca foi aberto num Windows.**

Use fones de ouvido.

## Controles

| Tecla | Ação |
| --- | --- |
| WASD | andar, em relação à tela |
| Shift | correr, enquanto há fôlego |
| Ctrl ou C | agachar |
| E | usar, abrir, ler, guardar na mochila |
| Ctrl ou C + E | entrar embaixo de uma mesa |
| E, de novo | largar no meio o que leva tempo; na porta da escada, retoma-se depois |
| Espaço ou botão esquerdo | usar o que está na mão |
| Botão direito ou G, com a arma | mirar; com a câmera de ombro, o tiro vai para o ponto no centro da tela, sem trava |
| R | recarregar a arma (ela não recarrega sozinha) ou arremessar a caneca ou o grampeador |
| Q | bater a porta ao lado |
| F | lanterna |
| Tab | celular |
| M | planta de papel dos dois andares, depois de achá-la |
| B, 1 a 6 | mochila; pôr um item na mão |
| V | ligar e desligar a câmera de ombro, que você gira com o mouse ou as setas |
| X | recentrar a câmera |
| F12 | gravar um print com o estado da partida |
| Esc | pausa e opções |

O jogo também se joga inteiro com um controle Xbox, e as telas passam a dizer os botões dele: a tabela está em [`rust/README.md`](rust/README.md#controle).

## Como trocar o vilão ou o protagonista

Os dois são papéis: nada no código nem nos textos depende de quem os ocupa. Os nomes em uso são os que estão nesse arquivo.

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
# ou, só para testar o combate numa sala à parte: cargo run --release -- treino
```

## Estrutura

| Pasta | O que tem |
| --- | --- |
| [`bevy/`](bevy/README.md) | o jogo: janela, luzes, câmera, personagens e interface no Bevy 0.20.1 |
| `bevy/nucleo/` | compila os arquivos de `rust/src` como biblioteca, sem copiá-los |
| [`rust/`](rust/README.md) | as regras, o andar, as falas, o som e as telas, sem motor; não se compila sozinha |
| `assets/` | fontes, texturas e sons, embutidos no programa ao compilar |
| `tools/` | scripts em Python que geram os assets |
| `docs/` | licença de cada áudio, desenhos e planos das funções |
| `artifacts/` | relatos e fotos de cada etapa (ignorada pelo git; o que está lá foi incluído à força) |

As versões antigas saíram do repositório e continuam no histórico do git: Godot e Blood até o commit `fb0ef4d`, e o programa em raylib até o `39fa12e`.

## Testar

```sh
cd bevy && ./test.sh           # testes rápidos (regras e Bevy) e clippy
cd bevy && ./test.sh --tudo    # também as partidas simuladas
```

## Publicar

Um push de tag `vX.Y.Z-rust` dispara [`release.yml`](.github/workflows/release.yml), que compila para Windows e Linux e anexa os pacotes à release de mesmo nome, que já tem de existir. A versão é a mesma em `bevy/Cargo.toml` e `bevy/nucleo/Cargo.toml`; um teste confere.

## Créditos e licenças

Em [`CREDITS.md`](CREDITS.md), [`docs/audios.md`](docs/audios.md) e [`bevy/modelos/FONTES.md`](bevy/modelos/FONTES.md). O repositório é privado: **parte dos áudios não tem licença e precisa ser trocada antes de abrir o jogo ao público.**
