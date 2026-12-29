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
| WASD e mouse | andar e olhar |
| Shift, dos dois lados | correr |
| Ctrl, dos dois lados, ou C | agachar: um toque abaixa e outro levanta, ou segurando (em Opções) |
| G segurado, ou o botão direito do mouse, com a arma, em terceira pessoa | mirar: trava no vilão se o vê, anda devagar, de lado e de ré; sem alvo, A e D viram o corpo |
| E | usar portas, esconderijos, computador, totem, ramais e disjuntores; abrir os painéis e ler os papéis; guardar na mochila o que está solto; na mochila, examinar o item escolhido; passar para a próxima fala; confirmar nos menus |
| Ctrl ou C + E | entrar embaixo de qualquer mesa |
| Espaço ou botão esquerdo do mouse | usar o que está na mão: borrifar o extintor (segurando), enfaixar um ferimento com o curativo, arremessar a caneca ou o grampeador |
| R | arremessar a caneca ou o grampeador; na mochila, largar no chão |
| Espaço ou botão esquerdo do mouse, com a arma do final | atirar, fora do esconderijo; aí só R arremessa |
| Q | bater a porta aberta ao lado, sem precisar olhar para ela |
| F | lanterna |
| Tab | tirar o celular do bolso e guardar. Ele abre na tela inicial, com três ícones: Fazer, Mensagens e Lanterna. Setas escolhem, `E` ou Enter abrem, Esc volta (da tela inicial, guarda); o mouse aponta e clica. O jogo continua: anda-se devagar, sem correr e sem lanterna, e com ele na mão o `E` é da tela |
| M | abrir e guardar a planta de papel do andar, depois de achá-la caída no corredor principal, perto do depósito; `Z` troca de ala, `X` volta para a ala em que você está e Esc guarda. O jogo continua: anda-se devagar e sem correr |
| B | abrir e fechar a mochila (o inventário); o jogo continua. Setas ou mouse escolhem, E ou Enter examina, Espaço põe na mão, R larga |
| Setas, V, Z e X, examinando um item | girar em degraus de 5 graus (ou arrastando o mouse de qualquer ponto da tela), virar ao contrário, aproximar e afastar (ou a roda do mouse); E ou Esc guarda. Nada disso aparece escrito: na tela só há o item, a legenda dele no pé e um `Esc` pequeno no canto, que também se clica |
| 1 a 4 | pôr na mão o que está naquele espaço, ou guardar |
| Esc | sai do painel aberto; pausa; fecha as opções |
| WASD ou setas, com um painel aberto | escolher no painel; `E` age. O jogo continua |
| Setas, WASD ou mouse | escolher nos menus e mover as barras das opções |

## Despistar o vilão

| Jeito | O que faz | Limite |
| --- | --- | --- |
| Arremessar | São só seis coisas no andar, duas por ato. O vilão vai ver o que caiu. A caneca se ouve a 15 m e quebra; o grampeador, a 11 m, e dá para pegar de novo | ele recolhe o grampeador que foi investigar, no chão ou num móvel; se acertar nele, ele sabe de onde veio |
| Bater a porta | Segura o vilão por 3 s, se ele estiver do outro lado | a mesma porta só segura de novo depois de 30 s; quando ela abre, ele procura você como se tivesse acabado de perdê-lo de vista; faz barulho a 8 m |
| Disjuntor | São 8, um por setor. Apaga as luzes por 25 s, e ele enxerga metade da distância | não vale com a lanterna acesa; descansa 45 s, ou 20 s se o setor tiver fusível; faz barulho a 6 m |
| Embaixo das mesas | Qualquer mesa serve, agachado | a frente é aberta: a até 2,6 m, de frente e olhando para lá, ele vê você e vai tirá-lo dali |

## O andar

O mapa do jogador é uma planta de papel (`src/world/paper_map.rs` e `src/gfx/paper.rs`). As paredes saem de `WALLS` e `DOORS`: mudou o andar, mudou a planta. Ela começa só com o impresso; o jogador anota à mão o que descobre: X na porta que tentou e continua trancada, seta dupla na que atravessou, sombreado a lápis na sala em que entrou, dois riscos na que revistou e não tem mais nada, visto no objetivo feito, `?` onde procurar um papel pedido. Os quatro objetivos vêm circulados desde o começo, e o próximo passo leva marca-texto. O que ele descobriu antes de achá-la já aparece anotado. As letras vêm de `assets/fonts/papel/`, geradas por `tools/generate_paper_letters.py`.

A planta aprovada está em `docs/mapa-aprovado.json`, em metros, com o norte para cima: três atos separados por portas corta-fogo (desenho v5). Ao sul, as mesas, o RH, a TI, o jurídico, o depósito e o banheiro; no centro, a recepção, os servidores e o auditório; ao norte, cinco salas de vidro, a copa, a cozinha e a despensa. Testes comparam o andar construído com o desenho e conferem que se chega a pé a todos os lugares. Nenhuma mesa nem setor tem nome escrito no cenário. O mapa do celular mostra só as áreas já visitadas, com os nomes, onde você está e para onde olha, e rola quando o andar não cabe nele; no incêndio, também o trecho que fecha o caminho.

## A missão

1. Sabotar o que o vilão usa: três das quatro, com o quadro geral obrigatoriamente entre elas. Cada uma é um painel em close, com o tempo correndo, e a resposta está em papéis pelo andar, sorteada a cada partida:
   - quadro geral (parede oeste da copa): subir as alavancas na ordem rasgada em três pedaços;
   - rede (servidores): ligar os cabos como no diagrama;
   - ponto e e-mail (relógio de ponto do RH): senha partida em dois papéis;
   - telão (auditório): senha num post-it.

   Errar faz o mesmo barulho de uma sabotagem. Os detalhes estão em [`docs/superpowers/specs/2026-12-26-puzzles-design.md`](../docs/superpowers/specs/2026-12-26-puzzles-design.md).
2. A caixa vermelha do corredor principal abre: pegar a pistola e derrubar o vilão.
3. Pegar o crachá no bolso dele. O escritório começa a pegar fogo.
4. Correr até a escada, ao lado da Recepção, e usar o crachá. É o único final.

O fogo avança trecho por trecho e fecha um caminho, mas sempre deixa outro que dá tempo de percorrer. Nenhum número conta o tempo: o alarme bate cada vez mais depressa até ele chegar à saída, e nos últimos 10 s sobe de tom e a tela pisca com ele. O calor se vê no vermelho da imagem e se ouve na tosse. Ficar nele por 1,5 s é o fim: volta-se ao último salvamento da partida; sem nenhum, ao último ponto de controle ou, antes dele, ao começo. No trecho que fecha o caminho, passar de 1,2 m para dentro mata em 0,25 s: não dá para atravessar correndo. O elevador não funciona. Os números ficam em `FireTuning` (`src/rules/tuning.rs`), e `cargo test --release -p nucleo fire_ -- --include-ignored --nocapture` mostra quanto tempo sobra.

## Alas e trancas

O andar abre aos poucos. Nenhuma luz diz que uma porta está trancada: ao tentar, a maçaneta trava, o jogador diz por quê uma vez e a planta ganha o X. O crachá do jogador está bloqueado: apagar o ponto imprime um crachá provisório, que abre o corta-fogo do corredor principal. Derrubar a rede solta as fechaduras eletrônicas da ala norte. Duas portas são barradas e abrem só por um lado (atalhos de volta). O depósito e a despensa pedem chave, e o pé de cabra, que fica no depósito, força os armários emperrados. O vilão não tranca porta nenhuma: o costume que ele tinha está desligado em `HE_LOCKS_DOORS` (`src/world/locks.rs`). Detalhes e planta em [`docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md`](../docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md).

## O vilão por estágios

Ele muda a cada sabotagem (o telão, que é a opcional, não conta) e nenhum costume some. Nada anuncia um estágio: percebe-se pelo que ele faz.

| Depois de | Ele passa a |
| --- | --- |
| primeira | lembrar todo esconderijo onde achou o jogador, ou de onde o viu entrar ou sair, e revistar ao passar a 6 m (a lembrança expira em 3 minutos, contados da última vez que achou o jogador ali); conferir a porta que viu fechada e achou aberta, entrando na sala e fechando ao sair |
| segunda | ir ao disjuntor do setor que o jogador apagou, e religar se chegar a tempo; no segundo arremesso ouvido em menos de 60 s, ir ao lugar de onde ele saiu |

Nada disso vale numa perseguição nem no confronto. Voltar ao ponto de controle devolve o que ele sabia naquele momento.

Com ele a menos de 15 m, o celular chia, no bolso ou na mão, através das paredes; a 4 m é o mais alto. O chiado não diz a direção, o vilão não o ouve e ele para quando o vilão cai. Os números ficam em `StageTuning` (`src/rules/tuning.rs`), e as regras em `src/rules/estagios.rs`.

## O golpe

O monstro não agarra: ergue a garra, avisa, dá um passo à frente e golpeia. Só golpeia quem está perseguindo, e nada na tela avisa: é o manto que sobe, os dedos que estalam e o corpo dele.

| Momento | Como é |
| --- | --- |
| Aviso | 0,6 s com a garra no alto. Começa a 1,8 m, sem nada no meio, ou antes se o jogador vem correndo na direção dele (ele conta com 0,5 s do passo). Contra quem está parado, ele se planta; atrás de quem corre, ainda avança nos primeiros 0,3 s (no confronto, 0,4 s) |
| Direção | acompanha o jogador por 0,4 s e trava nos últimos 0,2 s |
| Passo | nesses 0,2 s o corpo anda até 0,69 m na direção travada, ou até a garra chegar ao jogador. Atrás de quem corria ele não freia, e o passo vai a 0,95 m; no confronto é um bote de até 1,5 m |
| Alcance | a garra chega a 1,23 m do meio dele, e pega o corpo do jogador a 1,51 m. Com o passo, 2,2 m, num arco de 60 graus |
| Acerto | tira metade da vida, empurra e deixa sem controle por 0,4 s. Ele fica parado por 2 s e só avisa de novo 3,5 s depois |
| Erro | a garra crava no piso, e ele leva 0,9 s para soltá-la e se pôr de pé |
| No vão de uma porta | o braço erguido não cabe: com o mesmo aviso, a garra recua à altura do peito e sai numa estocada. Vale quando ele está no vão ou quando há um vão entre ele e o jogador |
| O que protege | sair da frente, uma porta fechada no meio (até fechada durante o aviso), um móvel que impeça o passo dele (ele dá a volta), a sala segura e um tiro que acerte durante o aviso. Agachar, apagar a luz ou ficar parado não protegem |
| No esconderijo | só golpeia se viu o jogador entrar ou se abriu para revistar; o jogador é tirado de lá, e o esconderijo não quebra |

Parado há 0,5 s e com a luz apagada, fora de uma perseguição, o jogador só é achado a 1 m. O celular na mão, um painel aberto ou uma ação em andamento contam como movimento.

O monstro é mudo: não fala nem manda mensagem. Ouvem-se os passos, o manto, a garra e as portas em que ele bate; antes de revistar um esconderijo, os dedos dele estalam. Ele não carrega luz nenhuma.

Com `rollback_confirmed`, ele trava por 0,4 s a cada 3,5 s, e a perseguição cai de 3,9 para cerca de 3,5 m/s em média. Se a garra estiver no alto, o golpe só atrasa.

As regras estão em `src/world/strike.rs` e os números em `StrikeTuning` (`src/rules/tuning.rs`). `cargo test --release -p nucleo escape_ -- --include-ignored --nocapture` mede as fugas.

## A vida

O jogador tem vida, em quatro quartos, e nada na tela a conta: ferido, ele respira pesado e a imagem perde parte da cor. Ela não volta sozinha.

| O quê | Como é |
| --- | --- |
| Golpe | tira metade: dois matam. O segundo derruba o jogador em 0,9 s; o monstro solta a garra e se curva por cima, e a noite acaba 2,9 s depois do golpe. Nesse tempo nenhuma tecla vale |
| Curativo | gaze e faixa: cada um devolve metade da vida. São seis na noite, e nenhum volta: quatro soltos no andar e um em cada caixa de primeiros socorros |
| Enfaixar | 3 s parado, com as duas mãos ocupadas. Andar, apertar `E` ou levar um golpe larga; o curativo não se perde, e recomeça do zero. Sem ferimento, ele não se gasta. Conta como movimento para quem procura o jogador no escuro |
| Caixas de primeiros socorros | uma na parede leste da recepção e uma na cozinha, ao lado da porta. `E` abre e leva o curativo; com a mochila cheia, ele fica lá |
| Fogo | mata como antes, sem passar pela vida |

Os números ficam em `LifeTuning` (`src/rules/tuning.rs`). As medições de antes e de depois estão em [`artifacts/vida/relatorio.md`](../artifacts/vida/relatorio.md).

## A mochila

São quatro espaços. Lanterna, celular e o que é da missão ficam nos bolsos. Só funciona o que está na mão.

| Coisa | Para que serve | Limite |
| --- | --- | --- |
| Extintor | apaga um trecho do fogo, até o que fecha o caminho | 6 s de carga; 1,4 s por trecho, que volta a queimar depois de 12 s |
| Fusível | no disjuntor, religa as luzes do setor: você enxerga sem lanterna, e o vilão enxerga você melhor | uma vez |
| Curativo | devolve metade da vida; não deixa mais rápido | 3 s parado; quatro no andar e dois nas caixas |
| Chave | abre a sala 1; vai direto para o bolso | não se gasta |
| Pé de cabra | força armário ou gaveta emperrada | faz barulho; o vilão ouve |
| Caneca e grampeador | arremessar | ver abaixo |

A mochila aberta é o inventário inteiro: os quatro espaços, o que há de examinável nos bolsos (chaves e crachás) e, numa segunda fileira, todo papel ou objeto de pista já lido, que se reabre quantas vezes quiser. À direita fica a ficha do escolhido. Examinar põe o item diante dos olhos, na tela inteira, sobre o andar escurecido, que continua (sem painel nem lista de teclas: o nome e a frase ficam numa legenda no pé, e a fala e os avisos passam no alto): ele gira em degraus, vira e chega perto, e a frase de baixo muda com o lado à vista. Arrastado com o mouse, acompanha a mão (0,6 grau por ponto da janela, mesmo com o cursor fora do item ou parado na beirada) e só o desenho anda de cinco em cinco graus. Girar, virar e aproximar não fazem som; só abrir, fechar, escolher e a primeira vez que aparece um verso com alguma coisa. Alguns só mostram o que importa do outro lado: a chave do depósito tem uma fita colada, o recibo e o crachá esquecido têm um recado atrás, e o cartão de aniversário tem a frente impressa e o dia do bolo no verso. O que está escrito atrás só entra na anotação ao lado do painel depois de virado. Um papel lido pela primeira vez no andar abre nessa mesma tela. As regras estão em `src/world/exam.rs`; o desenho, feito na memória e mandado pelo mesmo rebaixamento dos painéis, em `src/gfx/turntable.rs` e `src/gfx/exam_screen.rs`.

O que é largado fica no chão, ao alcance, e o vilão não recolhe. Atrás das portas com chave não há nada da missão, e por dentro elas abrem sem ela. Elas destrancam quando a arma sai da caixa, para o crachá nunca ficar preso com o vilão lá dentro. Com a mochila aberta, os avisos e as mensagens continuam aparecendo.

## Salas seguras e salvamento

O depósito (sul) e a despensa (fundo), trancados à chave até ela ser achada, são salas seguras: o vilão não entra, não vê nem ouve quem está dentro e desiste na porta, onde espera 4 segundos antes de ir embora. Em cada uma há uma impressora matricial, que salva a partida com `E`, e um baú de 8 lugares, o mesmo nas duas (`W`/`S` escolhe, `A`/`D` troca de lado, `E` passa a coisa, `B` fecha). Depois de pegar a arma não se salva mais.

O salvamento é o `save.cfg`, ao lado do `settings.cfg`. Um salvamento do andar antigo é recusado com um aviso no título. O título ganha **Continuar**, e ficar sem vida volta ao último salvamento da partida ou, sem nenhum, ao último ponto de controle. Um campo novo no estado da partida precisa ser classificado em `src/world/snapshot_tests.rs` (salvo ou não) para o teste compilar.

## As falas

As falas vêm de `docs/roteiro.json`, por personagem e momento. As mensagens chegam no celular. Nem tudo o que está no arquivo é dito: `SPOKEN` (`src/world/script.rs`) escolhem as falas do jogo, e cada uma sai no máximo uma vez por partida. Só o jogador fala. As da Portaria aparecem na hora, mesmo com alguém falando; as outras esperam, e somem se o assunto já passou. As legendas trazem o nome de quem fala. As vozes são murmúrios gerados.

## Portas de vidro

As salas com parede de vidro têm porta de vidro. Fechada, ela é como a parede ao lado: o vilão enxerga você através dela, e você a ele. Continua segurando corpos, tiros e parte do som, e bater a porta ainda o atrasa, mas não esconde. As outras portas são de madeira e tapam a visão.

## Os avisos

A tela só avisa o que não dá para perceber de outro jeito, em poucas palavras e por 2,5 s. O que o som, a imagem, o celular ou o texto da tecla E já contam não vira aviso.

## No escuro

Sem a lanterna só aparecem telas, placas, o celular e poucas lâmpadas. Portas, itens e avisos só respondem com luz: a da lanterna, a de uma lâmpada por perto ou a do fogo. O que brilha sozinho, como as telas, responde sempre. Armários, mesas e disjuntores também, a até 1 m: quem foge com a lanterna apagada consegue se esconder. A pilha dura 300 s; quando acaba, sobra a luz do celular, fraca e curta, que ainda serve para tudo.

## O confronto

| No confronto | Como é |
| --- | --- |
| Vilão | espera 2 s e vem de onde estiver, sempre sabendo onde você está, também nos esconderijos e na escada. Cada acerto o para por 0,45 s e o deixa mais rápido |
| Tiro | 4 tiros por carga, um a cada 0,7 s; paredes, vidros e portas param a bala. Não há mira na tela: em terceira pessoa o tiro vai no alvo travado ou, sem mirar, perdoa 12 graus |
| Vida dele | nada na tela mostra. Vê-se nele: sangra, corre mais e, a certa altura, cai de joelhos por 2 s, a hora de recarregar |
| Recarga | 7 caixas de munição pelo andar, que não brilham: a tela diz a distância da mais próxima quando a arma está vazia. Basta passar por cima. Voltam depois de 15 s |
| Ser atingido | vale a vida, como no resto da noite: o primeiro golpe tira metade |

O sangue são no máximo 44 gotas e uma poça. Os números ficam em `ShowdownTuning` (`src/rules/tuning.rs`). `cargo test --release -p nucleo showdown_ -- --include-ignored --nocapture` mostra quantas lutas os robôs vencem.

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

- **Fuga:** correr não cansa. Na perseguição, o vilão para 0,4 s antes de correr, corre a 4,2 m/s (o jogador, a 4,6), enxerga até 10 m e desiste 1,3 s depois de perder você de vista. Correr em linha reta quase nunca salva: é preciso sair da vista e se esconder.
- **Lanterna:** com ela, o vilão vê você a 10,9 m em vez de 7,5 (10,5 m sem pilha); correndo com ela acesa, a 17,4 m, até a perseguição começar.
- **Som das lâmpadas:** zumbem só as três mais próximas e estalam no máximo três ao mesmo tempo.
