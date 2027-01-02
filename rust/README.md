# As regras de Deploy de Sexta

As regras do jogo, o andar, as falas, o som e as telas. É Rust puro: nada aqui conhece motor, janela ou placa de vídeo. Esta pasta não se compila sozinha: `bevy/nucleo` liga estes arquivos por `#[path]`, sem cópia, e quem desenha é o [Bevy](../bevy/README.md), onde estão também a instalação, as fotos e as medições.

## Testar e medir

Dentro de `bevy/`:

```sh
./test.sh             # testes rápidos e o clippy; sai com 0 se passarem
./test.sh --tudo      # também os lentos (partidas simuladas); uma vez por lote, antes da main
cargo test --release -p nucleo escape_ -- --include-ignored --nocapture   # mede quantas fugas dão certo, antes e depois do novo equilíbrio
target/release/deploy-de-sexta-bevy planta planta.png   # desenha o andar construído, visto de cima
```

As regras e a planta não pedem placa de vídeo.

## Gráficos

Em **Opções**, no título ou na pausa, a troca vale na hora, sem fechar o jogo:

| Opção | Como é |
| --- | --- |
| Gráficos: automático (o padrão) | começa no Alto. Se os quadros não se sustentarem, baixa a qualidade um degrau por vez e, abaixo de 22 por segundo já na qualidade baixa, passa ao Leve. Um aviso conta o que mudou |
| Gráficos: Alto | sempre o Alto, na qualidade escolhida |
| Gráficos: Leve | sem oclusão, reflexos, sombra de contato nem fachos no ar, e com menos lâmpadas fazendo sombra |
| Qualidade do Alto | baixa, média (o padrão) ou alta: mais lâmpadas com sombra e fachos; reflexos e sombra de contato só da média para cima |

As regras da escolha ficam em `src/rules/settings.rs` e `src/rules/pace.rs`; o que cada uma liga, em `bevy/src/camera.rs`.

## Tela

O jogo abre na tela inteira e a imagem a preenche em qualquer proporção (4:3, 16:10, 16:9, 21:9), sem faixas e sem esticar: quanto mais larga a tela, mais se vê dos lados. O que se vê de cima a baixo é o mesmo em todas. Em **Opções**, "Tela" troca entre cheia e janela, e a janela pode ter o tamanho que você quiser.

Menus e mochila ficam no meio; bateria e munição, no canto de baixo à esquerda; o que está na mão (por 3,5 s, quando muda) e as mensagens, no de baixo à direita; avisos e objetivo, em cima. A conta toda está em `src/gfx/frame.rs`. Só há faixas em janelas mais largas que 4:1 ou mais altas que 1:2.

Quem já jogava volta a abrir na tela inteira uma vez, mesmo com uma opção antiga gravada: as versões anteriores gravavam "janela" também para quem nunca escolheu.

## Trocar os nomes

Os nomes da empresa, dos sistemas e das pessoas ficam em `src/names.cfg` (`vilao` e `jogador` são os dois personagens; a chave antiga `gerente` ainda vale). Para trocar sem compilar, copie esse arquivo como `nomes.cfg` para a pasta do programa e mude só as linhas que quiser. Os nomes mudam também nas falas. O arquivo pode estar em UTF-8, com ou sem BOM, ou em ANSI (Windows-1252).

## Controles

| Tecla | Ação |
| --- | --- |
| WASD | andar, em relação à tela: o corpo vira para onde se vai. Se a câmera corta com uma tecla apertada, o rumo continua o mesmo até soltar todas; depois, apertar a mesma de novo nunca manda de volta: se na tela nova ela levaria para trás e o corpo ainda olha para onde ia, segue em frente, até se usar outra tecla. O mouse só mexe na câmera de ombro |
| V | ligar e desligar a câmera de ombro, a qualquer hora, até correndo; o jogo lembra a escolha. Ligada, não há corte: quem joga a gira com o mouse ou com as setas, ela encurta contra as paredes, e o corpo parado se vira para onde ela olha. Desligada, vale a câmera fixa: um plano por sala fechada, com todas as portas dela à vista, e fora das salas a que segue atrás. A escolha também está em Opções e fica salva no `settings.cfg`. O jogo diz a tecla uma vez só; depois, ela está nas opções |
| X | recentrar a câmera atrás do personagem. Nenhuma ameaça troca de plano nem gira a câmera |
| Shift, dos dois lados | correr, uns 12 segundos por vez: sem fôlego, anda-se mais devagar até recuperá-lo |
| Ctrl, dos dois lados, ou C | agachar: um toque abaixa e outro levanta, ou segurando (em Opções) |
| G segurado, ou o botão direito do mouse, com o pé de cabra na mão | [bloquear](#bloquear-com-o-pé-de-cabra): o golpe que vem de frente tira a metade. Para atirar, ponha antes a arma na mão |
| G segurado, ou o botão direito do mouse, com a arma (e sem o pé de cabra na mão) | mirar: anda devagar, de lado e de ré. Na câmera automática, trava no vilão se o vê, e sem alvo A e D viram o corpo. Com a câmera de ombro não há trava: um ponto no centro da tela diz para onde vai o tiro, e o corpo vira com a câmera |
| E | usar portas, esconderijos, ramais e disjuntores; abrir os painéis e ler os papéis; guardar na mochila o que está solto; na mochila, examinar o item escolhido; passar para a próxima fala; confirmar nos menus |
| Ctrl ou C + E | entrar embaixo de qualquer mesa |
| Espaço ou botão esquerdo do mouse | usar o que está na mão: enfaixar um ferimento com o curativo, arremessar a caneca ou o grampeador, bater com o pé de cabra |
| R | arremessar a caneca ou o grampeador; na mochila, largar no chão |
| Espaço ou botão esquerdo do mouse, mirando | atirar, fora do esconderijo |
| R, com a arma na mão | recarregar, mirando ou não: a arma não se recarrega sozinha |
| E, de novo | largar no meio o que leva tempo. Um toque começa e as mãos seguem sozinhas; a porta da escada retoma de onde parou, e o crachá no leitor de uma porta, que é rápido (0,5 s), não se larga |
| Q | bater a porta aberta ao lado, sem precisar olhar para ela |
| F | lanterna |
| Tab | tirar o celular do bolso e guardar. Ele abre na tela inicial, com três ícones: Fazer, Mensagens e Lanterna. Setas escolhem, `E` ou Enter abrem, Esc volta (da tela inicial, guarda); o mouse aponta e clica. O jogo continua: anda-se devagar, sem correr e sem lanterna, e com ele na mão o `E` é da tela |
| M | abrir e guardar a planta de papel do andar, depois de achá-la caída na recepção, diante de onde a noite começa; `V` passa para a mesma parte do outro andar, `Z` troca de ala, `X` volta para a ala em que você está e Esc guarda. O jogo continua: anda-se devagar e sem correr |
| B | abrir e fechar a mochila (o inventário); o jogo continua. Setas ou mouse escolhem, E ou Enter examina, Espaço põe na mão, R larga |
| Setas, V, Z e X, examinando um item | girar em degraus de 5 graus (ou arrastando o mouse de qualquer ponto da tela), virar ao contrário, aproximar e afastar (ou a roda do mouse); E ou Esc guarda. Nada disso aparece escrito: na tela só há o item, a legenda dele no pé e um `Esc` pequeno no canto, que também se clica |
| 1 a 6 | pôr na mão o que está naquele espaço, ou guardar (5 e 6 só com a bolsa) |
| Esc | sai do painel aberto; pausa; fecha as opções |
| WASD ou setas, com um painel aberto | escolher no painel; `E` age. O jogo continua |
| Setas, WASD ou mouse | escolher nos menus e mover as barras das opções |

## Controle

Um controle Xbox serve para o jogo inteiro, os menus inclusive, ligado antes ou no meio da partida. Quando o último comando veio dele, as telas dizem os botões; uma tecla ou o mouse as devolve às teclas. Com o controle na mão o cursor do sistema não aparece. Os botões são traduzidos em `bevy/src/controle.rs`, e os textos, em `src/gfx/prompts.rs`.

| Botão | Andando | Nas telas |
| --- | --- | --- |
| Analógico esquerdo | andar | escolher nos menus, painéis, mochila e exame; voltar e avançar a gravação na máquina velha |
| Analógico direito | girar a câmera de ombro | girar o item examinado |
| A | usar (`E`) | confirmar, abrir, examinar, copiar |
| B | agachar (`Ctrl`) | voltar ou fechar (`Esc`) |
| X | recarregar ou arremessar (`R`) | largar, na mochila; voltar à ala em que se está, na planta |
| Y | lanterna | virar o item examinado |
| RT | usar o que está na mão, ou atirar | pôr na mão, na mochila; aproximar, no exame |
| LT | mirar, segurado; com o pé de cabra na mão, bloquear | afastar, no exame |
| RB | correr, segurado | depressa, na máquina velha; o outro andar, na planta; página seguinte do caderno; aproximar |
| LB | bater a porta | página anterior do caderno; afastar |
| Apertar o analógico esquerdo | correr, segurado | |
| Apertar o analógico direito | um toque recentra a câmera (`X`); segurado por meio segundo, liga e desliga a câmera de ombro (`V`) | |
| View | abrir a mochila | fechá-la |
| Menu | pausar | sair do que está aberto (`Esc`); na pausa, voltar |
| Direcional para cima | tirar o celular | nas telas, escolher |
| Direcional para baixo | abrir a planta (no mercado, o mapa do celular) | nas telas, escolher; com a planta aberta, guardá-la |
| Direcional para os lados | passar pelos espaços da mochila e pelas mãos vazias | escolher; trocar de ala, na planta; segurado, andar a gravação |

Com o celular diante dos olhos o analógico esquerdo continua andando, e quem escolhe nele é o direcional: `A` abre e `B` volta (da tela inicial, guarda). Como `B` ali volta, não se agacha com o celular na frente. Abaixo de um quinto do curso o analógico conta como parado; acima, o passo é sempre inteiro, como o das teclas.

## Bloquear com o pé de cabra

Com o pé de cabra na mão, segurar a mira (`G`, botão direito, `LT`) atravessa a barra à frente, nas duas mãos.

- O golpe que vem **pela frente** (até 75° de cada lado) tira **a metade** da vida: de chefe, do monstro no andar e dos Glitch Man. Um golpe de um quarto tira um oitavo, e a conta fica exata, também no jogo salvo. Pelas costas e pelos lados vale inteiro.
- Aparado, ouve-se o ferro, sai uma faísca e o corpo dá um tranco: não se perde o controle nem o que se tinha na mão.
- Anda-se devagar (40% do passo), sem correr, virado para o inimigo mais perto (até 9 m e à vista), e não se ataca. Soltar volta na hora.
- Apertado no meio de um golpe, o golpe ainda acerta e a guarda sobe em seguida.

Não há esquiva. Os números estão em `ArmsTuning` (`guard_*`, `parry_seconds`).

## Sala de treino

`cargo run --release -- treino`, em `bevy/`, abre direto numa sala clara, fora da história, para experimentar o combate. Começa com o pé de cabra na mão, a arma carregada, cartuchos e curativos na mochila; cartuchos e curativos se repõem na hora, e a vida, depois de 4 s sem apanhar. Não se morre ali, e nada se grava: nem a partida salva, nem as opções (o `F12` também não grava).

| Teclado | Controle | O que faz |
| --- | --- | --- |
| `T` | direcional para cima | troca o alvo |
| `Y` | direcional para baixo | repõe tudo: quem joga, o alvo e a conta do dano |

Os alvos, nesta ordem:

1. **Boneco parado**: uma criatura menor que não anda nem bate. Reage a cada acerto como as outras, volta ao lugar e não cai.
2. **Boneco que ataca**: o mesmo, mas ergue o braço quando alcança (a um passo dele), com o aviso no chão. É o alvo para experimentar o bloqueio.
3. **Um Glitch Man** e **vários** (três): os do jogo, que vêm atrás e caem. `Y` traz de volta.
4. **O chefe**, com a barra de vida e os avisos mais longos da luta. Sem a máquina velha, cada vez que ele se levanta dos joelhos conta um cabo: a barra desce de terço em terço e depois enche.

A cada golpe aparado a tela diz quanto ele tirou, em oitavos da vida. E diz o dano do último acerto na conta de quem o levou (`3 de 27`: das 27 partes que derrubam um Glitch Man, o golpe tirou 3; no chefe, das 18 que o põem de joelhos), se foi golpe ou tiro, e o total da sequência, que zera depois de 5 s sem acertar (`streak_seconds`). Não há celular nem planta.

As regras de combate são as do jogo, sem cópia: o que se ajustar em `rules/tuning.rs`, `world/arms.rs`, `world/cloths.rs` ou `world/boss.rs` vale nos dois. A sala e o que é só dela estão em `src/world/training.rs`.

## Despistar o vilão

| Jeito | O que faz | Limite |
| --- | --- | --- |
| Arremessar | São só duas coisas no andar. O vilão vai ver o que caiu. A caneca se ouve a 15 m e quebra; o grampeador, a 11 m, e dá para pegar de novo | ele recolhe o grampeador que foi investigar, no chão ou num móvel; se acertar nele, ele sabe de onde veio |
| Bater a porta | Segura o vilão por 3 s, se ele estiver do outro lado | a mesma porta só segura de novo depois de 30 s; quando ela abre, ele procura você como se tivesse acabado de perdê-lo de vista; faz barulho a 8 m |
| Disjuntor | São 8, um por setor. Apaga as luzes por 25 s, e ele enxerga metade da distância | não vale com a lanterna acesa; descansa 45 s, ou 20 s se o setor tiver fusível; faz barulho a 6 m |
| Embaixo das mesas | Qualquer mesa serve, agachado | a frente é aberta: a até 2,6 m, de frente e olhando para lá, ele vê você e vai tirá-lo dali |

Diante de um golpe, o que há é sair da frente: a investida e a tira vêm em linha reta, e um móvel, uma quina ou uma porta seguram as duas. Arremessar nele não corta o golpe.

### O fôlego

Uns 12 s correndo o esvaziam, e uns 10 s andando ou parado o devolvem. Quem o esgota só volta a correr com um terço dele. Nada na tela o mostra: o passo pesa e, quando acaba, ouve-se uma tomada de ar, uma vez só. Parado e sem ar, o boneco se curva, as mãos nas coxas (ou o pé de cabra atravessado nelas), e ofega; um passo ou um golpe o endireitam. Os números estão em `BreathTuning`, em `src/rules/tuning.rs`.

### Os esconderijos

Cada um serve uma vez por noite: voltar a um que já serviu chama o vilão. Ao perder quem joga, ele abre todos os que ficam a até 6 m de onde o viu por último, e olha embaixo das mesas. Parado e apagado, só se está escondido atrás de um móvel ou a mais de 3 m dele.

## O andar

O mapa do jogador é uma planta de papel (`src/world/paper_map.rs` e `src/gfx/paper.rs`). As paredes saem de `WALLS` e `DOORS`: mudou o andar, mudou a planta. Ela começa só com o impresso; o jogador anota à mão o que descobre: X na porta que tentou e continua trancada, seta dupla na que atravessou, sombreado a lápis na sala em que entrou, dois riscos na que revistou e não tem mais nada, visto no painel feito. Nada nela diz para onde ir: um painel só é circulado depois que você dá com ele, de perto e com luz, ou o abre, e nenhum se destaca dos outros. Papel nenhum é marcado. O que ele descobriu antes de achá-la já aparece anotado. As letras vêm de `assets/fonts/papel/`, geradas por `tools/generate_paper_letters.py`.

A planta aprovada está em `docs/mapa-aprovado.json`, em metros, com o norte para cima: três atos separados por portas corta-fogo (desenho v5). Ao sul, as mesas, o RH, a TI, o jurídico, o depósito e o banheiro; no centro, a recepção, os servidores e o auditório; ao norte, cinco salas de vidro, a copa, a cozinha e a despensa. Testes comparam o andar construído com o desenho e conferem que se chega a pé a todos os lugares. Nenhuma mesa nem setor tem nome escrito no cenário. O mapa do celular mostra só as áreas já visitadas, com os nomes, onde você está e para onde olha, e rola quando o andar não cabe nele.

## A missão

O sistema caiu às 21:47; quem joga chega às 22:40, junto da porta da escada, que bateu e não abre por dentro. O andar está sem energia: só as lâmpadas de emergência, as telas e a lanterna. A ordem é uma só, e o celular diz o próximo passo sem dizer onde estão as respostas.

**Exame de perto.** Seis lugares contam o que houve antes: a recepção, o jurídico, a copa, a vigilância, a Casa de máquinas e o estoque de informática. Diante de um ponto, `E` corta para um plano próximo dele; a fala diz o que se vê, e a linha entra no caderno. Usar de novo ou andar volta à sala. O que o ponto conta se lê ali mesmo, desenhado no plano de perto: a data da entrega na etiqueta da caixa, a regra dos discos na tampa, a sala da segunda cópia no claviculário, as horas no caderno da ronda e no bilhete; o que muda com o sorteio muda no papel. Durante o exame, o que está na mão sai de cena e volta ao sair. Nada marca os pontos na tela. Um papel por ler, uma porta e um esconderijo vêm antes de um ponto, e com o monstro no andar só se examina quando não há mais nada à mão. A Casa de máquinas está travada por dentro: a porta do corredor do fundo se força com o pé de cabra, e a do almoxarifado só depois de arrastar o armário, pelo lado de dentro. Os pontos são `EVIDENCES`, em `world/evidence.rs`.

**O caderno.** Está na bolsa, na frente dos papéis, e se escreve sozinho com a hora do celular: o que se viu nos pontos e alguns acontecimentos da noite. Só fatos, nunca a conclusão. As páginas são por assunto (a saída, a rede, a luz, o crachá, a máquina, o plantão, o que anda aqui); as setas, a roda e `V` passam a página, e ele abre na da linha mais nova. Os painéis não repetem nada ao lado: o que se anotou se lê só no caderno e nos papéis da bolsa. O "Fazer" do celular diz o que se quer, e nunca o lugar. As regras estão em `world/notebook.rs`; as linhas, em `docs/roteiro.json`. **Quem empaca:** 4 minutos sem linha nova, papel, achado nem avanço num painel, e quem joga relê baixo uma linha do assunto de agora; mais 4, outra. Sem linha do assunto, diz uma coisa que não dá o lugar. Com um painel aberto ou o monstro no andar, a conta para (`world/stuck.rs`; o tempo, em `rules/tuning.rs`).

1. **Rede** (servidores): ligar os quatro cabos. A agenda diz o serviço de cada cor, mas dois foram trocados hoje, e um era o dos ramais; o fio do interfone da recepção mostra a cor dos ramais agora, e as duas cores que não batem são as que trocaram. A etiqueta diz a porta de cada serviço. Cada cabo certo acende na hora a luz da porta dele; o dos ramais faz o interfone tocar uma vez, e o do wi-fi, o celular vibrar. O errado fica apagado, sem barulho nem castigo. Com ela de volta, a porta eletrônica do norte solta, chega a mensagem da tarefa 0001 e os racks aceleram. Alguém anda no andar de cima; o monstro ainda não vem.
2. **Energia** (quadro geral, parede oeste da copa): subir as seis alavancas, uma sala por vez, na ordem em que as salas foram usadas hoje. O quadro branco dá a hora de cada sala, pela ordem das salas e com uma apagada; a que falta está num papel embaixo da plaquinha daquela sala. O cartão ao lado do quadro diz a sala de cada alavanca. Cada alavanca certa corta por 1 s para a sala dela, que acende e fica acesa; um toque encurta o corte. A errada derruba todas, com barulho. Um dos três papéis, a ordem de serviço, está na Manutenção, no andar de cima: a chave da escada de serviço fica numa das salas de vidro, por sorteio. Ao pegá-la, uma forma alta passa do outro lado do vidro fosco (`world/vislumbre.rs`): não é perseguição, e só deixa uma faixa molhada no corredor e uma linha no caderno. Com a energia, as luzes voltam, os leitores das portas de crachá, o da escada, o relógio de ponto e a tela da TI acendem, e quem anda de lanterna apagada é visto ao dobro da distância (7,5 m em vez de 3,8).
3. **Crachá** (relógio de ponto do RH): senha com o dia e o mês de um aniversário. O e-mail ao lado do ponto diz de quem, sem dizer o cargo: quem recebe todo mundo que chega. O cartão dá o dia (Diretoria), e a escala, o mês (Financeiro), no andar de cima; nenhum papel diz onde está outro. A senha errada só é recusada, sem barulho. A certa imprime na hora a segunda via do crachá de quem joga, o **crachá 2**, que serve no leitor da saída e no data center antigo.
4. **A porta que volta**: o leitor da saída aceita o crachá 2, e a trava volta sozinha. O celular diz de onde: a tarefa 0001, na máquina antiga do 2º andar.
5. **Máquina velha** (data center antigo): o disco da primeira noite, o pendrive vazio e três momentos. Ver abaixo. Com tudo copiado, `E` tira o pendrive, que fica com quem joga, e a armadilha fecha. Sem o pé de cabra na mochila, o pendrive não sai.
6. **A luta e a fuga** (ver "O fim do ato"): vencido o dono da sala, todas as portas se destrancam sozinhas, a da saída inclusive, e `E` a abre.
7. **A descida** (`src/world/descent.rs`): quem passa da porta da saída deixa o andar para trás, e ele não entra ali. Passada a segunda porta, quem joga a fecha e põe a barra; vem uma pancada do outro lado, e ela aguenta. São três lances sem luz, em que não se corre, com as pancadas cada vez mais fracas e mais espaçadas. Embaixo, `E` abre a porta do cartaz e tenta a da rua, que está trancada. Chegar à janelinha mostra o mercado e acaba o primeiro ato. Na descida não se salva.

Duas cenas do caminho estão em `src/world/scenes.rs`: a trava volta, e a recepção apaga uma fileira de luz por vez, do lado do corredor principal até a saída, sem voltar a acender; e, tirado o pendrive, a porta da sala se sela e a câmera corta 3 s para ele. No corte, tudo o mais espera.

O relógio de ponto só se usa em pé e de frente, do lado do teclado: agachado, de lado ou por trás o `E` não o acha, sem aviso, e quem se abaixa com ele aberto sai dele. O quadro de força e o rack valem também agachado. O computador da TI é cenário.

### A máquina velha

`E` diante dela põe o que se tem, na ordem: o disco na gaveta, o pendrive na boca ao lado, e, com os três pedaços copiados, `E` tira o pendrive.

- **Qual é o disco:** o da noite em que ela foi ligada, como diz o papel de instalação. A foto do primeiro dia dela, no Estoque de informática, mostra só o mês; a caixa de madeira em que ela veio diz o mês e o ano da entrega, e que era para ligar em até 6 meses. O primeiro mês da foto depois da entrega dá o ano, que às vezes já é o seguinte. A foto fica à vista com as gavetas abertas; a data da entrega está no caderno. O disco certo é puxado para dentro, e os símbolos da tela param de tremer; o errado volta com um tranco, e o monstro ouve. **O caminho até a foto:** ninguém diz onde ela está. O estoque fica de porta aberta para a galeria, com luz de emergência no vão e pegadas de poeira saindo dele.
- **Os três momentos:** com o disco e o pendrive no lugar, `A` e `D` levam aquela noite para trás e para frente, devagar (quase mudo: 2,5 m) ou depressa, com `Shift` (14 m), e `E` copia. Valem os três do papel, na ordem dele: a força (estalo, luzes todas de uma vez, símbolos soltos que surgem do preto), o disco que pega giro (motor que firma, símbolos que param no lugar e enchem a tela) e a chamada (zumbido, símbolos em barras). Cada um se distingue só pela imagem: a placa de luzes desenha um bloco, um anel ou colunas, e o disco, à vista na janela redonda, está parado, girando ou em anéis firmes. Uma queda de luz e um reinício enganam. Copiar fora de hora faz barulho e chama o monstro; o terceiro pedaço também o chama.
- **O que se procura:** quem já leu o papel de instalação tem os três momentos presos debaixo da tela, como estão nele. Quem não leu diz que deve haver um papel nos servidores. Embaixo, as teclas dizem o que fazem.
- **O que a tela diz:** embaixo do programa, uma faixa conta o que houve com o disco (lendo, recusado, aceito, sem unidade) e, na cópia, mostra três casas, uma por parte, e a régua da gravação, com o ponto onde se está e onde ficou cada parte copiada; os momentos que faltam não são marcados. No começo da gravação, com o vidro ainda preto e nada copiado, ela escreve que o disco foi aceito e que `D` avança. A cada segundo de gravação que corre há um toque, mais agudo para a frente.
- **Nada se perde:** pedaço copiado fica, mesmo saindo da sala. A cada pedaço, a máquina dá um tranco, um terço da tela fica claro e não se mexe mais, e quem joga diz que faltam os outros. Fora de hora, ela treme e o resto da tela e as luzes se apagam e voltam em 1,6 s; o que já foi copiado continua lá, e quem joga diz se ali não havia nada, se é um momento que vem depois ou se já o copiou.
- O mês do disco, a hora de cada momento e a gaveta do pendrive mudam por sorteio. `robot_every_draw_ends_the_act_in_240_seeds`, na suíte completa, joga 240 sorteios até o fim e confere que eles cobrem todos os casos.

As regras estão em `src/world/machine.rs`; a tela, em `src/gfx/machine_screen.rs`; os números, em `MachineTuning`.

Errar num painel faz o barulho que o serviço faria ao voltar. As regras estão em `src/world/sabotagem.rs`, `way_out.rs` e `puzzles.rs`; o desenho dos painéis, em [`docs/superpowers/specs/2026-12-26-puzzles-design.md`](../docs/superpowers/specs/2026-12-26-puzzles-design.md). O telão do auditório está no andar, mas não faz parte desta fase.

### O fim do ato

**A armadilha.** Tirado o pendrive, a porta do data center antigo bate e não abre mais, vem o corte e a luta começa. Não há onde se esconder nem como despistá-lo. Os Data Daemons saem da máquina como antes e caem junto com ele.

**A luta** (`src/world/boss.rs`):

- Seis golpes do pé de cabra ou três tiros o põem de joelhos por 9 s. Aí, `E` perto da máquina, sem precisar mirar, arranca um cabo (1,2 s, a mesma animação do pé de cabra). Se ele se levanta antes, um golpe o derruba de novo.
- São três cabos. Cada um devolve metade da vida. No terceiro ele cai de vez.
- Dá para vencer só com o pé de cabra e com a mochila cheia.
- A vida dele fica no alto da tela, em três pedaços, um por cabo.
- Nesta luta o aviso da garra é de 0,8 s e o da varredura, de 0,55 s.
- **Câmera da luta.** Enquanto ele está ativo, a câmera segue por trás de quem joga e um pouco de lado, com os dois sempre no quadro, sem cortar. O corpo fica de frente para ele, e as teclas (ou o analógico) continuam valendo em relação à tela. Correr solta o corpo; de joelhos ele, e mirando, também. Com a câmera de ombro (`V`, ou o analógico direito segurado) nada disso vale: a câmera é de quem joga.
- O golpe dele tira um quarto. Depois de acertar ele fica só 0,8 s parado e volta a erguer a garra 1 s depois: quem só aperta o ataque na frente dele apanha, e quem bate e sai da frente não.
- A garra que erra fica cravada 1,7 s: é a abertura para bater. Quem bate nela nessa hora ganha 1,6 s para recuar.
- **Morrer** volta ao instante em que se entrou pela porta do data center, com a vida e os itens de então. Salvar no meio da luta guarda esse mesmo instante.

**A queda.** Ele cai e fica no chão. A saída se solta, as portas destrancam, o celular encerra a tarefa 0001 e nada mais fala nele.

**A fuga.** Todos os Glitch Man se levantam, inclusive os que já tinham caído, e vêm atrás de quem joga, subindo e descendo escadas, a 2,9 m/s, com aviso, descanso e portas mais curtos. Correndo se passa por eles. O save no meio da fuga volta na fuga, com os mais próximos afastados.

- **Fuga:** em casa, o celular mostra o registro correndo, que para sozinho em "resposta recebida". Depois surge outra.- **Fuga:** em casa, o celular mostra o registro correndo, que para sozinho em "resposta recebida". Depois surge outra.
- **Derrota:** a lanterna no chão, e o que entra no facho. Volta-se ao último salvamento da partida ou, sem nenhum, ao último ponto de controle.

Nenhuma tela chama um final de ruim nem conta que existe outro.

## Alas e trancas

O andar abre aos poucos, na ordem recepção, sul, norte e de volta. Nenhuma luz diz que uma porta está trancada: ao tentar, a maçaneta trava, o jogador diz por quê uma vez e a planta ganha o X.

| Porta | Abre com |
| --- | --- |
| da recepção para o sul | a barra, do lado da recepção |
| do centro para o norte | a rede de volta |
| corta-fogo do corredor principal | a barra, do lado do RH: atalho do sul para a escada |
| do noroeste | a barra, do lado do norte: atalho de volta |
| escada (saída) | a queda do monstro, no data center antigo |
| escada de serviço, ao norte | a chave que fica numa das salas de vidro |
| RH, auditório, escada interna e divisa de cima | crachá 1, o esquecido no balcão, com a energia de volta |
| data center antigo, em cima | crachá 2, com a energia de volta |

Toda porta que tem leitor é de chapa de aço, e o leitor é a caixa clara na parede, dos dois lados dela: o visor fica apagado sem energia e aceso, parado, com ela; a etiqueta tem um traço por nível de crachá. Ela tem sons só dela: a trava elétrica que estala e zumbe ao soltar, e a folha de aço que abre e que fecha, prendendo de novo. As de madeira ficam com os de sempre. Nenhuma outra porta fala em leitor. No mercado têm leitor a porta do monitoramento e a da sala do rack, esta de vidro, com o leitor num montante de aço; os visores de lá ficam sempre acesos.

O depósito e a despensa pedem chave. A do depósito está numa gaveta do jurídico; o pé de cabra, que fica lá dentro, força o que está preso: a porta da Casa de máquinas, o armário dos servidores (na parede norte, ao lado da porta), o da Vigilância e as duas gavetas de aço de cima. Tudo o que se força se vê antes de tentar, e a marca some quando cede: corrente com cadeado nos armários, corrente atravessada na frente torta das gavetas, e na porta da Casa de máquinas um cano enferrujado no vão, com o batente lascado. No mercado, os armários dos funcionários e a porta do controle têm corrente. A porta de crachá diz por que não abriu: leitor apagado, falta de crachá ou crachá de nível baixo. Por dentro, sala de crachá sempre deixa sair. O elevador é só uma porta fechada. O monstro não tranca portas. Detalhes e planta, da versão anterior da ordem, em [`docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md`](../docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md).

### O andar de cima e as duas escadas

São dois andares. A escada interna sai do canto dos armários, ao lado do banheiro; a de serviço, do fim do corredor principal, ao norte. Em cima há 17 salas, cinco corredores e a espera. Só têm móveis as salas em que se busca alguma coisa:

| Sala | O que há |
| --- | --- |
| Manutenção | ordem de serviço |
| Diretoria, Financeiro | cartão e escala, para o crachá 2 |
| Vigilância | armário acorrentado (o ponto da arma é `WEAPON_AT`) |
| Arquivo morto **ou** Almoxarifado, por sorteio | pendrive vazio, numa gaveta de aço que só o pé de cabra abre |
| Estoque de informática | foto da máquina no primeiro dia, com o calendário atrás: só o mês, sorteado; e a caixa em que ela veio, com a data da entrega |
| Sala de backups | os discos: uma gaveta por ano, um disco por mês. Leva-se um por vez, e o trocado volta para o lugar |

O papel de instalação, na parede dos servidores, embaixo, diz qual é a noite que interessa. O adaptador de USB para USB-C está na mesa de quem joga, junto da agenda. As gavetas de discos estão em `src/world/discs.rs`; os móveis de cima, em `src/world/furniture/upstairs.rs`.
 A planta aprovada é `docs/mapa-aprovado-dois-andares.json`, e um teste compara o andar com ela. As salas e as portas estão nas tabelas de `src/world/floor.rs`; as paredes, as lâmpadas e a ronda, em `src/world/upstairs.rs`; as escadas, em `src/world/stairs.rs`.

- O andar de cima fica no mesmo plano do de baixo, 60 m a leste, e o bloco de cada escada existe nos dois, igual. Quem passa do meio do patamar troca de cópia. A câmera fixa tem um plano por andar: embaixo, da parede da porta; em cima, da parede do patamar. O andar sai da posição: não há campo novo no salvamento.
- As portas de cima não têm tranca, menos a divisa, a corta-fogo entre os fundos e a diretoria: abre com a rede, como a do andar de baixo. Sem ela, quem subisse por uma escada e descesse pela outra passaria por fora da corta-fogo de baixo. Até lá, ela também segura o monstro.
- Ele sobe e desce pela escada mais perto atrás de quem joga, e se refaz no andar em que quem joga está. Só ronda lá em cima depois que alguém subiu, e nunca para a menos de 6 m da porta de uma escada.
- Num lance ele só segue atrás. Mas quem fica 3 s no mesmo pedaço de um lance (`stairs_seconds`) leva a garra ali mesmo; ir e vir um metro não zera a conta. Na escada ele não arremessa a tira.
- Entre os andares só se vê de dentro da mesma escada. O que ele ouve do outro andar faz o caminho da escada, sempre abafado. Quem joga ouve o outro andar pela laje, de cima ou de baixo e abafado.
- O que se arremessa nos degraus rola até o saguão de baixo. Quem cai num lance acaba deitado no saguão.
- A planta de papel tem uma folha para o andar de cima, depois das alas. Só se desenha o andar de quem olha.

### O mercado

É o lugar do segundo ato, um piso só, de 114 por 73 metros: 45 salas. Ninguém anda por lá ainda, e o fim do primeiro ato não leva até ele. Para entrar, abra o programa com `mercado` ou com `DEPLOY_ATO=2`. A planta aprovada é `docs/mapa-aprovado-mercado.json`; as tabelas estão em `src/world/market.rs`, e quem o constrói é `src/world/market_build.rs`. As paredes não estão escritas em lugar nenhum: toda borda entre duas salas é uma.

As trancas são cinco sequências, uma levando à outra (`market_locks.rs` e `market_quest.rs`):

1. **O cartão sem saída.** No ponto, um dos cinco cartões da padaria não tem hora de saída; ele diz o número do armário, que muda a cada partida. O pé de cabra abre o armário, e nele está a chave Preparos (etiqueta amarela, três portas). Forçar o armário errado só faz barulho.
2. **O quadro de energia**, na cozinha do restaurante: Câmaras, Padaria, Caixas e Grades. O gerador aguenta duas; a terceira levantada derruba todas, com barulho. Começam ligadas Câmaras e Padaria. A grade do restaurante sobe com a dela e não desce mais; as portas das câmaras só correm com luz, menos por dentro.
3. **A chave do fiscal.** A haste está na padaria e levanta as três grades das lojas; no chaveiro está a cópia da chave do fiscal. Com ela e com os Caixas ligados, o caixa central registra o pedido, e a guia leva 40 segundos para sair.
4. **O gerente.** Com o pedido aberto, o leitor do monitoramento aceita o crachá de quem joga; lá está a chave Frio (etiqueta azul), da câmara de carnes, onde está o molho do gerente. O crachá dele está na câmara de congelados, que só abre por fora com luz; a porta de emergência dela só abre por dentro, e fica aberta.
5. **O pedido.** Autoriza-se na gerência, com o crachá, e libera-se no recebimento. Cada passo corre um dos três trincos da sala do rack. Lá, o segundo pendrive solta o portão das docas, e passar por ele termina o ato.

A corrente da porta do controle sai com o pé de cabra, só pelo lado da área de venda, e vira atalho. Uma chave que já abriu tudo o que podia sai sozinha do bolso. São provisórios, até haver luta e história: o molho e o crachá do gerente, à mão, e o fim nas docas. O robô que fecha o ato está em `market_robot.rs`.

O celular ganha lá um quarto aplicativo, o mapa (`market_map.rs`). `M` abre direto nele; a planta de papel é só do escritório. Ele marca onde se está, as salas em que já se entrou, um X na porta que se tentou e continua trancada e, depois de achada, a impressora de salvar, que fica no monitoramento. As setas passam de sala em sala, com o nome e o que se sabe dela. As salas que nunca abrem não aparecem.

- **Porta comum e da sala do rack**: `E`, como no escritório.
- **Vaivém**: abre com o corpo e fecha sozinha.
- **De câmara fria**: `E`, e ela corre para o lado.
- **Tiras de plástico**: passa-se por elas; tapam a vista.
- **Grade e portão de enrolar**: sobem para dentro da parede e não se fecham.
- **Portão de aço**: não abre. O do meio das docas solta no fim.

O que cada uma pede está registrado em `MARKET_WAYS`. As que nunca abrem não respondem ao `E`.

## O vilão por estágios

Ele muda com a rede e com a energia de volta (o crachá não conta), e nenhum costume some. Nada anuncia um estágio: percebe-se pelo que ele faz.

| Depois de | Ele passa a |
| --- | --- |
| primeiro serviço | lembrar todo esconderijo onde achou o jogador, ou de onde o viu entrar ou sair, e revistar ao passar a 6 m (a lembrança expira em 3 minutos, contados da última vez que achou o jogador ali); conferir a porta que viu fechada e achou aberta, entrando na sala e fechando ao sair |
| segundo | ir ao disjuntor do setor que o jogador apagou, e religar se chegar a tempo; no segundo arremesso ouvido em menos de 60 s, ir ao lugar de onde ele saiu |

Nada disso vale numa perseguição. Voltar ao ponto de controle devolve o que ele sabia naquele momento.

Com ele a menos de 15 m, o celular chia, no bolso ou na mão, através das paredes; a 4 m é o mais alto. O chiado não diz a direção, o vilão não o ouve e ele para quando o vilão cai. Os números ficam em `StageTuning` (`src/rules/tuning.rs`), e as regras em `src/rules/estagios.rs`.

## O golpe

O monstro não agarra: avisa e golpeia. São quatro golpes, cada um com a sua pose e o seu som. A garra é a de sempre, e a tabela seguinte é dela; os outros vêm depois. Só golpeia quem está perseguindo. Além do manto que sobe, dos dedos que estalam e do corpo dele, o chão mostra em vermelho até onde o golpe vai (leque, círculo ou faixa), e o preenchimento cresce até o instante em que ele cai. O golpe do Glitch Man é marcado do mesmo jeito.

| Momento | Como é |
| --- | --- |
| Aviso | 0,6 s com a garra no alto. Começa a 1,8 m, sem nada no meio, ou antes se o jogador vem correndo na direção dele (ele conta com 0,5 s do passo), mas só de onde alcança quem parar ali: quem fica parado apanha sempre, e o que faz errar é sair da frente. Contra quem está parado, ele se planta; atrás de quem corre, ainda avança nos primeiros 0,3 s (no confronto, 0,4 s) |
| Direção | acompanha o jogador por 0,4 s e trava nos últimos 0,2 s |
| Passo | nesses 0,2 s o corpo anda até 0,69 m na direção travada, ou até a garra chegar ao jogador. Atrás de quem corria ele não freia, e o passo vai a 0,95 m; no confronto é um bote de até 1,5 m |
| Alcance | a garra chega a 1,23 m do meio dele, e pega o corpo do jogador a 1,51 m. Com o passo, 2,2 m, num arco de 60 graus |
| Acerto | tira metade da vida, empurra e deixa sem controle por 0,4 s. Ele fica parado por 2 s e só avisa de novo 3,5 s depois |
| Erro | a garra crava no piso, e ele leva 0,9 s para soltá-la e se pôr de pé |
| No vão de uma porta | o braço erguido não cabe: com o mesmo aviso, a garra recua à altura do peito e sai numa estocada. Vale quando ele está no vão ou quando há um vão entre ele e o jogador |
| O que protege | sair da frente, uma porta fechada no meio (até fechada durante o aviso), um móvel que impeça o passo dele (ele dá a volta) e um tiro que acerte durante o aviso. Agachar, apagar a luz ou ficar parado não protegem |
| No esconderijo | só golpeia se viu o jogador entrar ou se abriu para revistar; o jogador é tirado de lá, e o esconderijo não quebra |

| Outro golpe | De onde | Aviso | O que tira | Se erra |
| --- | --- | --- | --- | --- |
| Investida | de 4 a 7 m, em linha reta | 0,8 s: desce de uma vez, com os braços para trás; a direção trava no último quarto de segundo | metade | corre até a parede, ou por 14 m, e fica atordoado 1,5 s |
| Varredura | ao lado ou atrás dele, a até 1,5 m | 0,4 s: torce o tronco, com o braço atravessado no peito | um quarto | 0,6 s para se recompor |
| Estilhaço | de 3,5 a 12 m, com quem joga à vista, parado ou andando devagar | 1 s: a fenda se acende, ele arranca uma tira do manto e recua o braço | um quarto | a tira crava onde bater |

A tira aponta para onde quem anda vai estar se seguir como vai. No confronto do fim só há a garra. Investida e estilhaço descansam 10 e 8 s, e um nunca vem a menos de 3 s do outro.

### A caçada

| Situação | O que ele faz |
| --- | --- |
| Lanterna nele, ou no que ele tem à frente, vinda de qualquer lado | a até 7,5 m, vira-se e persegue em 0,4 s; de 7,5 a 13 m, para, olha e, 0,9 s depois, vem conferir. A luz fraca do celular vale 40% dessas distâncias. Luz virada para outro lado não conta |
| Alguém correndo a até 6 m, sem parede no meio | persegue em 0,8 s, mesmo no escuro e de costas. Quem anda ou se abaixa ainda passa |
| Perdeu a vista | corre até o último lugar em que viu (nos primeiros 1,3 s os passos corridos ainda o guiam), segue até 6 m no rumo que o jogador levava, a 3,2 m/s, e só então procura e revista. Desiste do rastro depois de 6 s sem ver ninguém; uma porta batida não gasta esse tempo |
| Procurando ou revistando | reconhece o jogador 2,5 vezes mais depressa do que na ronda |
| O jogador corre em roda de um móvel, há 2,5 s e num raio de 4,5 m | em vez de seguir atrás, corta para onde ele vai estar, pelo lado mais curto, e atira a tira por cima do móvel, de 1,5 m em diante e mesmo em quem corre, com 3 s de descanso. De perto, debruça-se sobre o móvel: a garra chega 0,5 m mais longe, e o leque no chão mostra até onde |

As regras estão em `src/world/hunt.rs` e `src/rules/brain.rs`, e os números em `ManagerTuning`.

Parado há 0,5 s e com a luz apagada, atrás de um móvel e fora de uma perseguição, o jogador só é achado a 1 m; sem nada na frente, a 3 m. O celular na mão, um painel aberto ou uma ação em andamento contam como movimento.

O monstro não fala nem manda mensagem. De vez em quando ele grunhe, e o grunhido sai estragado, como áudio corrompido: mais vezes e mais quebrado perto de quem está escondido, e sempre assim se o corpo dele falha; quando começa a perseguir, guincha. Ouvem-se também os passos, o manto, a garra e as portas em que ele bate; antes de revistar um esconderijo, os dedos dele estalam. Ele não carrega luz nenhuma.

O corpo dele pode falhar (`Strike::is_failing`; nada na partida o liga por ora): ele trava por 0,4 s a cada 3,5 s, e a perseguição cai de 3,9 para cerca de 3,5 m/s em média. Dá para ver: a fenda pisca, apaga com o corpo, e por esse instante o manto fica de pé sem ninguém dentro. Se a garra estiver no alto, o golpe só atrasa.

### Ele se refaz

No meio de uma visita, se passa 90 s sem perceber ninguém e está a mais de 25 m de caminho, ele se desfaz e se refaz de 12 a 15 m de quem joga: em outra zona do andar, fora da vista e depois de 3 s de um som que vem de lá. No máximo uma vez a cada 2 minutos, e nunca no confronto nem com o corpo dele falhando. Se quem joga anda até onde o veria se formar, ele recomeça em outro lugar. As regras estão em `src/world/reform.rs`.

As regras do golpe estão em `src/world/strike.rs` e `shard.rs`, e os números em `StrikeTuning` (`src/rules/tuning.rs`). `cargo test --release -p nucleo escape_ -- --include-ignored --nocapture` mede as fugas.

## A vida

O jogador tem vida, em quatro quartos, e nada na tela a conta: ferido, ele respira pesado e a imagem perde parte da cor. Ela não volta sozinha.

| O quê | Como é |
| --- | --- |
| Golpe | a garra e a investida tiram metade; a varredura e o estilhaço, um quarto. O último derruba o jogador em 0,9 s; o monstro solta a garra e se curva por cima, e a noite acaba 2,9 s depois do golpe. Nesse tempo nenhuma tecla vale |
| Curativo | gaze e faixa: cada um devolve metade da vida. São quatro na noite, e nenhum volta: dois soltos no andar e um em cada caixa de primeiros socorros. Até três se empilham numa vaga da mochila, que mostra quantos há; largar ou enfaixar tira um |
| Enfaixar | 3 s parado, com as duas mãos ocupadas. Andar, apertar `E` ou levar um golpe larga; o curativo não se perde, e recomeça do zero. Sem ferimento, ele não se gasta. Conta como movimento para quem procura o jogador no escuro |
| Caixas de primeiros socorros | uma na parede leste da recepção e uma na cozinha, ao lado da porta. `E` abre e leva o curativo; sem vaga nem pilha com lugar, ele fica lá |

Os números ficam em `LifeTuning` (`src/rules/tuning.rs`). As medições de antes e de depois estão em [`artifacts/vida/relatorio.md`](../artifacts/vida/relatorio.md).

## A mochila

São quatro espaços, e seis com a bolsa de ombro, que está em cima de um caixote na despensa. Lanterna, celular e o que é da missão ficam nos bolsos. Só funciona o que está na mão.

| Coisa | Para que serve | Limite |
| --- | --- | --- |
| Fusível | no disjuntor, religa as luzes do setor: você enxerga sem lanterna, e o vilão enxerga você melhor | uma vez |
| Curativo | devolve metade da vida; não deixa mais rápido | 3 s parado; dois no andar e dois nas caixas |
| Chaves | depósito, despensa e escada de serviço; vão direto para o bolso | não se gastam |
| Pé de cabra | força armário ou gaveta acorrentados e a porta presa por dentro | faz barulho; o vilão ouve |
| Revólver | atira mirando; mirar já a põe na mão | os tiros que tem; só ao examiná-la se vê quantos |
| Cartuchos | carregam o revólver. Empilham-se numa vaga da mochila, que mostra quantos há; a caixa achada soma na pilha que já existe, e largar leva a pilha inteira ao chão | até 24 por vaga; quatro por caixa |
| Caneca e grampeador | arremessar | ver abaixo |

A mochila aberta é o inventário inteiro, em quatro seções: **Armas** (pé de cabra, revólver e cartuchos), **Itens de uso** (curativo, fusível, caneca, grampeador e as vagas livres), **Itens-chave** (a chave levada na mochila e o que há de examinável nos bolsos: chaves, crachás, adaptador, pendrive e disco) e **Documentos** (o caderno e todo papel ou objeto de pista já lido, que se reabre quantas vezes quiser). A divisão é só da tela: a mochila é uma só, o número no canto de cada vaga é a tecla que a põe na mão, e a barra de cima diz quantas estão tomadas. Uma tarja verde marca o que está na mão. À direita fica a ficha do escolhido, e embaixo o que está na mão e o que mais se leva; ali passam também os avisos, as falas e as mensagens, que, sendo longos, cobrem por um momento os documentos. Examinar põe o item diante dos olhos, na tela inteira, sobre o andar escurecido, que continua (sem painel nem lista de teclas: o nome e a frase ficam numa legenda no pé, e a fala e os avisos passam no alto): ele gira em degraus, vira e chega perto, e a frase de baixo muda com o lado à vista. Arrastado com o mouse, acompanha a mão (0,6 grau por ponto da janela, mesmo com o cursor fora do item ou parado na beirada) e só o desenho anda de cinco em cinco graus. Girar, virar e aproximar não fazem som; só abrir, fechar, escolher e a primeira vez que aparece um verso com alguma coisa. Alguns só mostram o que importa do outro lado: a chave do depósito tem uma fita colada, o recibo e o crachá esquecido têm um recado atrás, e o cartão de aniversário tem a frente impressa e o dia do bolo no verso. O que está escrito atrás só entra na anotação ao lado do painel depois de virado. Um papel lido pela primeira vez no andar abre nessa mesma tela. As regras estão em `src/world/exam.rs`; o desenho, feito na memória e mandado pelo mesmo rebaixamento dos painéis, em `src/gfx/turntable.rs` e `src/gfx/exam_screen.rs`.

O que é largado fica no chão, ao alcance, e o vilão não recolhe. Quase tudo o que serve está à vista, em cima de um móvel; dos móveis, só 16 abrem, e um ou outro está vazio. Atrás das portas com chave só há o pé de cabra e as impressoras, e por dentro elas abrem sem ela. Com a mochila aberta, os avisos e as mensagens continuam aparecendo.

## Salvamento

O depósito (sul) e a despensa (norte), trancados à chave até ela ser achada, têm cada um uma impressora matricial, que salva a partida com `E`. Não são salas seguras: o vilão entra e procura ali como em qualquer outra. A impressora recusa enquanto ele persegue, procura ou revista; em patrulha ou indo ver um barulho, ela salva. As regras estão em `src/world/salvar.rs`.

O salvamento é o `save.cfg`, ao lado do `settings.cfg`. Um salvamento de uma versão antiga é recusado com um aviso no título. O título ganha **Continuar**, e ficar sem vida volta ao último salvamento da partida ou, sem nenhum, ao último ponto de controle. Um campo novo no estado da partida precisa ser classificado em `src/world/snapshot_tests.rs` (salvo ou não) para o teste compilar.

## Print

`F12` grava, sem pausar nem mexer na partida, três arquivos de mesmo nome em `prints/`, ao lado do `save.cfg`: a tela (`.png`), o texto de estado (`.txt`) e o salvamento daquele instante (`.save`). O `.save` reabre o momento:

```sh
deploy-de-sexta-bevy print <arquivo.save>                  # o jogo, pausado
deploy-de-sexta-bevy fotos --print <arquivo.save> [pasta]  # só a foto, em <pasta>/<nome>-reproducao.png
```

Um print aberto não grava nada: nem o `save.cfg`, mesmo usando uma impressora, nem as opções. Um `F12` dado nele grava outro print.

O `.save` é o salvamento comum até a linha `end`; depois dela vão o vilão (posição, direção, postura e forma), a lente e a câmera de ombro, o esconderijo, a mira, o vermelho do perigo, o tamanho da janela, os gráficos e o visual retrô. Perde-se o que dura poucos segundos ou é de um painel: avisos, legendas e o celular na mão; painel, mochila, exame e planta abertos; porta, gaveta ou passagem no meio do movimento; golpe, recarga, arremesso no ar e ação em andamento; o humor, o alvo e a memória recente do vilão (ele volta em patrulha, com alguns segundos de trégua); o fôlego e o piscar da lanterna e das lâmpadas do teto. Nas fotos a lente é a do print; no jogo, a câmera se ajeita a partir de onde quem joga está. Print de outro andar (`version` antiga) não abre. As regras estão em `bevy/nucleo/src/game/print_file.rs`.

## As falas

As falas vêm de `docs/roteiro.json`, por personagem e momento. As mensagens chegam no celular. Nem tudo o que está no arquivo é dito: `SPOKEN` (`src/world/script.rs`) escolhem as falas do jogo, e cada uma sai no máximo uma vez por partida. Só o jogador fala. As da Portaria aparecem na hora, mesmo com alguém falando; as outras esperam, e somem se o assunto já passou. As legendas trazem o nome de quem fala. As vozes são murmúrios gerados.

## Persianas

As salas com parede de vidro têm a persiana fechada, na parede e na porta: ninguém vê através delas, nem você nem o vilão. Valem como parede e porta comuns, para a vista, os corpos e os tiros.

## Os avisos

A tela só avisa o que não dá para perceber de outro jeito, em poucas palavras e por 2,5 s. O que o som, a imagem, o celular ou o texto da tecla E já contam não vira aviso.

## No escuro

Sem a lanterna só aparecem telas, placas, o celular e as poucas lâmpadas de emergência. A energia acende as que não queimaram. Portas, itens e avisos só respondem com luz: a da lanterna ou a de uma lâmpada por perto. O que brilha sozinho, como as telas, responde sempre. Armários, mesas e disjuntores também, a até 1 m: quem foge com a lanterna apagada consegue se esconder. A pilha dura 300 s; quando acaba, sobra a luz do celular, fraca e curta, que ainda serve para tudo.

## As armas

Nenhuma mata o monstro: elas compram tempo.

| Arma | Como é |
| --- | --- |
| Pé de cabra | na mão, o clique (Espaço, ou o gatilho do controle) dá **um golpe**: 0,52 s, que chega aos 0,18 s. Um aperto durante ele não vale: nada se encadeia. Há três animações (da direita, revés e de cima), sorteadas sem repetir a anterior, e nas regras as três são o mesmo golpe. Durante ele anda-se a 0,6 do passo, em qualquer direção, e não se corre nem se mira. Não é preciso mirar: o corpo se vira para o inimigo mais perto, até 2,8 m, e o golpe pega até 2,15 m, com nada no meio; com o alvo a mais de 1,5 m, o corpo avança até ele enquanto o golpe não chega (a 3 m/s). Todo acerto tem clarão, som, parada, tranco na tela e tranco no alvo. **Nenhum desequilibra**: o golpe não interrompe, não atrasa nem empurra o inimigo. Um golpe que acerta se ouve a 9 m |
| Arma de fogo | na prateleira do armário acorrentado da Vigilância, que só o pé de cabra abre. Só atira mirando (G ou botão direito). Com a câmera automática a mira trava; com a de ombro, não: o tiro sai do olho de quem joga para o que está no ponto do centro da tela. Cada tiro deixa um rastro curto do cano ao ponto atingido. Um revólver de seis câmaras, achado com 4 balas, e três caixas de 4 cartuchos, no almoxarifado, no mostruário e no auditório: 16 ao todo. Um tiro a cada 0,7 s, ouvido a 40 m. Paredes, vidros e portas param a bala |
| Recarga | só com R (`X` no controle), com a arma na mão; vazia, o gatilho só estala e a tela diz a tecla. É bala a bala, 0,3 s cada uma, mais 0,6 s para abrir e fechar o tambor (quatro balas, 1,8 s); espera quem corre ou está com outra coisa na mão |
| Tiro no monstro | se não está firme, ele perde o golpe e recua um passo, e fica firme por 3 s (4 s no confronto): atirar sem parar não o trava. Quatro acertos seguidos (até 5 s entre um e outro; seis, depois do primeiro pendrive) o põem de joelhos por 6 s; depois ele se levanta inteiro |

A arma é um item da mochila: ocupa um espaço e, com a mochila cheia, fica na prateleira. Os cartuchos de reserva são outro: a recarga tira da pilha, e largá-la no meio interrompe a recarga. Um salvamento de antes das pilhas abre com os cartuchos empilhados numa vaga (ou no chão, ao lado, se não houver vaga). Na tela nada conta tiros: só examinando a arma, com o tambor aberto, se vê quantos restam. O modelo dela é um só, `Mesh::gun` (`src/world/arms.rs`; a malha está em `revolver.rs`), na mão, no chão, na mochila e no exame. Quem é pego volta com a arma e os cartuchos do último ponto salvo. Os números ficam em `ArmsTuning` (`src/rules/tuning.rs`). `cargo test --release -p nucleo arms_ -- --include-ignored --nocapture` mostra quanto a arma ajuda cada robô.

## As criaturas menores

O **tipo** de cada uma é dado (`ClothKind` e `cloth_tunings`, em `src/rules/tuning.rs`): dele vêm a velocidade, a caixa do tiro e quantos golpes ou tiros a derrubam. A do escritório é o Glitch Man: 1,6 m/s, nove golpes ou três tiros. O Corrupted Process e o Data Daemon grande estão só previstos, para o ato 2. Os corpos são `glitch.glb` e `daemon_pequeno.glb`, ligados em `role_of` (`bevy/src/personagens.rs`).

Corpos com um monitor no lugar da cabeça. A tela apagada é a de quem está parado; a acesa, a de quem acordou. Nada pisca. São dezesseis, no máximo duas por sala, cada uma no seu lugar, e aparecem conforme os passos de quem joga: a do corredor principal depois do pé de cabra; as do arquivo morto com a energia; as do Mostruário, paradas, de tela apagada, depois do cartão da diretoria; a do Treinamento, depois da escala, quando a porta se abre; os dois do data center antigo, depois do corte do primeiro pendrive. As outras oito se espalham pelos dois andares com a energia, o cartão, a escala e o crachá 2.

- Andam a 1,6 m/s, com metade da vista e do ouvido do monstro, e não passam de 12 m do lugar delas, a não ser com quem joga à vista ou a menos de 5 m. No máximo duas vão atrás de quem joga ao mesmo tempo.
- **As portas:** o Glitch Man abre a que está destrancada: mexe na maçaneta por 1,8 s, com barulho, e a folha leva mais uns 2 s. Trancada, ou segura por quem joga, ela o detém, e ele desiste. O Data Daemon pequeno não abre nenhuma. Nenhum dos dois encosta numa porta fechada: a cabeça a atravessaria.
- O golpe tem 0,9 s de aviso e tira um quarto da vida. No aviso a tela do Glitch Man clareia, com um som, e fica assim até o fim do golpe. Quem cai por uma delas tem um fim próprio.
- Nove golpes do pé de cabra ou três tiros derrubam o Glitch Man. Só um tiro o faz cambalear e perder o braço erguido, no máximo a cada 4 s; o pé de cabra dá um tranco, som e faísca. A que cai não volta até o fim do ato, quando todas se levantam para a fuga. Ela cai para trás, longe de quem bateu. No chão, antes de se levantar, não dá para acertá-la.

- **Data Daemon pequeno:** são dois. Saem da máquina velha depois do corte do primeiro pendrive e da fala, um de cada vez, e caem junto com o monstro; andam a 3 m/s e não batem. O que vê quem joga, até 9 m, para e aponta. A seta leva 1,5 s para travar: até lá, dá para sair da vista dele ou derrubá-lo. Travada, o monstro sabe onde quem joga está, e continua sabendo, mesmo num esconderijo. Acaba quando ele cai (um golpe ou um tiro), quando uma porta, uma esquina ou um móvel corta a vista, ou além de 12 m. As regras estão em `src/world/daemons.rs`.

Os números ficam em `ClothTuning`; as regras, em `src/world/cloths.rs`.

## Ele cresce

O perigo do monstro cresce em quatro etapas neste ato, e nenhuma tira o que ele já fazia. Os números estão em `GROWTH` (`src/rules/tuning.rs`); as regras, em `src/world/crescer.rs`.

| Etapa | Começa | O que muda |
| --- | --- | --- |
| 1 | no início | corre a 3,8 m/s |
| 2 | quando a energia volta | com as luzes, vê ao dobro da distância quem anda de lanterna apagada |
| 3 | com o crachá 2 | corre a 4,0 m/s; a garra desce duas vezes: 0,43 s depois da que errou, vem a esquerda, e ele se vira antes dela. Sair de lado não basta; sair do alcance, sim. No vão de uma porta não há a segunda |
| 4 | no corte de 3 s do primeiro pendrive, com a porta da sala já selada | corre a 4,2 m/s; atrás de alguém, arromba portas. Na luta valem as contas de "O fim do ato" |

- **Porta arrombada:** segura por 1 s, batida ou só fechada, e cai. Não existe mais: não fecha, não bate, e continua no chão depois de abrir o salvamento. Rondando, ele ainda abre portas pela maçaneta. As trancadas à chave continuam fechadas para ele.
- **O corpo** só tem duas formas, e não acompanha as etapas: a primeira até o corte, a segunda dele em diante. `Villain::body` diz qual é, e `bevy/src/etapas.rs` mostra. O tamanho dela conta (`FORMS`): na segunda, um tiro o acerta até 2,75 m de altura, e a varredura alcança 0,64 m mais longe. Os sons também são dela: cascos no lugar dos passos, e o guincho mais grave.
- `cargo test --release -p nucleo escape_at_every -- --ignored --nocapture` mede a fuga nas etapas 1 e 3 e exige ao menos 40%. A etapa 4 só existe na luta do fim, onde não há para onde fugir.

### As vezes em que ele vem

O monstro não ronda a noite toda. Ele vem num momento marcado ou por um barulho alto, e cada vez acaba: passado o tempo dela, se não vê quem joga, vai embora de verdade, fora da vista, e ouvem-se os passos saindo do andar. Segue uma trégua de 3 min e meio, que só um momento marcado quebra. Ele não chega por tempo.

- **Depois da ordem de serviço:** no corredor de serviço, uma linha vermelha em pé no visor da divisa. Some, o manto cai do outro lado, e ele se refaz do lado de cá. É a primeira vez da noite. Quem religa a energia sem olhar para lá não a vê mais.
- **Quando a luz volta:** ele vem pela copa, vendo mais longe.
- **Ao pegar o crachá 2 no ponto:** o susto. 0,7 s depois, ele aparece no meio do RH, fora do caminho da porta, grita e fica 1,4 s de braços erguidos; depois caça. Nenhum golpe começa antes de 2,9 s. A vez acaba quando ele é despistado e desiste de procurar, e vem a trégua. Uma vez por partida (`world/susto.rs`); a câmera continua com quem joga.
- **Quando a saída volta a trancar:** a recepção se apaga por fileiras (`scenes.rs`), e ele vem pelo corredor principal. As luzes não voltam neste ato.
- **No segundo pedaço da chave:** só se ouvem os passos dele, pela galeria, que se aproximam e param do outro lado da parede. Ninguém aparece.
- **No terceiro pedaço da chave:** ele vem até o data center antigo.
- **No primeiro pendrive:** ele está lá, troca de corpo no corte e luta até cair.

Com um painel, um papel, a planta ou um exame aberto, nenhuma dessas começa; a máquina velha é a exceção. Se ele já está no andar, ler não protege.

| Barulho | O que acontece |
| --- | --- |
| tiro | ele chega ao lugar em uns 15 s |
| disco ou momento errado, alavanca errada, coisa arrombada | vem conferir em uns 30 s, e vai embora se não acha ninguém |
| porta batida, objeto atirado, corrida, golpe de pé de cabra | só importa com ele no andar |
| senha ou cabo errado | nada: a senha só é recusada, e o cabo só não acende a porta |
| qualquer um, na trégua | os passos se aproximam, param e se afastam |
| qualquer um, antes da primeira vez | os passos no teto param e mudam de rumo |

Fora o susto do crachá, ele sempre se refaz fora da vista, com o aviso de som. O tempo está em `src/rules/ondas.rs`, os números em `WaveTuning`, de onde ele vem em `src/world/visitas.rs`, e os passos sem ele em `src/world/passos_dele.rs`. `cargo test --release -p nucleo medida_da_presenca -- --ignored --nocapture` mede quanto da noite ele passa no andar.

**O vislumbre** (`src/world/vislumbre.rs`): atrás do vidro fosco da sala da chave, a sombra dele passa em 4 s, e os passos sobem. É só cena: não conta como visita. Começa com `Office::begin_glimpse(sala)`, que ainda ninguém chama.

## Onde está cada coisa

| Pasta | Conteúdo |
| --- | --- |
| `src/rules/` | regras puras: sentidos, bateria, patrulha, diretor de tensão, missões, a cabeça do vilão e o que ele aprende |
| `src/world/` | o andar, os móveis e os personagens gerados por código, a sombra calculada ao abrir, colisão, navegação, jogador, vilão, robôs que jogam e a simulação sem janela |
| `src/audio/` | leitura das gravações e o misturador: eco, distância, paredes e lados |
| `src/gfx/` | as telas (celular, papéis, planta, painéis, mochila, exame), a fonte e as texturas pintadas por código |
| `src/high/` | texturas finas, corpos e detalhes dos móveis |
| `src/game/` | menus e fluxo, opções e salvamento em arquivo, as cenas das fotos e das medições |

## Como gasta pouco

- **Simulação:** dá sempre 60 passos por segundo, para o jogo ser o mesmo a 30 ou a 60 quadros.
- **Vilão:** o que há na frente dos olhos dele é conferido 15 vezes por segundo; distância, ângulo, luz e captura contam em todos os passos. Na perseguição, a rota é refeita 4 vezes por segundo.
- **Sons:** as gravações são lidas de dentro do próprio programa enquanto tocam. Eco e abafamento são calculados na hora, só para o que está soando.
- **Móveis:** cada um é feito uma vez por tipo e desenhado onde aparecer. As texturas são pintadas por código, e a sombra entre as peças é calculada ao abrir, com os processadores que houver.

## Números do vilão e da luz

- **Fuga:** corre-se uns 12 segundos por vez (veja "O fôlego"). Na perseguição, o vilão para 0,4 s antes de correr, corre a 3,8 m/s no começo (o jogador, a 4,6; veja "Ele cresce"), enxerga até 10 m e, sem ver você, ainda segue o rastro por 6 s antes de desistir. Correr em linha reta quase nunca salva: é preciso sair da vista e se esconder.
- **Lanterna:** com ela, o vilão vê você a 10,9 m em vez de 7,5 (10,5 m sem pilha); correndo com ela acesa, a 17,4 m, até a perseguição começar.
- **Som das lâmpadas:** zumbem só as três mais próximas e estalam no máximo três ao mesmo tempo.
