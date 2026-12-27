# Armários e gavetas que abrem, e fim dos avisos óbvios de [E]: relato

Branch `leonardoksn/armarios`, sobre `25eebf2`. Três commits: `895723f` (o trabalho), `64884bc` (ajuste de
posição) e o do relato com as fotos.

## Precisa de decisão da coordenação

1. **Texto de uma pista ficou desatualizado (território do `inventario`).** A agenda do Rafael
   (`Clue::Planner`) saiu de cima da mesa dos televisores e foi para a segunda gaveta de um arquivo novo,
   encostado nessa mesa. O crachá esquecido ainda diz "está tudo na minha agenda, **na mesa das TVs**"
   (`papers.rs`, texto de `Clue::Badge`). Não mexi no texto. Sugestão: "na gaveta ao lado das TVs". Se
   preferirem não mexer no texto, a alternativa é devolver a agenda para a mesa: uma linha em `clue_place`.
2. **Tabela de sons cresceu de 93 para 97** (`sounds.rs`, e a conta em `audio/mixer_tests.rs`). Se outro
   agente do lote acrescentar som, a junção conflita nesse ponto.
3. **A suíte lenta não foi rodada** (regra do lote). Movi uma pista que a rede exige para dentro de uma
   gaveta e mexi nos robôs; os testes rápidos que cobrem isso passam, mas as 48 noites são com vocês.

## O que mudou

### Parte A: avisos

`prompt()` continua igual, para as regras, os testes e os robôs. O que vai para a tela agora sai de
`shown_prompt()` (`player.rs`), usado pelos dois front-ends (`gfx/interface.rs` e `gfx/paper.rs`, uma linha
cada).

| Saiu da tela | Ficou |
|---|---|
| `[E] Abrir porta`, `[E] Fechar porta` | Porta trancada, depois de tentada: `Porta trancada à chave`, `[E] Destrancar porta`, `Trancada: só com crachá`, `[E] Passar o crachá provisório`, `Trancada: fechadura eletrônica`, `Barrada pelo outro lado`, `[E] Segure: destrancar com o crachá` |
| `[E] Abrir a gaveta` (a da chave, no jurídico) | `[E] Tirar a barra` |
| `[E] Abrir/Fechar a gaveta`, `[E] Abrir/Fechar o armário` (os novos) | `Armário emperrado`, `Armário emperrado: algo colorido na fresta`, `[E] Forçar com o pé de cabra` |
| `[E] Pegar <caneca, grampeador, fusível...>` | `Mochila cheia: <coisa>` |
| `[E] Pegar pilhas` | `[E] Parar` (ação demorada), `[E] Fazer um café`, `[E] Destrancar com o crachá` |
| `[E] Pegar <chave, crachá, planta>` | `[E] Sair (agachado, sem barulho)`, `[E] Esconder no armário`, `[E] Esconder/Entrar embaixo da mesa` |
| | `[E] Salvar a partida`, `Impressora`, `[E] Abrir o baú`, `[E] Usar leitor` |
| | Painéis (`[E] <verbo>`), papéis (`[E] Ler ...`), arma, crachá no bolso dele, disjuntores |

Decisões minhas, para rever se quiserem:
- **Esconder** ficou: é outra ação, e diz que aquele armário é de entrar, não de abrir.
- **Ler um papel** ficou: diz o que é o objeto. **Baú** ficou: é o único "abrir" que guarda coisas.
- `[Q] Bater a porta` não é de `prompt()` e não foi tocado.

**Cabeça do Leo** (`interest.rs`): não virava para porta destrancada (era filtrada de propósito). Agora vira
para a porta, o armário e a gaveta, mas só quando é neles que o `E` age naquele instante; de longe não, para
não ficar balançando num corredor ou entre as mesas. Item e papel continuam como eram. No escuro vale o
tato: a menos de 1 m, sem lanterna. Teste:
`cupboards_the_head_turns_to_the_door_the_drawer_and_the_item_at_hand_even_in_the_dark`.

### Parte B: armários e gavetas

Arquivo novo `rust/src/world/cupboards.rs`. São **87** móveis que abrem e fecham com `E`:

- **71 gavetas de mesa**: a de cima de cada mesa das ilhas e das duas mesas do RH.
- **6 arquivos de aço** (segunda gaveta de cima): 4 no RH, 1 no jurídico, 1 novo na TI. O da área dos
  armários de capacete continua de enfeite: saiu da lista sozinho por estar a menos de 2 m de um esconderijo.
- **10 armários baixos de madeira, novos**, de duas folhas: TI, jurídico, recepção, auditório, copa e salas 1
  a 5.

A gaveta da chave e os dois emperrados continuam em `locks.rs`, sem mudança.

O que guardam (70 dos 87 estão vazios ou só com folhas soltas):
- **Pistas movidas**: a agenda (`Planner`, exigida pela rede) no arquivo da TI; o aviso do RH (`Notice`, de
  enfeite) num arquivo do RH.
- Pilhas: um arquivo do RH, o armário do auditório, três gavetas de mesa.
- Fusível de reserva: armário da recepção.
- Canecas e grampeadores: seis gavetas de mesa, o arquivo do jurídico, o armário da copa e o da sala 3.

Nada que a partida exige foi escondido, fora a agenda.

Como funciona:
- **Sem lanterna**: `is_seen` trata `Target::Cupboard` como a porta, a até 1 m. **O que está dentro continua
  pedindo luz**, como qualquer item ou papel. Decidi manter: abrir no escuro já resolve o que foi pedido, e o
  lampejo continua mostrando o que há.
- **Barulho**: `cupboard_open_noise: 3.5` e `cupboard_shut_noise: 3.0` em `SliceTuning` (porta: 4,5; passo
  andando: 2,2). O Daniel ouve a 2,5 m e não ouve a 6 m.
- **Sons gerados aqui**: `drawer_open`, `drawer_shut`, `cupboard_open`, `cupboard_shut`, em
  `rust/sounds/generate.py`.
- **Movimento**: 0,2 s em três poses. Na terceira pessoa a mão vai até lá antes (0,5 s, o gesto de gaveta que
  já existia).
- **Esconder x abrir**: nenhum móvel que abre fica a menos de 2 m de um esconderijo fechado ou de um armário
  emperrado (teste). **Agachado, a gaveta da mesa não responde**: ali o `E` é para entrar embaixo dela.
- **Aberto, o que ele guarda vem antes**: o `E` pega o item ou lê o papel; vazio, fecha.
- **Móveis lado a lado** (os 4 arquivos do RH): vale o que está à frente do corpo, como já era com portas.
- **Salvamento**: dois campos novos, listas, com padrão vazio; salvamentos antigos carregam.
- **Robôs**: `Errand::Read` de um papel guardado vai primeiro ao móvel e abre. O robô que sabe e o robô
  perdido fazem o mesmo (`open_for` em `robot.rs`).

### Desempenho

Gaveta fechada não custa nada no desenho: é a do próprio móvel. Só as 20 folhas dos armários baixos e as
gavetas abertas viram peça móvel.

Regras por quadro (`lock_parts` + `target` + `interest`, medido em release):

| | µs por quadro | peças móveis |
|---|---|---|
| Sem os armários (como era) | 13,5 | 33 |
| Todos fechados | 18,5 | 53 |
| Os 87 abertos | 26,6 | 175 |

Tempo de quadro no Bevy, `medir parado`, alternando o binário de `terceira-pessoa` (`b100433`) e o meu.
**A máquina estava com carga 17 (os outros agentes compilando), então isto só serve para dizer que não
piorou de forma visível**: o mesmo binário antigo variou de 22,8 a 51,6 ms entre rodadas.

| Rodada | Antes (mediana) | Depois (mediana) |
|---|---|---|
| 1 | 43,7 ms | 31,8 ms |
| 2 | 34,3 ms | 31,9 ms |
| 3 | 29,1 ms | 26,2 ms |

Vale medir de novo com a máquina livre.

## Fotos

Em `fotos/` (Bevy, a câmera do jogo) e `fotos-raylib/` (as mesmas cenas, pelos olhos, de perto). Olhei todas.

| Cena | Arquivos |
|---|---|
| RH, arquivos | `z-arm-rh-fechado`, `z-arm-rh-aberto` |
| Jurídico, arquivo e armário baixo | `z-arm-juridico-fechado`, `z-arm-juridico-aberto` |
| Recepção, armário baixo | `z-arm-recepcao-fechado`, `z-arm-recepcao-aberto` |
| Mesas | `z-arm-mesas-fechado`, `z-arm-mesas-aberto` |
| Gaveta com pista (a agenda) | `z-arm-gaveta-com-pista` |
| Gaveta vazia | `z-arm-gaveta-vazia` |
| Outras | `z-arm-gaveta-com-folhas`, `z-arm-gaveta-com-grampeador`, `z-arm-armario-com-fusivel`, `z-arm-no-escuro` |
| Tela sem aviso | `z-arm-sem-aviso-porta`, `z-arm-sem-aviso-gaveta`, `z-arm-sem-aviso-pegar` |
| Aviso que ficou | `z-arm-aviso-trancada` ("Porta trancada à chave") |

As `-mao` são do Bevy com a mão no móvel, quando a câmera chega perto.

Antes/depois: as fotos `-fechado` de arquivos e mesas são como o andar já era; os armários baixos são novos.

**O que as fotos mostram de ruim:** no Bevy, dentro das salas, a câmera fica a uns 6 m e o corpo do Leo
tapa a gaveta. Dá para ver que abriu, mas mal se vê o que há dentro; quem avisa é a cabeça dele e o `E`,
que pega o que estiver lá. De perto só nas fotos da raylib. A câmera não é do meu território: fica como
pendência.

Na `z-arm-no-escuro` aparece `[E] Ler o aviso` com a lanterna apagada: a lâmpada do RH dá luz bastante
naquele ponto. É a regra de luz que já existia.

## Testes rápidos

- `rust/`: `./test.sh` passa: 506 testes, 31 ignorados, clippy `-D warnings` limpo.
- `bevy/`: `cargo test --release --workspace` passa: 62 + 516. Clippy limpo.
- Novos, em `cupboards_tests.rs` (11): todos os 87 abrem e fecham nas duas câmeras; abrem no escuro e o de
  dentro pede luz; dão o que guardam uma vez só; barulho; agachado; tela sem aviso; cabeça; salvamento; robô
  abre para ler; móveis novos fora de portas e de paredes. Um ignorado, que é a medição acima.
- Testes antigos que ajustei, todos pelo mesmo motivo (pilha ou papel dentro de gaveta fechada):
  `encaixe_tests`, `light_tests`, `through_wall_tests`, `search_tests` (só a mensagem), `snapshot_tests`,
  `mixer_tests`.

## Pendências

- O texto do crachá (item 1 lá em cima).
- Suíte lenta e medição de quadro com a máquina livre.
- Câmera do Bevy longe demais para ver dentro das gavetas.
- Os balcões da cozinha e do café e o armário de parede da copa continuam de enfeite.
- `docs/audios.md` não lista os quatro sons novos.

## Arquivos fora do território pedido

Todos com mudança pequena:
- `world/papers.rs`: duas linhas em `clue_place` (onde ficam `Planner` e `Notice`). Nenhum texto.
- `world/paper_map.rs`: uma linha em `has_something_in`, para o Leo não dizer "nada aqui" numa sala com
  pilhas, fusível ou papel ainda numa gaveta fechada.
- `gfx/interface.rs`, `gfx/paper.rs`: `prompt()` trocado por `shown_prompt()`.
- `gfx/renderer.rs`, `bevy/nucleo/src/vitrine.rs`: as três peças novas (gaveta de mesa, folha, folha de papel).
- `world/assist.rs`, `interest.rs`, `acts.rs`, `obstruction.rs`, `errands.rs`, `office.rs`, `plan.rs`,
  `pieces.rs` (a gaveta que a mesa já mostrava aberta passou da de cima para a do meio).
- `rules/save.rs`, `world/snapshot.rs`, `rules/tuning.rs`, `world/sounds.rs`, `audio/mixer_tests.rs`.
- `game/tools.rs`: as cenas `z-arm-*`.

Não toquei em `gfx/phone.rs`, `handset.rs`, `pack.rs`, `gfx/sheets.rs` nem nos painéis.
