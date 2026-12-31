# Leitores de crachá do mercado (depois da etapa 2)

Commit `31f5228`, em cima da integração `a482b11`. Fotos dos dois lados: `leitores.jpg`.

- **Têm leitor agora:** o monitoramento (x 13, z 42,5) e a sala do rack (x 13, z 50). Usam a peça do escritório, `Plan::reader`, nas duas faces da parede, com o visor aceso e parado. A etiqueta tem um traço na primeira e dois na segunda.
- **Na sala do rack** a parede é de vidro: o leitor fica num montante de aço, do lado da dobradiça, porque do outro lado correm os três trincos. A porta continua de vidro, mas soa como as de aço.
- **A do controle (x 18, z 57) ficou sem leitor.** Ela é presa por corrente, abre com o pé de cabra e só fala da corrente. Na planta ela também diz "pedido", como a do monitoramento. Um leitor ali não faria nada.
- **As outras portas** não falam em leitor, crachá nem cartão. A de emergência da câmara diz só "Sem maçaneta por este lado.".
- **Sons:** recusa, trava elétrica, abrir e fechar de aço, só nessas duas. Quando o recebimento libera a sala do rack, a trava estala lá na porta.
- **Texto:** com o pedido aberto, a do monitoramento, já tentada, diz "[E] Encostar o crachá", como no escritório.
- **Testes novos:** toda porta do mercado que fala em leitor, crachá ou cartão tem um de cada lado, aceso e alcançável, e não sobra leitor em outra; e só essas duas têm os sons.
- **Limite:** no corredor, a câmera fixa mostra o leitor do monitoramento de perfil e pequeno. Vê-se o visor aceso, mas não a etiqueta.
- **Arquivos comuns mudados:** `locks.rs`, `acts.rs`, `tools.rs` (quatro fotos) e `rust/README.md`.

**Suíte completa verde:** núcleo 678 rápidos e 32 lentos, Bevy 92, nenhuma falha, clippy limpo. As duas falhas do escritório contadas abaixo não aparecem mais com a integração `a482b11`. Rodei as mesmas partes do `./test.sh --tudo` lado a lado, e não o script em si.

# Ato 2, o mercado: trancas, chaves e celular (etapa 2)

Branch `leonardoksn/ato2-mercado`, sem push. O relato da etapa 1, o mercado vazio, está logo abaixo.

## Como jogar

`cd bevy && target/release/deploy-de-sexta-bevy mercado`. A partida começa no corredor dos funcionários, com o pé de cabra na mão.

## O que fiz

| Parte | Commit |
| --- | --- |
| A. Materiais, portas de chapa e 69 objetos por área | `8883e8a` |
| A. Teto alto na área de venda e no depósito (gosto, sozinho) | `7bf7010` |
| B. As cinco sequências de portas, o robô e o teste das sementes | `41ad0c5` |
| C. Salvar, passo de agora e mapa no celular | `4bc5fee` |
| Junção de `terceira-pessoa` até `7c4df34` | `00ef6c5` |

- **Trancas.** Todos os passos, de *a* até *o*, funcionam, com chaves, haste, crachá, quadro de energia, pedido em três passos e três trincos na sala do rack. As regras estão em `rust/README.md`, em "O mercado".
- **Papéis.** Seis para ler, mais a guia, que toma o lugar do canhoto. O armário certo muda a cada partida.
- **Marcos.** `market_marcos.rs`, no molde de `marcos.rs`: 17 passos que criaturas e cenas podem escutar.
- **Celular.** Um quarto aplicativo, o mapa, que só existe no mercado. `M` abre direto nele.
- **Salvar.** Impressora no monitoramento. É a única do ato, e só se chega a ela depois do pedido.
- **A falha de `refresh_his_way`.** Consertei na raiz: no mercado ele sai no começo. Outras três funções liam a tabela de portas do escritório: `can_unlock`, `bolt` e `drop_the_network_locks`.

Fotos: `trancas-1..3.jpg`, `trancas-portas.jpg`, `trancas-papeis.jpg`, `celular-e-salvar.jpg` (as três primeiras e a das portas estão clareadas para se ver melhor). Elas me fizeram pôr na tela o nome do armário e da alavanca: a câmera de cima não mostrava o número.

## O que é provisório

- O molho do gerente está à mão num corpo coberto, na câmara de carnes.
- O crachá do gerente está num caixote, na câmara de congelados, sem guardiã.
- Passar pelo portão das docas só marca o fim e mostra "Fim do segundo ato.".

## O que medi

- O robô, correndo e sabendo o caminho, fecha o ato em **382 s**. Quem não sabe vai levar bem mais; não medi quanto.
- **240 sementes, 240 fecham.** Cada uma começa com 12 ações sorteadas, fora de ordem, e é salva e aberta duas vezes no meio.
- **Quadros por segundo: a medição continua sem valer.** Não repeti: às 13:29 a máquina tinha carga 87 em 16 núcleos, com testes de outros trabalhos rodando. O número da etapa 1, abaixo, também não vale.

## Testes

Rodados depois da junção com `terceira-pessoa`:

| Parte | Passaram | Falharam |
| --- | --- | --- |
| Núcleo, rápidos | 662 | 0 |
| Núcleo, lentos | 30 | **2** |
| Bevy, todos | 92 | 0 |

O clippy não aponta nada. As 240 sementes do mercado estão entre os lentos e passaram de novo.

**A suíte completa não está verde.** As duas falhas são do escritório:

- `escape_running_out_of_sight_works_without_any_hiding_place`: só correndo, escapa em 53,4% das vezes, e o teste pede ao menos 55%.
- `robot_never_stands_stuck_in_72_nights`: na semente 34, a noite passa dos 1200 s já na etapa da saída.

**Elas não vieram deste trabalho.** Rodei os dois casos em `7c4df34`, sem o mercado novo, e deram o mesmo resultado: 0,5343915 e `34:tempo(Exit)/3/1203s/67`. Não mexi nos limites dos testes nem no equilíbrio do ato 1, e não procurei a causa.

## O que NÃO fiz

- Criaturas, monstro, ordens do celular, bateria, guardiã e cenas 11 a 20, como pedido.
- Ligação com o fim do ato 1 e com o ato 3.
- Sons próprios do mercado: as trancas usam os do escritório.

## O que não está provado

- **Ninguém jogou com teclado e mouse, nem abri a janela.** Vi por fotos e robô.
- O robô sabe onde está tudo. Ele prova que nada trava, e não que as pistas bastam para uma pessoa.
- O teste das sementes não larga nem troca o pé de cabra. Sem ele na mão não se abrem os armários nem a corrente; largado, ele fica no chão, onde se pode pegar de novo.

## Para você saber

- **A corrente do controle** pode ser arrebentada antes do pedido. A tabela de portas diz "pedido", mas o pé de cabra já está com quem joga, e nada no lugar explicaria a recusa.
- **Portas que nunca abrem** (lotérica, ótica, comercial e outras) não respondem ao `E` e não aparecem no mapa.
- Dúvidas de gosto: `duvidas-de-gosto.md`, itens 7 a 11 desta etapa. Elas vieram dentro dos commits das partes B e C, e não em commits só delas; digo onde se muda cada uma.

## O que mudou em arquivo comum

- **Portas** (`locks.rs`, `office.rs`, `bot.rs`, `pack.rs`, `encaixe.rs`, `reaching.rs`, `breakers.rs`): as do mercado têm regras próprias, e há a folha de enrolar.
- **O que `E` usa** (`office.rs`, `player.rs`, `assist.rs`, `obstruction.rs`, `acts.rs`): alvo novo, `Target::Market`.
- **Papéis** (`puzzles.rs`, `exam.rs`, `panel_hand.rs`, `gfx/exam_screen.rs`, `gfx/pack_screen.rs`): `Panel::Sheet` e os bolsos do mercado.
- **Celular** (`handset.rs`, `phone_pages.rs`, `paper_map.rs`, `sabotagem.rs`, `gfx/phone.rs`, `session.rs`, `bevy/src/interface.rs`): página do mapa e passo de agora.
- **Salvar** (`salvar.rs`, `snapshot.rs`, `rules/save.rs`): impressora por lugar e seis campos novos.
- **Aparência** (`gfx/paint.rs`, `floor.rs`, `bake.rs`, `stairs.rs`, `bevy/src/retro.rs`, `bevy/src/facho.rs`, `nucleo/src/vitrine.rs`, `nucleo/src/gfx/mod.rs`): da Parte A e as peças das trancas.
- **Outros**: `tuning.rs` (tempo da guia), `tools.rs` (fotos dos passos), `mod.rs`, testes e `rust/README.md`.

---

# Etapa 1: a estrutura vazia e andável

O que segue é como estava na entrega da etapa 1. Portas destrancadas, falta de salvamento, de objetivo e de mapa já não valem.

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
