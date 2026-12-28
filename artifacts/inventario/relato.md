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


## Consertos da 0.12.0 (o que o dono achou jogando)

Base: `terceira-pessoa` em `2586c61`. Fotos e números em `artifacts/inventario/consertos/`.

### Piscar preto (exame, aproximar e cursor no celular)

**Causa.** No Bevy, `interface::draw` recebia as figuras novas (`Pages::receive`) *antes* de as telas desenharem o quadro. A figura pintada num quadro só ia à placa no seguinte. Até o `a31f372` ("só refaz a interface e os vidros que mudaram") o trecho sem figura ficava com o que tinha antes, e o atraso não se via; desde ele, o trecho sem figura é escondido. Resultado: um quadro sem o item a cada degrau do giro e do zoom, e o aparelho inteiro sumindo um quadro a cada botão que o cursor acendia. O teste que havia desenhava e recebia na ordem certa, por isso não pegou. O `6de8e67` (pintar por trás) não tem culpa.

**Conserto.** As telas desenham e só então as figuras são recebidas (`Pages::note`, usada pelo jogo e pelos testes). Além disso, a figura que entra no lugar de outra do mesmo tamanho fica com a textura e o material da que saiu, e só os bytes mudam: girar e passar o cursor não criam textura nova. O cursor (a luva) já era um trecho próprio por cima; a tela do celular só é repintada quando um botão acende ou apaga.

**Números** (`DEPLOY_QUADROS=1 … fotos <pasta> pisca`, um quadro por mudança, 1280×720; `contagem.txt`):

| Cena | Quadros | Sem a figura antes | Depois |
| --- | --- | --- | --- |
| Item arrastado com o mouse | 40 | 40 | 0 |
| Roda do mouse | 12 | 9 | 0 |
| Cursor no inventário | 40 | 0 | 0 |
| Cursor no celular (3 telas) | 90 | 12 | 0 |

O teste novo `no_frame_goes_without_its_picture…` (Bevy) conta o mesmo sem placa de vídeo, também para a planta de papel e os painéis, e falha com a ordem antiga.

### Giro com o mouse

O ângulo acompanha o mouse sem degrau na conta (0,6 grau por ponto da janela, como no protótipo); só o desenho anda de cinco em cinco. O arrasto usa o movimento do mouse, e não a posição do cursor: continua com o cursor fora do item, sobre os botões ou parado na beirada da janela. A roda no Bevy agora junta toques de touchpad em dentes inteiros. Teste: `exam_a_long_drag_keeps_up_with_the_mouse_wherever_the_cursor_goes` (mais de duas voltas, os 72 lados, limite de inclinação, roda e `V` no meio do arrasto).

### Barulho

Saíram o som ao passar de frente para trás e o de cada passo de zoom. Ficou som em: abrir e fechar o exame, andar/escolher no inventário, botão negado e, uma vez só e baixo (−20 dB), quando aparece pela primeira vez um verso que tem alguma coisa escrita. Teste: `exam_turning_flipping_and_zooming_make_no_sound`.

### Botão no canto do celular

**Causa.** Não era a moldura. No retrô, a imagem do andar tem 240 linhas; a janela de 1080 conta 270 (4 pontos por ponto do bloco). O Bevy punha o aparelho pela imagem do andar (4,5 por ponto) e o mouse, o véu e os textos contavam pela janela (4 por ponto): quanto mais longe do canto de cima à esquerda, mais o botão desenhado se afastava do lugar clicável. Em 720p as duas contas coincidem, por isso as fotos não mostravam. A faixa escura do print era o véu, no lugar onde as regras achavam que o aparelho estava.

**Conserto.** O aparelho e a tela dele são postos pela forma da janela (`camera::Board`), a mesma do mouse. Em 1080p ele fica um pouco menor que antes (768 em vez de 864 pontos de largura), no lugar que o véu já reservava. Estar escondido, agachado ou andando não muda nada disso.

Testes: `handset_every_button_of_every_page_answers_at_its_middle_and_at_its_four_corners` (4 estados × 4 telas × meio e 4 cantos × 6 tamanhos de janela, e a folga de 2 pontos da moldura), `handset_the_arrow_in_the_corner_scrolls_for_who_is_hidden`, `exam_every_cell_and_button_answers_at_its_middle_and_at_its_four_corners` (inventário e exame) e, no Bevy, `the_phone_is_drawn_where_the_mouse_looks_for_its_buttons`.

### Conferido e não conferido

- Testes rápidos e clippy: `rust/` 542 passam; Bevy 72 + 551 passam; clippy `--all-targets -D warnings` limpo nos dois.
- Fotos olhadas: `piscar-antes.jpg` / `piscar-depois.jpg`, `celular-1080-antes.jpg` / `celular-1080-depois.jpg` (a de antes reproduz o print do dono).
- Não joguei à mão: o arrasto, a roda e o clique estão conferidos por teste e por foto quadro a quadro, não com um mouse de verdade.
- Fora do pedido, visto de passagem: `cargo fmt --check` acusa arquivos de outros agentes no Bevy; não reformatei.

## Tela de exame limpa e o giro que ficava parado

Base: `main` = `terceira-pessoa` em `6ec38c7`. Fotos em `artifacts/inventario/exame-limpo/` (`antes.jpg`, `depois.jpg`, `depois-com-fala-e-aviso.jpg`).

### O que ficou na tela

- **Exame**: saíram os quatro botões, o painel de rodapé e a divisória. O item ocupa a tela inteira (320×200 pontos do bloco, antes 304×164). No pé, sem painel: o nome (amarelo apagado) e a frase do lado à vista (cinza), em uma ou duas linhas, encostadas embaixo. No canto de cima, à direita, um `Esc` pequeno e cinza, que acende debaixo do cursor e guarda o item ao clique. A fala e os avisos passam no alto, logo abaixo do `Esc`, numa faixa escura só do tamanho do texto: nunca chegam à legenda do pé.
- **Teclas, sem aparecer**: `V` vira, `Z`/`X` ou a roda aproximam e afastam, setas giram, `E` ou `Esc` guardam. Com o mouse: arrastar gira (virar é arrastar até o verso), a roda aproxima, o `Esc` do canto fecha.
- **Inventário**: saiu o rodapé de teclas. Ficaram só os botões de verdade da ficha (`[E] Examinar`, `[Espaço] Na mão`, `[R] Largar`) e um `Esc` igual ao do exame, clicável, que fecha. Ele fica embaixo à direita, e não em cima: no alto está a ficha. A tela do baú não foi mexida.

### O giro que ficava parado

**Causa.** Não era o lugar do clique. O toque do mouse era guardado até o próximo passo das regras, que andam a 60 por segundo, e cada quadro apagava o do quadro anterior. Num quadro sem passo (o jogo desenhando a mais de 60), o clique sumia e o arrasto nem começava; num quadro com dois passos (abaixo de 60, ou um quadro mais longo), o segundo passo via o botão solto e o arrasto acabava. Como o ritmo oscila, parecia depender de onde se começava. A área dos botões antigos também engolia o clique, mas era a menor parte.

**Reprodução.** `exam_the_drag_turns_the_item_from_any_point_of_the_whole_screen`: 945 arrastos pela partida inteira, de uma grade de 9×7 pontos da janela inteira (beiradas, cantos, o pé, o `Esc`), em 5 tamanhos de janela, com o cursor parado antes ou chegando em movimento, três arrastos seguidos em cada ponto, a 144, 75, 60, 30 quadros por segundo e em ritmo irregular. Antes do conserto, 693 de 945 não giravam o que deviam (a 144 e a 30 por segundo, nenhum girava); depois, 0.

**Conserto.** O que acontece uma vez (clique, `V`, roda, quanto o mouse andou) se junta até um passo usar, e o que dura (botão no fundo, setas, posição) continua valendo para o segundo passo do mesmo quadro. O arrasto começa em qualquer ponto, inclusive em cima do `Esc`: ali só o clique parado (apertar e soltar sem andar) guarda.

Sobre os outros suspeitos: a conta do ângulo já era contínua, com degraus só no desenho; o primeiro quadro sem movimento não atrapalha; e a escala do celular não entra nesse caminho. Retrô e tela cheia não mudam a entrada do mouse (ela vem da janela e do movimento do mouse), por isso o teste varia tamanho de janela e ritmo, e não esses dois.

### Conferido

- `rust/`: 544 testes passam, clippy limpo. Bevy: 72 + 553 passam, clippy `--all-targets -D warnings` limpo.
- Fotos de antes e depois olhadas. Não joguei à mão.
