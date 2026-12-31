# Combate do ato 1

O branch é `leonardoksn/ato1-combate`, já com a `terceira-pessoa` (`a482b11`) e com os modelos dos branches `leonardoksn/arma` e `leonardoksn/arma-atlas`.

## Primeiro: ficou bem mais fácil para o robô

Com o monstro em ondas, o robô que sabe o caminho vence **46 de 48** noites; antes, 23. O perdido vence **43 de 48**; antes, 19.
Não mexi em nada por isso: o dono decide jogando, e pode pedir parte da pressão de volta. Os números que mais pesam estão em
`WaveTuning` (`rust/src/rules/tuning.rs`): quanto dura cada visita e a trégua.

## O que fiz

- **Armas.** O pé de cabra bate de perto e empurra o monstro por 1 s. O revólver tem seis câmaras, é achado com quatro balas, e
  há três caixas de 4: 16 tiros ao todo. Quatro acertos seguidos põem o monstro de joelhos por 6 s. Nada o mata.
  - Os dois são itens da mochila e ocupam uma vaga cada. Os cartuchos vão com o revólver, sem gastar vaga; antes dele, cada caixa
    gasta uma. O pendrive fica nos bolsos, com as chaves.
  - Recarrega-se bala a bala: 1,8 s para quatro, 2,4 s para seis. Quantas restam só se vê no exame, com o tambor aberto.
  - O pé de cabra e o revólver aparecem na mão. Com a lanterna acesa, que ocupa a direita, passam para a esquerda:
    [no escuro](fotos/71-pe-de-cabra-no-escuro.png), [na luz](fotos/71-pe-de-cabra-na-luz.png).
  - O revólver é o do serviço de modelos, pedido pelo dono: [no exame](fotos/71-exame-da-arma.png). O de código ficou no repositório.
  - Mirando com a lanterna acesa, a luz nasce à frente da mão, e o punho não estoura mais.
- **O monstro vem em ondas.** Ele não ronda mais a noite toda: vem em cinco momentos marcados ou por um barulho alto, cada vez
  acaba, ele vai embora de verdade, e há 3 min e meio de trégua. Não chega mais por tempo. A tabela dos barulhos está em
  `rust/README.md`, "As vezes em que ele vem".
  - **Medo sem ninguém:** passos no teto depois da rede; passos atrás da porta corta-fogo na primeira subida; passos que chegam
    perto e desistem na trégua; e, no meio dela, a última porta que quem joga fechou aparece aberta, se estava longe.
  - **O vislumbre**, quando a chave da escada for pega, dura uns 4 s. Nas salas 21 e 24 a forma passa atrás do vidro:
    [foto](fotos/67-vislumbre-24-2.png). Nas 22 e 23 a câmera fixa olha para o outro lado, e a sombra dele atravessa a sala até a
    parede que ela mostra: [na 22](fotos/67-vislumbre-22-0.png), [na 23](fotos/67-vislumbre-23-1.png). A câmera não muda.
    **Ninguém o chama ainda:** o caminho deve chamar `Office::begin_glimpse(sala)`, com `Z_ROOM_2` a `Z_ROOM_5`.
- **Portas.** O Glitch Man abre a porta destrancada, devagar e com barulho; o Data Daemon pequeno não abre nenhuma. Nenhum dos
  dois atravessa mais uma porta fechada.
- **Glitch Man.** São seis, com o corpo definitivo: 1,6 m/s, dois golpes ou um tiro. A tela fica
  [apagada](fotos/65-glitch-parado.png) em quem está parado e acesa em quem acordou:
  [no corredor](fotos/65-glitch-corredor.png), [andando](fotos/65-glitch-anda.png), [batendo](fotos/65-glitch-golpe.png).
  Nada pisca. O corpo de pano saiu do jogo.
  Depois do primeiro filme, acertei cinco coisas: a tela [clareia no aviso](fotos/65-glitch-aviso.png), com som próprio; a garra
  chega no tempo do corpo novo; o vermelho do dano espera 0,2 s; ele [cai para o lado](fotos/65-glitch-caido.png), e o contorno
  dele continua à vista; e não vai embora com quem joga à vista ou perto. Parado, antes de acordar, ele quase some, de propósito.
- **Câmera.** `V` alterna entre a câmera de sempre e a de ombro. A de ombro fica atrás e à direita, e chega perto sem entrar na
  parede. Uma ameaça não troca nem gira mais a câmera. Com a planta aberta, `V` é só dela.
- **A câmera na fuga, pedida pelo dono.** Três consertos:
  - **O rumo não vira no corte.** O andar já guardava a direção, mas só enquanto as mesmas teclas ficavam apertadas; trocar de
    tecla passava a valer pela tela nova. Agora, depois de um corte, a tela nova só vale quando se soltam todas.
  - **O plano da sala fica enquanto vê quem foge.** Só corta depois de 0,4 s sem o ver, ou a mais de 14 m da lente. Correndo 50 m
    na área de venda, os cortes caem de 6 para 2.
  - **A escada tem um plano por subida.** Cada uma tinha 5 e ficou com 2: um no canto da porta de baixo e um alto, que acompanha
    os dois lances: [foto](fotos/escada-nova.png).
- **Data Daemon pequeno.** São dois. Saem da máquina velha [depois da fala, um de cada vez](fotos/69-dois-saem.png), e não batem.
  O que vê quem joga para e [aponta](fotos/65-data-daemon.png). A seta trava em 1,5 s, e aí o monstro passa a saber onde quem joga está, mesmo num esconderijo. Acaba com
  um golpe, um tiro, ou quando algo corta a vista dele. O corpo ainda é provisório.
- **O monstro cresce.** O perigo sobe em três passos: com a energia ele vê mais longe; com o crachá 2 corre a 4,0 m/s e a
  garra desce duas vezes; com o primeiro pendrive corre a 4,2 m/s, aguenta seis tiros e arromba portas. A porta que cai não
  existe mais.
- **O corpo só tem duas formas** e não acompanha o perigo. A troca é no corte do primeiro pendrive.

As regras estão em `rust/README.md`, nas seções "As armas", "As criaturas menores" e "Ele cresce".

## O corpo e o perigo

- `Villain::grown` é o perigo, de 1 a 4. `Villain::body` é a forma, 1 ou 2. Uma não depende da outra.
- **A forma 2 está ligada.** Ela entra no começo do corte, e o corpo novo toma o lugar do outro a 1,2 s, dentro do casulo:
  [antes](fotos/69-corte-0.png), [o casulo](fotos/69-corte-3.png), [o rasgo](fotos/69-corte-4.png), [depois](fotos/69-corte-6.png).
  A câmera o vê de três quartos, e ele cabe com o braço erguido. A luz bate no peito e na cabeça; o rosto ainda fica meio na sombra.
- **O guincho do corte quase não soava:** o mesmo som era pedido três vezes, e só o último, longe, tocava. Agora ele é o mais alto
  da cena, e a chamada da máquina, antes dele, baixou 15 dB.
- **O tamanho da forma 2 conta na regra** (`FORMS`, em `tuning.rs`): o tiro acerta até 2,75 m de altura, e não mais 2,05 m; a
  varredura alcança 0,64 m mais longe, como a animação. A varredura é rara numa perseguição, e a fuga quase não mudou.
- **A segunda garra** conta, 0,43 s depois da primeira, e ele se vira antes dela. Um teste prova que ela acerta quem saiu só de
  lado e erra quem saiu do alcance. Os arquivos novos não têm mais uma animação dela: o braço volta para cima e desce de novo.
- **O corte é o da cena do caminho** (`scenes.rs`), depois de o texto se ler e as portas se soltarem. Tirei o meu.
- **Sons só dela:** cascos secos, de dois estalos, no lugar dos passos e o guincho mais grave (de 1406 para 782 Hz no meio do espectro). Foram gerados
  em código, sem nada de fora. A primeira forma continua com os sons dela.
- Nas portas, ele se dobra sozinho com as animações da forma 2: [foto](fotos/70-vao-08.png).

## O que medi

Fuga dos robôs, em 189 perseguições por linha. O piso é 55%, e o erro da medida é de uns 4 pontos.

| Etapa | esconder-se | só correr | bater portas |
| --- | --- | --- | --- |
| 1 | 59% | 59% | 59% |
| 3 | 57% | 56% | 57% |
| 4 | 57% | 58% | 57% |

**Com os dois pequenos.** No pior caso, montado, os dois já apontam a 3 m quando a perseguição começa, na etapa 4:

| Em 1.134 perseguições | escapa |
| --- | --- |
| sem os dois | 56,5% |
| com os dois | 54,1% |

- A queda é pequena, mas aparece nas seis comparações. Ela vem do aviso ao monstro: com a seta muda, o resultado é igual ao de não ter os dois.
- **Atrasar o aviso em 1 s não ajudou,** e por isso não ficou. Dar mais fôlego depois do pendrive também não (52 a 55%).
- Estas medidas são de antes dos consertos de câmera, que não mexem em regra. Os robôs não usam câmera.

- A etapa 2 não aparece porque, na perseguição, os números dela são os da 1. Ela só muda a vista: 3,75 m no escuro, 7,5 m
  com a energia. O jogo já fazia isso.
- Criaturas: doze noites, seis travessias. No Mostruário e no arquivo morto, os robôs não perderam vida.

**O ritmo**, em 12 noites de cada robô. A noite do robô dura de 13 a 18 min, e a do roteiro, 57: as visitas marcadas são as mesmas,
então a porcentagem do robô fica acima da de uma pessoa. O que se compara são os segundos.

| Média por noite | antes, quem sabe | ondas, quem sabe | antes, perdido | ondas, perdido |
| --- | --- | --- | --- | --- |
| Em cena | 91% | 437 s (55%) | 89% | 452 s (49%) |
| Aparições | 1, sem fim | 3,0, de 146 s | 1, sem fim | 3,1, de 146 s |
| Maior trecho sem perseguição | 495 s | 684 s | 641 s | 668 s |
| Maior trecho sem ele no andar | 60 s | 158 s | 105 s | 190 s |
| Em perseguição | 3% | 1% | 4% | 1% |
| Vitórias em 12 | 8 | 11 | 6 | 11 |

- O robô vai de um objetivo ao outro sem parar, então os momentos marcados cortam a trégua antes dos 3 min e meio.

**A suíte completa**, no `7517be5`, passou inteira:

| Parte | Resultado |
| --- | --- |
| clippy | limpo |
| regras, testes rápidos | 732 passaram, 0 falhas |
| partidas simuladas | 38 passaram, 0 falhas |
| perdido contra quem sabe | 1 passou, 0 falhas (43 contra 46 vitórias em 48) |
| Bevy | 101 passaram, 0 falhas |

Correndo com a luz acesa, ele pega o robô nas 48 noites de 48; o limite é 24. A tabela de fuga por etapa se repetiu igual.

## O que não fiz

- **No mercado ele não arromba portas.** As de vaivém, de correr e de vidro não têm queda.
- Nada do ato 2.

## O que a junção mudou

- A máquina velha agora dá o primeiro pendrive, então a etapa 4 do perigo acontece numa partida de verdade.
- Havia dois cortes e dois apagões da recepção, o meu e o do caminho. Ficaram os do caminho. Nos deles, pus a troca de forma,
  as luzes firmes antes do apagão e o som de cada fileira.

## Testes que mudaram de sentido

Todos porque afirmavam a chegada por tempo ou pela rede. O coordenador aprovou os cinco primeiros antes; os três últimos apareceram ao rodar.

1. `floor_tests`: ele não vem em 300 s, com a rede de volta. Antes vinha em 19 s.
2. `night_tests`: saíram os dois do lugar entre os racks, que não existe mais.
3. `puzzles_tests`: um erro antes da primeira vez só muda os passos no teto.
4. `snapshot_tests`: nenhum barulho fica guardado; guarda-se quanto falta da visita e da trégua.
5. `speech_tests`: a mensagem urgente perdeu a linha dos 19 s.
6. `sabotagem_tests`: quem é pego volta com ele fora do andar, em trégua. Antes ele voltava longe.
7. `night_tests`, último tranco, e `visitas_tests`, visor: dispensam as visitas que têm teste próprio.

Nenhum limite de equilíbrio foi afrouxado.

## O que não está provado

- **A fuga na saída da máquina ficou sem medida direta.** Fiz dois testes para ela, e os tirei (`75c80b7`): o robô não acha rota
  dentro daquela sala, fica parado, e a conta levava horas. Consertada a montagem, davam 100% sem perseguição ou 0% sem fuga.
  As noites completas passam por ali, mas não dizem quanto se escapa só naquele trecho.

- **Não vi nada em movimento:** só fotos paradas e o filme do coordenador, feito antes dos últimos acertos. O ritmo do corte, da garra dupla e da porta precisa de alguém jogando.
- **Não ouvi os sons novos.** Foram feitos pelo gerador e só passaram pelos testes de arquivo.
- **O Glitch Man parado não respira:** o jogo congela a pose de parado, como faz com o monstro.
- **Não vi se a borda do Data Daemon cintila** ao andar de longe. Isso contaria como piscar.
- **As ondas:** se 3 min e meio de trégua bastam para pensar, só uma pessoa jogando diz. Os robôs não param para ler.
- **O revólver com a lanterna acesa:** mirando, ele fica escuro e quase some atrás da mão; abaixado, o corpo o tapa.
- **O pé de cabra ao forçar:** nas fotos de lado de um armário e de uma gaveta, a garra entra pela beirada, e a ponta aparece um pouco
  do outro lado da folha. Em movimento, ninguém viu.
- Os robôs medem a fuga, e não o susto nem se a segunda garra parece justa.
- Quem religa a energia sem olhar para a divisa perde a cena da linha vermelha.

## Para você saber

- **Para trocar o corpo de uma criatura,** mude o nome do arquivo em `file_of` (`bevy/src/personagens.rs`). Se ele tiver outros
  tempos ou animações, mude também `clip_of_act`, logo abaixo.
- Se faltar um arquivo ao lado do programa, aparece o corpo reserva, de pano, feito por código.
- **Tipos de criatura:** estão em `ClothKind`, com os números em `cloth_tunings` (`tuning.rs`). O Corrupted Process e o Data
  Daemon grande só têm o nome e os números do roteiro. Falta o comportamento deles, que é do ato 2, e um arquivo de corpo por tipo.
- O roteiro diz que ele corre a 3,8 m/s hoje, mas o código usava 4,2. Segui o roteiro.
- A caixa vermelha de arma do corredor continua lá, fechada, porque está na planta aprovada.
- Os cartuchos do auditório agora pedem o crachá 1.
- Quem entra num esconderijo diante de um Data Daemon que aponta está entregue. Quem já estava escondido, não.

## Mexi em arquivos dos outros

- **Dos corpos:** `bevy/src/etapas.rs` (a forma segue a partida), `bevy/src/personagens.rs`.
- **Do caminho:** `rust/src/world/scenes.rs` (a troca de forma, o som, e ele sempre presente no corte), `machine.rs` e `puzzles.rs`
  (o barulho dos erros), `answer.rs` (sai a chegada pela rede), `rust/src/world/locks.rs` e a planta dos testes, só para pôr a arma na Vigilância.
- **Da câmera e da luz:** `bevy/src/terceira.rs` (a câmera de ombro), `bevy/src/luzes.rs` (a lanterna de quem mira) e `scenes.rs` (o corte de três quartos).
- **Das criaturas digitais:** `FONTES.md` e `construir.sh`, para o pano não ser mais gerado, e o `criatura.glb`, que apaguei.
- **De todos:** `rust/src/rules/brain.rs` (o que ele fica sabendo de quem aponta),  `rust/src/world/office.rs`, `villain.rs`, `strike.rs`,
  `reform.rs`, `assist.rs`, `breakers.rs`, `robot.rs`, o salvamento, a lista de sons e `rust/src/game/tools.rs` (cenas de foto 60 a 70).

As escolhas de gosto estão em [duvidas-de-gosto.md](duvidas-de-gosto.md).

O executável está em `bevy/target/dono/deploy-de-sexta-bevy`, feito do `7517be5`, com o atalho `modelos` ao lado.
