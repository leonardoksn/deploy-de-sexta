# Dúvidas de gosto: ato 1, o caminho

O pedido era um commit separado por escolha. As três partes já estavam escritas juntas quando ele chegou, então estas escolhas **não** saem com um `git revert`: cada uma diz onde se muda.

| Dúvida | O que escolhi | Commit | Onde se muda |
| --- | --- | --- | --- |
| Quem fecha a porta da barra: um `E`, ou o personagem sozinho? | Sozinho, ao passar dela (1,8 s sem controle). Assim não é preciso avisar tecla nenhuma, e ninguém desce sem fechar. | `d46b827` | `tick_barred_door`, em `world/descent.rs` |
| Ritmo das pancadas | A primeira a 2,7 s; depois 2,0, 2,8, 4,0, 5,6, 7,6 e 10 s, cada uma mais fraca | `d46b827` | `BLOW_GAPS` |
| Pressa na escada | Não se corre, e o passo cai a 70% | `d46b827` | `STAIR_PACE` |
| Câmeras da descida | Uma parada por trecho, que só gira | `d46b827` | `descent_shot` |
| O pano do mercado | Levanta aos trancos em 3,6 s e fica 2,2 s de pé. Forma lisa, com algo pequeno demais no lugar da cabeça | `d46b827` | `Mesh::cloth`, `CLOTH_*` |
| Cartaz do uniforme | Só desenho, sem letreiro: um teste proíbe texto no cenário | `d46b827` | `uniform_poster` |
| O corte para o monstro | Ele é virado para a lente e a cena tem luz própria, para o corpo se ver inteiro | `d46b827` | `shot_of_him`, em `world/scenes.rs` |
| Recepção que apaga | 1,4 s depois da trava, uma fileira a cada 0,9 s; não volta a acender | `d46b827` | `BEFORE_ROWS`, `ROW_SECONDS` |
| Linha da tela de título | "Sexta, 21:47. O Koeche Retail parou." | `d46b827` | `gfx/screens.rs` |
| Segunda fala do jogo | "O sistema parou. Eu conserto e vou embora." Ficou murmurada: a gravação antiga falava em rollback e saiu | `d46b827` | `roteiro.json` |
| Tempo do segundo enigma | Quem procura leva uns 30 s, e o roteiro sugere de 1 a 2 min. O robô sabe o que procura; gente deve levar mais | `aaa321f` | `MachineTuning`, em `tuning.rs` |

## Do conserto dos enigmas

Uma parte por commit: a coluna "Commit" sai inteira com um `git revert`.

| Dúvida | O que escolhi | Commit | Onde se muda |
| --- | --- | --- | --- |
| A foto junto das gavetas deixa o primeiro enigma fácil demais? | Fica à vista, com o mês e o ano legíveis. Quem não a viu não a tem | `2bfabb1` | `PHOTO`, em `gfx/discs_screen.rs` |
| Os três momentos escritos na máquina o tempo todo | Sim, numa tira do papel, e só para quem já o leu | `539b10a` | `PAPER`, em `gfx/machine_screen.rs` |
| O pendrive com três segmentos que acendem | Não fiz: as três faixas da tela já dizem isso, e repetir pareceria um contador | `6817e9f` | `draw_machine` |
| Três faixas claras são um contador? | Achei que não: não há número nem lugar vazio marcado; é o próprio texto que fica legível | `6817e9f` | `kept_rows`, em `world/machine.rs` |
| Falas das respostas ("Um pedaço. Faltam os outros dois momentos.", "Nada. Não foi nesse momento.") | Curtas, cada uma uma vez por partida; depois só a imagem e o som respondem | `6817e9f` | `roteiro.json`, "Máquina velha" |
| Som do pedaço gravado | Um baque, seis batidas secas e um fecho. Gerado aqui; ninguém ouviu | `6817e9f` | `machine_copy`, em `sounds/generate.py` |
| Onde a foto está dito com todas as letras ("No estoque de informática, lá em cima") | Sim: sem isso achá-la dependia de sorte. Nenhum texto diz qual disco | `5422dd0` | `roteiro.json`, "Lendo" e "Máquina velha" |
| Folha de aço nas portas com leitor, e a luz do visor branca e morna | Sim: nem verde nem vermelha, para não ser lida como aberta ou trancada | `901d0f4` | `steel_leaf` e `reader_light` |

## Da investigação, parte 1: as cenas de exame

| Dúvida | O que escolhi | Onde se muda |
| --- | --- | --- |
| O que `E` faz diante da saída no começo | Mostra as marcas de mão. Com o crachá 2 no bolso, é sempre o leitor | `comes_first`, em `world/assist.rs` |
| Legenda da mão ("Olhar de perto") | Só depois de quem joga já estar diante do ponto, como nas gavetas e nos papéis. Nada pisca nem brilha | `prompt`, em `world/player.rs` |
| Como o estoque chama a atenção sem ninguém dizer | A porta da galeria fica aberta, e as pegadas compridas saem dela para o corredor | `STOCK_PATH`, em `world/evidence.rs` |
| Cor das pegadas | Poeira clara, e não sangue: saíram de um lugar empoeirado | `FOOT` |
| O corpo | Sentado, cabeça baixa, só cabelo à vista; nenhuma ferida nem poça. A câmera fica de lado e não chega perto do rosto | `on_duty` |
| Arrastar o armário | 3,2 s, com o som da barra que já existia | `act_seconds`, em `world/acts.rs` |

## Da investigação, parte 2: o caderno

| Dúvida | O que escolhi | Onde se muda |
| --- | --- | --- |
| Onde fica o caderno | Na bolsa, à frente dos papéis, sem tecla própria | `paper_items`, em `world/exam.rs` |
| Avisar quando uma linha entra | Não. A fala já disse; quem quiser confere | `jot`, em `world/notebook.rs` |
| Número da página no pé | Sim, só ele, sem "de quantas" | `page_of`, em `gfx/exam_screen.rs` |
| A planta circula o painel já visto | Sim: foi quem joga que o achou | `plan_notes`, em `world/paper_map.rs` |
| Luz de emergência no corredor, diante do estoque | Sim, fraca e fria. Sem ela o vão não se via | `computer_stock`, em `world/furniture/upstairs.rs` |

## Da investigação, parte 3: os enigmas

| Dúvida | O que escolhi | Onde se muda |
| --- | --- | --- |
| Rede: o cabo errado cai sozinho? | Não: fica na porta, apagado, até quem joga tirar | `press_cables`, em `rules/puzzle.rs` |
| Rede: cor da luz da porta | O mesmo verde das luzinhas do rack, firme | `port_lamp`, em `gfx/objects.rs` |
| Energia: onde fica o papel | Preso embaixo da plaquinha com o número, e não na folha da porta, que se abre: número e hora se leem juntos | `door_sheet`, em `world/evidence.rs` |
| Energia: o corte não diz qual sala é | Deixei assim: vê-se uma sala acender, e quem subiu a alavanca sabe qual queria. Se confundir, a câmera pode começar na plaquinha | `cut_to_the_room`, em `world/panel_hand.rs` |
| Energia: a sala começa escura no corte | 0,3 s no escuro, 0,7 s acesa | `ROOM_LIT_AT`, em `world/panel_hand.rs` |
| Crachá: o som da recusa | O mesmo toque dos outros painéis, baixo, que não passa da sala | `REFUSED_DB`, em `world/puzzles.rs` |
| Crachá: a escala entra inteira no anotado | Sim, com as cinco linhas. Só a da recepção diria de quem é a data | `clue_jotting`, em `world/papers.rs` |
| Disco: a data da entrega ao lado da foto, nas gavetas | Sim, para quem já olhou a caixa; a conta continua com quem joga | `NOTE`, em `gfx/discs_screen.rs` |
| Disco: por que o calendário não mostra o ano | O clarão do flash bate no alto da folha | `first_day`, em `gfx/sheets.rs` |
| Disco: a tela treme até ter o disco certo | Tremor de 1,6 ponto, sem apagar nem acender | `cell_of`, em `world/machine.rs` |
| Empacar: painel aberto e monstro no andar | A conta para, e não zera | `tick_stuck`, em `world/stuck.rs` |
| Empacar: com uma linha só do assunto | Alterna com a do roteiro para quem não tem nenhuma; na saída, repete | `read_over`, em `world/stuck.rs` |
