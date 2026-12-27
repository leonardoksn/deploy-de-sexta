# Tarefa `inventario`: papéis reabríveis e exame de item

Base: `fb0ef4d`. Vale nas duas versões (Bevy e raylib): as regras e as telas são código comum de `rust/src`.

## O que mudou

**Inventário (tecla `B`, a mesma de antes).** A mochila aberta virou uma tela com três fileiras e a ficha do escolhido:

- **Na mochila**: as quatro vagas de hoje, cada coisa com a figurinha do próprio modelo dela.
- **Nos bolsos**: o que se leva fora das vagas e se pode examinar (chave do depósito, chave da despensa, chave, crachá provisório, crachá do gerente). Foi acrescentada por causa da queixa do usuário: a chave vai para o bolso, e não para uma vaga, então sem essa fileira ela continuaria sem interação.
- **Papéis e pistas**: todo `Clue` já lido, com a figurinha no formato dele (folha, cartão, tira de recibo, crachá, post-it, foto, agenda, quadro...). Reabre quantas vezes quiser. As vagas dos que faltam ficam à vista, vazias.
- **Ficha** à direita: figurinha grande, nome, uma frase e os botões (`[E] Examinar`; nas coisas da mochila também `[Espaço] Na mão` e `[R] Largar`).

**Exame.** O item aparece grande sobre o andar escurecido (que continua). Gira em degraus de 5 graus com as setas (um toque, um degrau; com a tecla no fundo, repete) ou arrastando o mouse; `V` vira 180 graus; `Z`/`X` ou a roda do mouse aproximam e afastam; `Esc` volta ao inventário. Embaixo, o nome e uma frase que muda com o lado à vista. Os quatro comandos também são botões clicáveis.

- Coisas da mochila e chaves: o **próprio modelo 3D** delas (`Mesh::thing_of`), desenhado na memória por um rasterizador pequeno (`gfx/turntable.rs`) e mandado à placa como figura, pelo mesmo rebaixamento dos painéis (`gfx/coarse.rs`). Não usa câmera de motor nenhum, por isso é igual nas duas versões.
- Papéis: folha de duas faces com a pintura que cada um já tinha em `gfx/sheets.rs`, mais um verso pintado para cada um.
- Os dois crachás de bolso não tinham modelo com frente e verso: são folhas de duas faces pintadas.

**Verso com conteúdo.**

| Item | Frente | Verso |
| --- | --- | --- |
| Chave do depósito | a chave e o chaveiro | fita crepe "DEP." colada no chaveiro |
| Recibo | a via batida à máquina | "Deixei na segunda gaveta." à caneta |
| Crachá esquecido | foto, nome e cargo | o bilhete do Rafael, colado |
| Cartão de aniversário | capa impressa, "Parabéns!" | "Cida!", o dia do bolo, a escala, "Todos do RH" |
| Foto da festa | a foto com a hora no canto | "Último brinde antes da reunião." à caneta |
| Crachá do gerente | foto e nome | adesivo "Sextou? Só depois do deploy." |
| E-mail, post-it | como antes | marca de caneca; faixa de cola com poeira |
| Os outros papéis | como antes | verso sem texto, com a sujeira de cada um |

As respostas e a lógica dos puzzles não mudaram. Só mudou de lado: o texto do cartão ganhou a linha "Parabéns!" na frente e "Todos do RH" atrás (antes era uma linha só, "Parabéns! Todos do RH"); a frase da foto foi para o verso (a hora, que é a resposta, continua na frente).

**Lida por inteiro.** Ficou do tamanho certo, sem precisar do atalho: a anotação ao lado do painel (`clue_card`/`clue_jotting`) só inclui "Cida: dia N" depois que o verso do cartão foi visto. O cartão é o único cuja anotação está no verso. `puzzles.read` (que move as pistas "procuradas" e o `knows`) não foi tocado.

**Primeira leitura no cenário.** Abre na mesma tela de exame, de frente e no tamanho de leitura de antes; `E` guarda, `Esc` também.

**Mouse e teclado.** Nas duas telas: setas, `E`/Enter, `Esc`, e o mouse com a luva dos painéis, realce da vaga e do botão sob o cursor, e clique (o clique no item já escolhido examina). O mouse só é solto com o inventário ou o exame abertos; não anda nem vira o personagem.

## Decisões tomadas (para o usuário confirmar ou desfazer)

1. **`E` na mochila agora examina**; pôr na mão ficou no **Espaço** (que já valia) e nas teclas `1` a `4`. Antes `E` também punha na mão.
2. **Fileira "Nos bolsos"**, além das duas pedidas (motivo acima).
3. Lanterna, celular, mapa e pistola não viram item: têm tecla própria. Aparecem numa linha "Também: ...".
4. O que estava no salvamento conta como já virado: o estado "ainda não virei o cartão" não é salvo (evita mexer no formato do salvamento).
5. O aviso do começo da noite passou de "fica guardado no celular" para "fica guardado na mochila [B]".
6. As fotos giratórias das coisas (uma câmera por vaga, nos dois front-ends) foram removidas: as figurinhas novas as substituem.

## Fotos

Depois, em `fotos/` (Bevy, 1280x720). Antes, em `antes/` (binário da base). Raylib, em `raylib/`.

| Antes | Depois |
| --- | --- |
| ![](antes/y-mochila-no-fogo.jpg) | ![](fotos/inv-01-mochila.jpg) |
| ![](antes/92-papel-card.jpg) | ![](fotos/92-papel-card.jpg) |
| ![](antes/92-papel-receipt.jpg) | ![](fotos/92-papel-receipt.jpg) |

Inventário, ficha e cursor:

| | |
| --- | --- |
| ![](fotos/inv-02-ficha-da-chave.jpg) | ![](fotos/inv-04-cursor-do-mouse.jpg) |
| ![](fotos/inv-05-botao-realcado.jpg) | ![](fotos/inv-01-mochila-com-aviso.jpg) |

A chave, de frente e de verso:

| | |
| --- | --- |
| ![](fotos/inv-10-chave-frente.jpg) | ![](fotos/inv-10-chave-verso.jpg) |
| ![](fotos/inv-10-chave-girada.jpg) | ![](fotos/inv-10-chave-verso-perto.jpg) |

Papéis de formatos diferentes, frente e verso:

| Frente | Verso |
| --- | --- |
| ![](fotos/inv-20-cartao-frente.jpg) | ![](fotos/inv-20-cartao-verso.jpg) |
| ![](fotos/inv-21-recibo-frente.jpg) | ![](fotos/inv-21-recibo-verso.jpg) |
| ![](fotos/inv-22-cracha-frente.jpg) | ![](fotos/inv-22-cracha-verso.jpg) |
| ![](fotos/inv-24-postit-frente.jpg) | ![](fotos/inv-24-postit-verso.jpg) |
| ![](fotos/inv-25-foto-frente.jpg) | ![](fotos/inv-25-foto-verso.jpg) |

No meio do giro, com o mouse, e o verso de perto: `fotos/inv-30-recibo-arrastado.jpg`, `fotos/inv-31-cartao-verso-perto.jpg`. As coisas da mochila: `fotos/inv-40-coisa.jpg` a `inv-48-coisa.jpg`. Os demais papéis: `fotos/inv-6-*.jpg`.

Para refazer: `bevy/target/release/deploy-de-sexta-bevy fotos <pasta> inv- 92-papel` (a cena nova é `Shots::inventory` em `rust/src/game/tools.rs`).

## Testes rápidos

- `rust/`: `./test.sh` — 506 passam, 0 falham, 30 ignorados (os lentos); clippy `-D warnings` limpo.
- `bevy/`: `cargo test --release --workspace` — 62 + 516 passam, 0 falham; `cargo clippy --release --workspace --all-targets -- -D warnings` limpo.

Novos, em `rust/src/world/exam_tests.rs`: papel lido aparece no inventário e reabre; giro em degraus e limites (volta inteira, inclinação, aproximação); lado à vista e `V`; o verso libera a anotação (e as respostas não mudaram de lugar); o jogo não espera pelo inventário nem pelo exame; mouse escolhe, examina, arrasta e aperta os botões; o cursor anda pelas três fileiras. Em `gfx/`: toda palavra de todo objeto cabe nos dois lados e o verso é a silhueta da frente espelhada; todo item tem modelo, figurinha e frases; a fita da chave só se vê por trás; a folha mostra uma face de cada vez. O teste das camadas do Bevy (`layers_tests.rs`) agora passa por todas as fichas e todos os exames, frente e verso.

Testes existentes ajustados: `pack_tests` (o que põe na mão é o Espaço), `puzzles_tests` (o nome no cartão está na primeira linha do verso), `search_tests` e `layers_tests` (texto do aviso), `snapshot_tests` (campos novos da mochila, que não se salvam).

Não rodei a suíte lenta nem partidas inteiras.

## Pendências e limites

- **Não joguei à mão**: mouse, roda e arrasto foram conferidos por teste de regra e por foto, não numa janela. Vale um teste real do usuário, principalmente da roda do mouse e do arrasto.
- **Raylib**: compila, passa nos testes e as fotos em `raylib/` saem certas; a leitura da roda (`GetMouseWheelMove`) é nova e não foi experimentada numa janela.
- A folha, de perfil exato (90 e 270 graus), é desenhada como um fio; inclinada e bem de perto, as pontas podem passar da imagem (é o esperado ao aproximar).
- As costas de objetos que não são papel (quadro branco, aparelho da estante) são um verso plano pintado, e não um modelo com volume.
- Enquanto o cartão não é virado, o jogo já o conta como lido para o resto (pistas procuradas, lista do que falta no painel); só a anotação espera pelo verso. A frase da ficha avisa ("Falta ver o que escreveram do outro lado").
- O bot que joga sozinho não usa o inventário (não precisa: lê as pistas direto).

## Arquivos de território alheio ou comum tocados

Tudo aditivo e pequeno, salvo onde dito:

- `bevy/src/entrada.rs`: três campos novos em `Input` (`flip`, `wheel`, `spin`) e a leitura da roda do mouse.
- `rust/src/game/session.rs`: os mesmos campos em `Input`; `Esc` no exame volta ao inventário; o cursor é solto com o inventário aberto; o clique não vira "usar a mão".
- `rust/src/game/window.rs`, `rust/src/gfx/rl.rs`: os mesmos campos na raylib e `rl::wheel()`.
- `bevy/src/terceira.rs`: `V` (primeira pessoa) e `X` (recentrar) não valem com o inventário ou o exame abertos, porque ali são do item.
- `rust/src/world/phone_pages.rs` (**pode cruzar com o agente `celular`**): uma linha em `clue_card`, que passou a usar `has_read_whole`. `clue_entries` (a página Pistas) não foi tocada.
- `rust/src/world/office.rs`: o texto do aviso do começo da noite.
- `rust/src/world/puzzles.rs`: `read_clue`, `close_panel` e o ramo `Panel::Clue` de `tick_panel` (o papel recém-pego usa o exame).
- `rust/src/gfx/interface.rs`: o campo do que fica pintado, o exame desenhado antes do resto do HUD, `notice_ink` visível no módulo.
- `rust/src/gfx/renderer.rs`, `rust/src/high/render.rs`, `bevy/src/interface.rs`, `bevy/src/main.rs`, `bevy/nucleo/src/gfx/screens.rs`: **remoção** das fotos giratórias das coisas da mochila (alvos, câmeras, luzes e `paint_things`/`show_things`).
- `rust/src/game/tools.rs`: cena de fotos nova.
- `rust/README.md`: teclas e a seção da mochila.

Não toquei em `gfx/phone.rs`, `handset.rs` nem nos painéis.

## Junção com `terceira-pessoa` (celular novo, gestos e armários)

Juntado em duas vezes: `d0224a4` (celular e gestos) e `827b5c5` (armários). Conflitos em `bevy/src/entrada.rs`, `bevy/src/terceira.rs`, `rust/src/game/session.rs`, `rust/src/game/window.rs` e `rust/src/gfx/interface.rs`, resolvidos mantendo os dois lados.

- **Celular**: com o aparelho diante dos olhos, `E` é da tela dele e `Esc` volta; a tecla do inventário guarda o celular e abre a mochila, e aí `E` é dela. O celular pedido com a mochila aberta espera ela fechar. Testado em `exam_the_phone_and_the_inventory_do_not_fight_over_the_keys`.
- **Gesto de pegar**: em terceira pessoa o papel do cenário só abre a tela de exame quando a mão fecha nele; aberta, gira e guarda como as outras. Testado em `exam_a_paper_taken_from_the_floor_opens_after_the_hand_closes_on_it`. Em primeira pessoa não há gesto, e o papel abre no toque, como antes.
- **Aviso de `[E]`** (`shown_prompt`): é desenhado depois do ponto em que o HUD para quando a mochila ou o exame estão abertos; não fica nada por baixo das telas (conferido no código e nas fotos).
- **Texto do crachá**: o bilhete do Rafael passou a dizer "no arquivo ao lado das TVs", que é onde a agenda está agora. Os outros textos que apontam lugar (armário do RH, mesas do sul, estante, quadro branco, ao lado do quadro geral, em frente ao elevador) continuam certos. O aviso do começo da noite já dizia "mochila [B]".

**Achado, do território dos armários (não mexi):** em terceira pessoa, parado no lugar de ler o e-mail impresso (a primeira pista da noite) e olhando para ele, o aviso é `[E] Abrir a gaveta`: uma gaveta ganha do papel. O mesmo no lugar do recibo, que oferece `[E] Pegar mapa` (este pode ser anterior). Agenda e aviso do RH também dão "Abrir a gaveta", mas esses estão dentro de gavetas, é o esperado.

Testes depois da junção: `rust/` 531 passam; `bevy/` 65 + 541 passam; clippy limpo nos dois. Fotos de inventário e celular tiradas pelo mesmo executável em `juncao/`.
