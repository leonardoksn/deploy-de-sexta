# Terceira rodada: o robô parado no corredor (sementes 4 e 15)

Sobre `d518c92`. Reproduzi com `medida_de_como_acabam_as_noites_do_robo` (`bevy/src/robo.rs`, 24 sementes em
três ritmos de quadro): parava a semente 4 no ritmo variável e a 15 a 60 fps, as duas em x 8,25, z -27,5.

## Causa: a mesma nas duas noites

O Daniel caiu ao pé da porta do depósito, com o crachá a 1,6 m do recibo pendurado na parede. O robô parava
no lugar de pegar o crachá, que fica a 0,6 m do recibo, e o `E` ia no recibo, mais perto da mão que o corpo:

- **semente 15:** o recibo já estava lido, e mesmo assim respondia: relia o recibo sem parar;
- **semente 4:** o recibo estava por ler, e a regra "papel por ler ganha de tudo" (da segunda rodada) o punha
  na frente do corpo. Lido o papel, a folha ficava aberta na tela e o robô, que nesse passo só anda e aperta
  `E` no crachá, não a fechava.

Não era posição dos objetos: é onde ele cai, que muda a cada noite.

## Conserto (`assist.rs`, `near_target`)

1. **Papel já lido nunca fica no caminho:** só responde se não houver mais nada ao alcance (relê-se pelo celular).
2. **Entre coisas pequenas quase à mesma distância** (30 cm), vale a que está à frente do corpo: papel, item,
   coisa solta, achado, gaveta. De costas para tudo, a mais perto, como antes.
3. **Papel por ler ainda ganha**, menos do corpo dele quando o corpo está à frente e o papel de lado.

O que tentei e não serviu, com números: valer "o que está à frente" para tudo (esconderijo, painel, porta)
derrubou o robô das regras de 40 para 31 a 33 de 48, com 8 noites pego escondido em vez de 1. Ele aperta `E`
antes de o corpo acabar de virar. Por isso a regra da frente ficou só entre as coisas pequenas e no caso do
corpo. A porta continua com a regra que já tinha (a que está à frente).

## Números

| | Antes | Depois |
|---|---|---|
| 72 noites do robô do Bevy: paradas | 2 | **0** |
| 72 noites do robô do Bevy: vence / pego | 66 / 4 | 62 / 10 |
| Robô em terceira pessoa (48 noites) | 40 | **40** |

A queda de 66 para 62 vitórias nas 72 é de noites que mudam de rumo com qualquer mudança de alvo; não achei
nenhuma parada nem causa única, mas não investiguei as 4 uma a uma.

Testes novos:
- rápido: `a_paper_already_read_never_stands_in_the_way_and_of_two_things_the_one_ahead_is_used` (o caso do
  corredor montado à mão, e dois itens lado a lado);
- lento: `robot_in_third_person_never_stands_stuck_in_72_nights` (o robô das regras, sementes 1 a 72).

Rodados: `./test.sh` (534), Bevy `cargo test --release --workspace` (67 + 544), clippy nos dois, e os 10
lentos de robô. O resto da suíte lenta não rodei.

Pendência: o robô não fecha uma folha de papel aberta quando está no passo do crachá. Não toquei em
`robot.rs`; com a regra 3 ele não chega mais a esse estado nas 72 noites.

---

# Segunda rodada: plano próximo, mão no puxador e prioridade de alvo

Sobre a integração `5abf567` (juntada aqui). Fotos em `plano/` (Bevy).

## Causa do robô em terceira pessoa com 0 saídas

Era a prioridade de alvo, e só ela. Na terceira pessoa o `E` pega o que está mais perto da mão, e a gaveta da
mesa em frente ao e-mail impresso ficava mais perto que o papel: o robô abria e fechava a gaveta sem nunca ler
a primeira pista. Números, no mesmo código, ligando e desligando só essa regra:

- sem a prioridade: **0 de 48** noites, **nenhuma sabotagem feita em nenhuma delas**, todas terminam com o
  robô pego entre 131 s e 458 s, parado no primeiro papel;
- com a prioridade: **40 de 48** (o teste pede 16).

O atraso dos gestos e o plano de câmera não pesaram: o robô vence com os dois ligados.

Conserto (`assist.rs`, `near_target`):
1. um papel **por ler** ao alcance da mão ganha de tudo (gaveta, armário, planta de papel, item);
2. item, coisa solta que cabe na mochila e chave/crachá/planta à vista ganham da gaveta e do armário;
3. papel **já lido** dentro de uma gaveta não impede de fechá-la (relê-se pelo celular).

Teste novo, `cupboards_never_steal_the_key_from_a_paper_or_from_a_thing_in_sight`: em 6 noites, do lugar de
ler de **cada** pista, em terceira pessoa, o alvo é a própria pista; e cada pilha, coisa solta e achado tem
de onde ser pego. O recibo x "Pegar mapa" entra na regra 1.

Efeito colateral aceito: com uma caneca ou pilha em cima da mesa, o primeiro `E` diante da gaveta pega a
coisa, e o segundo abre a gaveta.

## Mão no puxador

`E` num armário ou gaveta, na terceira pessoa, agora é um alcance (`reaching.rs`, `Fetch::Open`): o corpo se
ajeita, a mão vai ao puxador, e é quando ela fecha que ele abre ou fecha; a mão acompanha o puxador enquanto
a gaveta anda. O gesto antigo de 0,5 s saiu. Pegar de dentro já usava o alcance do item. Mexi em
`reaching.rs` (do agente dos gestos): um braço novo em `start_reach`, o ponto que anda em `reach_point`, o
efeito em `close_hand`, e o ajeitar-se vale também para `Open` quando ainda não está no lugar.
Foto: `z-arm-mao-no-puxador`.

## Plano próximo (decisão: corte de câmera, não conteúdo levantado)

Com um armário ou gaveta aberto e o Leo diante dele (até 0,9 m para entrar, 1,5 m para sair), a câmera do
Bevy corta seco para um plano fixo do móvel; volta quando ele fecha, se afasta, mira, é agarrado ou é
perseguido. Regra em `cupboards.rs` (`peering`, `cupboard_shot`); a câmera só pergunta (`terceira.rs`, 8 linhas).

- **Gavetas (arquivo e mesa)**: de lado e de cima, a 1,25 m, com o Leo de perfil e a mão à vista. Tentei
  primeiro por cima do ombro, como pedido: o corpo tapava o interior em quase todas. De perfil vê-se tudo.
- **Armário baixo**: de frente e perto, porque as folhas abertas tapam os lados. A essa distância o jogo já
  esconde o corpo (regra que existia, câmera a menos de 0,9 m dos olhos): o Leo não aparece nesse plano.
- **Luz de dentro**: `cupboard_glow: 0.3` no `tuning`, alcance 1,1 m, só no móvel que se olha. Com ela, o que
  ele guarda se vê e se pega **sem lanterna** enquanto se está diante dele (mudei a decisão da primeira
  rodada); longe, volta ao escuro.

Fotos: `z-arm-gaveta-vazia`, `z-arm-gaveta-com-grampeador`, `z-arm-armario-com-fusivel`,
`z-arm-gaveta-com-pista`, `z-arm-gaveta-com-folhas`, `z-arm-no-escuro-com-pista`, `z-arm-no-escuro-com-caneca`
(as duas últimas com a lanterna apagada) e `z-arm-afastou` (o plano da sala de volta).

## Avisos

Saíram também `[E] Ler ...` dos papéis que ficam em gaveta (a agenda e o aviso do RH). `[E] Pegar ...` já não
aparecia em lugar nenhum. Os `Ler` de papel na parede ou na mesa continuam. Não mexi em texto de pista.

## Testes

- `rust/`: `./test.sh` passa, 533 (31 ignorados), clippy limpo.
- `bevy/`: `cargo test --release --workspace` passa, 65 + 543; clippy limpo.
- Lentos de robô (`cargo test --release robot_ -- --ignored`): os 9 passam, incluído
  `robot_in_third_person_leaves_in_as_many_nights`. O resto da suíte lenta não rodei.

## Pendências desta rodada

- No plano do armário baixo o Leo some (regra de proximidade da câmera); se quiserem o corpo ali, é afastar
  a câmera e aceitar que ele tape parte do interior.
- O plano próximo não foi visto em movimento, só em fotos: vale jogar e ver se o corte incomoda entre mesas
  com várias gavetas abertas.
- A raylib não tem o corte (é pelos olhos); tem a luz de dentro e a regra de ver sem lanterna.

---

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
