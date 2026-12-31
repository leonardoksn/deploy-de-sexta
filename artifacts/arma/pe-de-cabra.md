# O pé de cabra

Modelo novo, só em código. No branch `leonardoksn/arma` ele **não está ligado ao jogo**. A ligação já está feita e testada num commit
só, no branch local `leonardoksn/pe-de-cabra-ligado`.

## O que estava ruim no velho

- Eram dois objetos diferentes: um no chão e no exame, outro na mão. O da mão era um cano reto com três caixas; a ponta era um bloco.
- O do chão tinha uma volta na ponta, mas sem garra nem fenda: parecia uma bengala. Os dois eram de um vermelho só, liso.

## O que foi feito

Barra sextavada, vermelha e lascada, com o aço escuro à mostra nas falhas. Uma ponta é a garra curva com a fenda em V, terminada em
duas unhas; a outra é a cunha chata. As duas são de aço claro. Tem 72 cm, 13 cm de garra e 388 triângulos, sem textura.
A barra tem 3,4 cm de quina a quina, mais grossa que uma de verdade, para se ver de longe. Agora é **a mesma forma** nos três usos.

| Arquivo | O que é |
| --- | --- |
| `bevy/modelos/gerador/pe_de_cabra.py` | o gerador (`gerador/construir.sh pe_de_cabra`) |
| `bevy/modelos/gerador/pecas.py` | o que ele e o revólver têm em comum; o revólver sai idêntico ao de antes |
| `bevy/modelos/pe_de_cabra.glb` | o modelo |
| `rust/src/world/pe_de_cabra_malha.rs` | a mesma malha, gravada pelo gerador; não mudar à mão |
| `rust/src/world/pe_de_cabra.rs` | `Mesh::pry_bar(onde)`, com um teste |

No `revolver.rs`, separei a parte que desenha a malha (`painted`), porque os dois a usam, e o número dos pontos passou de 16 para 32
bits. `Mesh::revolver` se chama do mesmo jeito.

## Como ligar

`git cherry-pick leonardoksn/pe-de-cabra-ligado` (depois de juntar o `leonardoksn/arma`). O commit muda três coisas:

1. `rust/src/world/locks.rs`: `crowbar()` chama `pry_bar(HERE)`. Isso troca o do depósito, o largado no chão, o da mochila e o do exame.
   A posição e o giro são os de antes.
2. `bevy/modelos/gerador/objetos.py`: o boneco usa a mesma peça. A mão direita segura a 36 cm da garra; a garra vira para onde os
   dedos apontam.
3. `bevy/modelos/jogador.glb`, refeito com `gerador/construir.sh jogador`. Comparei com o de antes: ossos, animações e as outras coisas
   da mão saíram iguais; só o pé de cabra mudou.

Se alguém tiver mudado o `jogador.glb` no meio do caminho, não fique com o meu: junte o `objetos.py` e refaça.
Juntar `leonardoksn/arma` com `leonardoksn/ato1-combate` dá um conflito em `gerador/construir.sh`, na lista de nomes: ficam os dois lados.

## O que não ficou bom ou não foi provado

- **O pé de cabra carregado não aparece na mão no jogo de hoje**, nem o velho nem o novo: ele só surge no golpe e ao forçar uma porta. Para
  as fotos "levado", eu o mostrei à força. Para valer, quem ligar precisa mostrá-lo em `bevy/src/gestos.rs` quando ele estiver na mão.
- Com a lanterna acesa, a mão direita já segura o celular. Mostrar os dois juntos põe o celular e a barra na mesma mão.
- De costas, o corpo tapa a barra quase toda, no golpe também.
- Ao forçar o armário, o corpo e a porta tapam a garra: nas fotos não dá para dizer se ela entra na fresta ou atravessa a porta.
- No escuro, sem lanterna, na mão ele fica bem apagado. O aço das pontas é o que se vê.
- Só vi fotos paradas.

## Fotos

Em `artifacts/arma/fotos-pe/`: `antes-e-depois.jpg` (o velho à esquerda de cada par) e `estudio.jpg` (fora do jogo). Os pares soltos são
`deposito`, `chao`, `chao-escuro`, `exame`, `exame-verso`, `levado`, `levado-escuro`, `golpe`, `golpe-escuro`, `golpe-quina`, `golpe-costas` e
`porta`.

## Testes

`./test.sh`: no `leonardoksn/arma` e no `leonardoksn/pe-de-cabra-ligado`, 90 do Bevy e 671 das regras passaram, nenhum falhou, clippy
sem aviso. Não rodei as partidas simuladas (`--tudo`), nem testei o commit da ligação já juntado ao combate: com o combate junto, só
tirei fotos. O branch local `foto-pe` tem o remendo das fotos; não é para juntar.
