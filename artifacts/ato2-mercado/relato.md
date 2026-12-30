# Ato 2, o mercado: a estrutura vazia e andável

Branch `leonardoksn/ato2-mercado`, sem push.

## Como jogar

```sh
cd bevy
target/release/deploy-de-sexta-bevy mercado
```

`DEPLOY_ATO=2` faz o mesmo em `fotos`, `medir` e `janela`. A partida começa no corredor dos funcionários, logo fora da porta da Escada do escritório, olhando para o Ponto e armários.

O executável está em `bevy/target/release/deploy-de-sexta-bevy`, com o link `modelos` ao lado.

## O que fiz

- **Planta.** `mercado.py` virou `rust/docs/mapa-aprovado-mercado.json`: 45 áreas, 67 passagens, 86 móveis e 3 balcões. Um teste compara o mapa montado com ela. Não mudei a planta; só dei os nomes "Vestiário 1" e "Vestiário 2" aos dois vestiários e escrevi "Antecâmara" numa palavra.
- **Alcance.** Um teste confere que se chega a pé a todas as salas, e outro põe um robô para passar por todas elas de verdade, abrindo as portas.
- **Portas.** Todas destrancadas. O que cada uma vai pedir já está registrado nos dados. Há porta comum, vaivém (abre com o corpo), tiras de plástico, porta de câmara fria (corre para o lado) e portão de aço (não abre).
- **Câmeras fixas** em todo o mercado: por sala, por trecho de corredor e por corredor entre gôndolas. A área de venda tem 36 planos e o depósito, 19. Um teste confere que cada plano vê quem joga em pelo menos 80% do seu chão, e em 95% no total.
- **Luz** fria, baixa e parada. Nada pisca.
- **Troca de lugar.** O salvamento diz em qual dos dois lugares se está. Carregar um do outro lugar troca o mapa. Há teste, e as fotos `troca-1` e `troca-2` mostram o programa indo e voltando.
- **Fotos.** 120 do mercado, com e sem lanterna. No git estão as folhas `folha-*.jpg`; as fotos inteiras (19 MB) ficam só neste worktree, em `artifacts/ato2-mercado/fotos/`. Olhei todas em folhas de miniaturas. Elas me fizeram corrigir três coisas: quem joga sumia atrás das estantes das câmaras frias, a lente ficava bem em cima de algumas portas, e quem parava exatamente na divisa entre dois planos recebia o plano errado.

## O que medi

Radeon RX 6700, 1280x720, sem janela. **Os tempos valem pouco**: outros agentes usavam o computador, e a mesma cena do escritório deu 19 ms numa vez e 29 ms na outra.

| Cena | Mediana | 99% | RAM, pico | Vídeo, pico |
| --- | --- | --- | --- | --- |
| Escritório, parado (2 vezes) | 19,0 e 28,6 ms | 36 e 70 ms | 894 e 923 MB | 768 MB |
| Mercado, parado (2 vezes) | 31,1 e 31,0 ms | 62 e 82 ms | 746 e 730 MB | 705 e 512 MB |
| Escritório, com o vilão, 25 s | 41,8 ms | 106 ms | 904 MB | 1218 MB |
| Mercado, passeio de 300 s | 25,7 ms | 76 ms | 762 MB | 961 MB |

As cenas com movimento não são iguais: no mercado não há vilão. Parado, o mercado não saiu mais rápido que o escritório nestas medições.

A contagem do que se desenha não depende da carga do computador:

| | Escritório, recepção | Mercado, área de venda |
| --- | --- | --- |
| Triângulos no lugar inteiro | 3,66 milhões | 2,75 milhões |
| Triângulos à vista da câmera | 1,85 e 1,70 milhão | 0,62 milhão |
| Triângulos nas sombras | 4,5 e 4,3 milhões | 2,7 milhões |
| Malhas na placa | 192 MB | 146 MB |

**Precisa esconder o que a câmera não vê? Por agora, não.** O que está fora do quadro ou longe já não é desenhado, e a área de venda desenha cerca de um terço do que a recepção desenha. Vale medir de novo quando entrarem criaturas e mais objetos.

Escolher os 36 planos da área de venda leva 17,5 ms, uma vez, a cada entrada nela. Pode custar um quadro.

## Testes

Suíte completa, com as partidas simuladas: **744 passaram, 0 falhas, nenhum pulado** (656 das regras e 88 do Bevy). O clippy não acusa nada. Rodei o mesmo que `./test.sh --tudo`, dividido em três partes ao mesmo tempo. Antes de eu mexer, a suíte rápida tinha 615 testes passando; os do escritório continuam passando.

## O que NÃO fiz

- Criaturas, monstro, ordens do celular, bateria, chaves, pedidos, gerente, guardiã e cenas, como pedido.
- A ligação com o fim do ato 1.
- Ponto de salvar no mercado: não há nenhum.
- Objetivo do ato 2. O celular ainda mostra o objetivo do ato 1.
- Mapa do mercado no celular: o desenho ainda tem as medidas do escritório.
- Som próprio do mercado.

## O que não está provado

- **Ninguém jogou com teclado e mouse, nem abri a janela do jogo.** Vi por fotos e por robô. O corte de câmera ao andar entre as gôndolas precisa de alguém jogando.
- **Quadros por segundo em computador livre.** Falta repetir a medição com a máquina parada.
- Houve um quadro de 360 ms no passeio de 300 s. Não achei a causa; pode ser a carga dos outros programas.
- O modo `contas` tem um teste de "sem o que não se vê" que hoje não retira peça nenhuma, nem no escritório. Não o usei e não o consertei.

## Para você decidir ou saber

- O teto tem 4,2 m, como no escritório, e a névoa fecha cedo. A área de venda parece grande, mas não se vê de ponta a ponta.
- O portão do meio das docas (107, 12) está levantado, só para se chegar à doca.
- Pus móveis que a planta não desenha, para as salas não ficarem nuas: a escada, bancadas, mesas de escritório, máquinas de frio, caixotes. São 49 e estão em `EXTRA_FITTINGS`, separados dos da planta.
- Salas parecidas têm fotos quase iguais (Comercial, Gerência e RH; as lojas da galeria). Vão precisar de algo próprio.

## O que mudou em arquivo comum

Novos, só do mercado: `rust/src/world/market*.rs`, `bevy/src/mercado.rs`, `bevy/src/planos_mercado.rs`.

- **Mapa** (`floor.rs`, `plan.rs`, `office.rs`): a lista de salas tem agora as dos dois lugares; o andar sabe qual é o seu; a porta tem largura e tipo de folha.
- **Portas** (`encaixe.rs`, `locks.rs`, `tricks.rs`, `assist.rs`, `look.rs`): usam a largura da porta em vez de um número fixo.
- **Escada** (`stairs.rs`): o andar de cima só existe no escritório.
- **Salvar** (`rules/save.rs`, `snapshot.rs`, `session.rs`): grava o lugar. Salvamento antigo, sem esse campo, vale como escritório.
- **Câmera** (`bevy/src/planos.rs`): no mercado usa os planos novos, e quem está exatamente na divisa entre dois planos fica com um dos dois. Isto vale também para o escritório.
- **Bevy** (`main.rs`, `fisica.rs`, `retro.rs`, `fotos.rs`, `nucleo/src/vitrine.rs`, `nucleo/src/game/window.rs`): entrada de teste, troca de lugar, portas novas e câmera do título.
- **Ferramentas** (`tools.rs`, `blueprint.rs`, `paper.rs`): fotos e medição do mercado; as do escritório ficam só nas salas dele.
- **Testes** que percorriam todas as salas agora percorrem as do escritório.
- **Guias**: `AGENTS.md`, `rust/README.md`, `bevy/README.md`.
