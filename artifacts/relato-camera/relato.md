# Câmera (itens 4 e 5 do relato de 31/12)

Branch `leonardoksn/relato-camera`, a partir de `d74a190`. Sem push, tag ou release.

## Item 5, câmera
- **Teclas invertidas** (`da6d579`): depois de um corte, apertar de novo a mesma tecla nunca manda de volta. Se na tela
  nova ela levaria para trás (mais de 115 graus) e o corpo ainda olha para onde ia, segue em frente. Outra tecla, ou o
  corpo virado, volta a valer a tela. O teste `letting_go_after_a_cut_and_pressing_again_never_walks_back` reproduz o
  relato e falha sem a correção.
- **Um ângulo por sala** (`bb282ea`): saíram os planos encenados (recepção, corredor principal e os dois de sala, que
  já não apareciam). Cada sala fechada do escritório tem um olho só; a escada, um por andar.
- **Dois modos nas opções**: já existiam (`Câmera [V]`, salvo como `camera=` no `settings.cfg`); não mudei.

## Item 4, porta que não se vê (`bb282ea` e o commit "fix: destaca as portas de aço")
- A causa: o plano do corredor olhava a parede do RH de quina. Ele saiu.
- O olho de cada sala agora é escolhido também pelas portas que mostra (teste
  `every_door_of_a_room_reads_from_its_shot`).
- O mesmo problema havia nas outras portas de aço sobre ripas (com leitor e de persiana): todas as de aço que não são
  corta-fogo ganharam guarnição clara e saliente.

## Commits
2bc76c3 docs: descreve um plano por sala e o rumo depois do corte
a2e5a7e fix: destaca as portas de aço com guarnição clara e saliente
da6d579 fix: não inverte o rumo ao apertar de novo depois de um corte
bb282ea fix: deixa um só plano de câmera por sala, com as portas à vista

## Testes
`cd bevy && ./test.sh` verde: Bevy 93 (3 ignorados), regras 753 (39 ignorados), clippy limpo. Não rodei testes lentos:
nada do que os robôs usam mudou (a câmera é só do Bevy; a guarnição é só malha).

## Fotos
`artifacts/relato-camera/antes` e `depois` (mesmos nomes). Saíram de um roteiro temporário em `tools.rs`, que não foi
para o commit.

## Escolhas de gosto
- Fora das salas (recepção e corredores), a câmera só segue atrás.
- Guarnição quase branca nas portas de aço.
- Na escada, o plano de baixo passou a ser da parede da porta; no meio do patamar agora há um corte para o de cima.
- Em sala grande o personagem fica pequeno ao fundo (até uns 21 m no Mostruário).
- A regra das teclas acima.

## Sem conferir ou fora do escopo
- Ninguém jogou; as teclas só foram testadas por código.
- Mirar, ação demorada, armário aberto e esconderijo ainda mudam o enquadramento dentro da sala, como antes.
- O mercado (ato 2, ainda sem caminho no jogo) continua com vários planos nas salas grandes.
- No Arquivo Morto o plano único vê cerca de 85% do chão; há pontos atrás das estantes.
- Não refiz fotos da câmera de ombro.
