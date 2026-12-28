# Plano da migração para o Bevy

Motor: **Bevy 0.20.1**, versão exata. A migração terminou: a versão do Bevy é a publicada. Este plano fica como registro da arquitetura. `rust/` continua, porque as regras são de lá; o programa em raylib que havia ali saiu depois, e onde este plano fala dele é registro.

O usuário quer que o jogo cresça: mais andares, mais inimigos e física. A ordem de prioridade é gráficos, dinâmica e shaders; desempenho vem depois.

## Arquitetura

São dois pacotes em um workspace. A seta diz quem conhece quem.

```
rust/src (regras, andar, falas, som)  ←  bevy/nucleo (sem Bevy)  ←  bevy/src (Bevy)
```

### `bevy/nucleo`: o jogo sem motor

- Compila por `#[path]` os módulos de `rust/src` que não desenham: `rules`, `world`, `math`, `names`, `audio`, `game/session`, `game/preferences`, `game/tools` e, do desenho, só os geradores (texturas, corpos, fonte, textos do celular e da mochila). **Nada é copiado:** um conserto feito em `rust/` vale nos dois jogos.
- Tem no lugar da raylib um `rl` pequeno, que anota o que a interface mandou desenhar e entrega o misturador de som a quem tiver a placa.
- Os testes de `rust/src` rodam também aqui, com `cargo test -p nucleo`, sem placa de vídeo e sem Bevy.

### `bevy/src`: a borda

O ECS só existe aqui. Cada plugin lê a partida e mostra; nenhum decide regra.

| Módulo | O que faz |
| --- | --- |
| `partida` | recurso com a `Session`; passo fixo de 60 Hz; entrada → regras → avisos |
| `entrada` | teclado, mouse e foco → `Input` |
| `andar` | peças fixas do andar, filhas de uma entidade `Andar` |
| `vitrine` | tudo o que se mexe: a lista do que deve aparecer, comparada com o que já existe |
| `personagens` | Vilão e colegas: glTF com esqueleto se houver arquivo, malha por código se não |
| `luzes` | lanterna, luminárias, telas e fogo; quem faz sombra |
| `camera` | câmera, efeitos e ajuste de cor |
| `ar` | poeira, fumaça, brasas e espuma |
| `interface` | mensagens, menus, mochila, senha, celular e planta de papel |
| `som` | placa de som ligada ao misturador do jogo |
| `fisica` | corpos soltos que não mudam regra |

### Preparado para crescer

- **Vários andares:** as entidades fixas são filhas de `Andar { id }`, com o lugar dele no mundo. Trocar ou empilhar andares é criar outra raiz; nenhum sistema procura "o" andar.
- **Vários inimigos:** a borda lê uma lista de `Vulto { id, quem, pose }`. Hoje as regras devolvem um vilão; o segundo inimigo entra nas regras, e a borda já desenha quantos vierem.
- **Física:** o movimento do jogador e do vilão continua nas regras, que são testadas. O `avian3d` 0.8, feito para o Bevy 0.20, cuida só do que é solto e não muda regra. Os sólidos do andar viram colisores a partir da mesma lista das regras, e o tempo da física é o do jogo.
- **Personagens:** um arquivo `modelos/<nome>.glb` ao lado do programa troca o corpo feito por código, sem recompilar. Os nomes das animações ficam em uma tabela só.

### Tela inteira

A imagem ocupa a tela inteira em qualquer proporção, sem faixas. O campo de visão vertical é o do jogo (72°) e a tela larga mostra mais dos lados. Os menus ficam no centro; bateria e itens colam na borda esquerda, e mão e mensagens, na direita.

## Fases

Cada fase é jogável, passa em `cargo test` e `cargo clippy -D warnings`, e tem commit e push próprios.

1. **Andar jogável:** núcleo, andar inteiro, movimento, colisão, lanterna, portas, tela inteira.
2. **Vilão e colegas:** corpos, poses, perseguição e captura; carregamento de glTF.
3. **Missão e itens:** itens, letreiros, terminal, totem, painel, disjuntores, arremesso.
4. **Mãos e telas:** mochila, celular, planta de papel, notas e senha.
5. **Menus e opções:** título, pausa, opções gravadas, captura e fim.
6. **Som e falas:** placa de som, legendas e mensagens.
7. **Confronto, incêndio e final.**
8. **Acabamento:** shaders de fogo, fumaça e película, reflexo, física solta, medição e instalação.

## Critérios de paridade

Um item tem paridade quando:

1. **As regras são as mesmas:** os testes de `rust/src` passam compilados no `nucleo`.
2. **A cena aparece:** as situações de `deploy-de-sexta shots` saem no Bevy pelas mesmas funções, e foram olhadas uma a uma ao lado das da raylib.
3. **Dá para jogar:** o robô dos testes percorre a cena na janela de verdade, com a entrada real conferida.
4. **Ocupa a tela:** 4:3, 16:9, 16:10 e 21:9, sem faixa nem texto cortado.

O que não cumprir os quatro aparece como falta em `artifacts/bevy/migracao.md`.

## Riscos

- **Outros trabalhos em curso:** a `rust-ps2` muda regras e interface. As ligações por `#[path]` ficam só em `bevy/nucleo/src`, para o ajuste ser em um lugar.
- **Luz atravessando parede:** o Bevy não limita uma luz a certos objetos. Lâmpada sem sombra só acende se estiver no mesmo ambiente de quem olha.
- **Windows e PC sem placa de vídeo:** não há como testar aqui; ficam registrados.
