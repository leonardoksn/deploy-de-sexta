# Relato de 31/12, itens 7 e 8: pé de cabra e curativos

Branch `leonardoksn/relato-itens`, sobre `terceira-pessoa` (`d74a190`). Sem push, tag ou release.

## Item 7: o que se força se vê antes (`eecd2d1`)

Lista completa do que o pé de cabra força, e a marca de cada um:

| Lugar | Marca |
| --- | --- |
| Porta da Casa de máquinas (corredor do fundo) | cano enferrujado atravessado no vão, batente lascado |
| Armário da Vigilância | corrente com cadeado |
| Armário dos servidores | corrente com cadeado |
| Gavetas de aço do arquivo morto e do almoxarifado | gaveta torta, um palmo para fora, acorrentada |
| Porta do controle, no mercado | a corrente que já existia |
| Dez armários dos funcionários, no mercado | corrente com cadeado |

A marca some quando o lugar cede. A porta do almoxarifado para a Casa de máquinas não se força (tem um armário atrás) e ficou como estava.

- Regras e desenho em `rust/src/world/pry.rs`. O teste `pry_tests.rs` descobre o que se força pelo que as regras fazem, e não pela lista das marcas.
- O armário dos servidores ocupava o mesmo lugar no chão de um armário de esconderijo e por isso não aparecia. Foi para a parede norte, ao lado da porta (`STASHES[ST_SERVERS]`).

## Item 8: curativos empilham (`3665419`)

Até 3 por vaga (`bandage_stack`, em `tuning.rs`). O quarto pede outra vaga; com a mochila cheia, ainda entra numa pilha com lugar. Largar ou enfaixar tira um. A vaga mostra `x3` e o aviso da mão, `Curativo (3)`. Campo novo `Pack::extra`, salvo como `pack_extra`; um save antigo carrega com um por vaga.

## Testes

- `cd bevy && ./test.sh`: verde (759 regras, 99 Bevy, clippy limpo).
- Lentos afetados, os de `robot_`, `orders_`, `market_quest_nothing` e `cloths_robots`: 15 verdes em 878 s. Os demais lentos não rodaram.

## Fotos

- `artifacts/relato-itens/antes/` e `depois/`: `marca-escritorio-*` e `marca-mercado-*`, uma de perto e uma de longe por lugar, na ordem de `Office::pry_spots`.
- `depois/curativos-na-mao.png` e `curativos-na-mochila.png`.

## Escolhas de gosto

- Corrente com cadeado como sinal único de "força com o pé de cabra" nos móveis; cano na porta, por ser o que a prende por dentro.
- Os avisos viraram "Armário acorrentado" e "Gaveta acorrentada".
- Três curativos por vaga, e não quatro.

## Sem conferir

- Ninguém jogou: só fotos.
- No vestiário do mercado, a câmera fixa olha os armários de cima e no escuro: a corrente aparece pequena, quase só o brilho do cadeado. Vale rever depois de juntar o trabalho da câmera (itens 4 e 5).
- O armário dos servidores aparece bem do lado da porta, mas de outros pontos da sala os racks o encobrem.
- `rust/src/game/tools.rs` ganhou duas cenas de foto (`pry_places`, `bandage_stacks`); é arquivo que outras sessões podem ter mexido.
