# Lote 2: o monstro e as defesas

Executável: `bevy/target/release/deploy-de-sexta-bevy`, neste worktree. `./test.sh --tudo` e clippy passam (84 testes do Bevy, 622 das regras). **Ninguém ouviu os sons novos nem jogou com as mãos**: os sons foram conferidos por duração, envelope e espectro, e o resto por teste, robô e foto.

## O que mudou

| Item | Como ficou |
| --- | --- |
| Esconder (10) | Cada esconderijo vale uma vez. Ao perder quem joga, ele abre todos os que ficam a até 6 m dali e olha embaixo das mesas |
| Fôlego (11) | 6 s correndo, 5 s para recuperar. Só se nota pela respiração e pelo passo. Quem esgota volta a correr com um terço |
| Teleporte (12) | 90 s sem perceber ninguém e mais de 25 m de caminho: refaz-se de 12 a 15 m, fora da vista, com 3 s de som, no máximo a cada 2 min |
| Garra (21) | 1,8 m, aviso de 0,6 s, metade |
| Investida | de 4 a 7 m, aviso de 0,8 s, metade; errando, bate na parede e fica 1,5 s atordoado |
| Varredura | ao lado ou atrás, até 1,5 m, aviso de 0,4 s, um quarto |
| Estilhaço (23) | até 12 m, a fenda se acende por 1 s, um quarto; móvel, quina e porta seguram; nunca contra quem corre |
| Esquiva (24) | **Alt com WASD**: 1,6 m para o lado, o golpe em curso erra, um terço do fôlego |
| Arremesso | caneca ou grampeador nele durante o aviso cancela o golpe e se gasta |
| Celular | cabe inteiro em qualquer sala (commit 7142272) |

A tecla está na tela de teclas e nos dois README. Fotos dos avisos e do estilhaço em `golpes/`; do celular, em `celular/`.

## A garra que errava quem estava parado

Havia duas causas, e nenhuma era a animação:

1. **Ele avisava de longe demais.** O aviso começa contando com meio segundo do passo de quem vem na direção dele: até 4,1 m, se vem correndo. Avanço, passo e braço somam uns 3,7 m. Quem parava quando a garra subia via o golpe passar no vazio.
2. **Ele só conferia o primeiro 0,69 m do chão.** Um móvel ou uma quina no resto do caminho o segurava, com a garra já no alto.

Agora ele só avisa de onde alcança quem parar naquele instante, com o caminho todo livre. Medido em pontos sorteados do andar inteiro, junto de móveis e quinas e com ele virado para qualquer lado:

| Garra e varredura, 400 golpes por caso | Erravam antes | Erram agora |
| --- | --- | --- |
| Vem andando e para | 27 (7%) | 0 |
| Vem correndo e para | 53 (13%) | 0 |
| Parado desde antes, de pé ou agachado | 0 | 0 |

Os "0" de parado desde antes descontam medições que acabaram no meio do golpe. Investida e estilhaço também não erram. Depois do conserto, 13 sementes (mais de 57 mil golpes) não deram um erro. O teste que fica é `blows_never_miss_whoever_stands_still`.

## Os robôs

Vitórias em 48 noites:

| Robô | Antes do lote | Regras de antes, robô de agora | Lote 2 |
| --- | --- | --- | --- |
| sabe | 39 | 44 | 45 |
| faz o rollback | 38 | 41 | 43 |
| perdido | 34 | 41 | 41 |
| perdido, sem o monstro | 48 | 48 | 48 |
| correndo com luz | 3 | 3 | 2 |
| sabe, 3ª pessoa | 35 | 44 | 45 |
| perdido, 3ª pessoa | 30 | 44 | 40 |
| perdido, sem o monstro, 3ª pessoa | 48 | 48 | 48 |
| correndo com luz, 3ª pessoa | 1 | 1 | 0 |

**A coluna do meio é a comparação justa**, porque o robô aprendeu a jogar melhor. Com o mesmo robô, a dificuldade ficou igual: 214 vitórias em 240 antes e 214 depois. O robô do Bevy foi de 46 para 68 noites vencidas em 72, também por jogar melhor.

O que derrubava os números no meio do trabalho era o robô, não o jogo: com o robô antigo e só a regra dos esconderijos, "sabe" vencia 2 de 48. Ele aprendeu a:

- não se esconder a menos de 7,5 m de onde foi visto, nem voltar a um esconderijo usado;
- entrar no armário que escolheu, e não no vizinho, quando estão em fila (só em terceira pessoa);
- fugir por onde some da vista, em vez de só para longe;
- esquivar-se enquanto há fôlego.

| Fugas, de 186 | Antes | Agora |
| --- | --- | --- |
| foge correndo | 56% | 59% |
| foge batendo portas | 74% | 74% |
| corre em linha reta | 1% | 1% |
| parado, ou andando em linha reta | 0% | 0% |

Nenhum limite baixou e nenhuma semente mudou. Três medidas mudaram de forma:

- as fugas começam com um quarto da vida, porque os golpes novos tiram um quarto e "a um golpe do fim" passou a ser isso;
- quem foge agora se esquiva;
- a comparação com a velocidade antiga corre sem limite de fôlego, que é o que ela mede.

Dois testes de espera ganharam tempo: 10 para 20 s e 20 para 45 s, porque ele revista mais lugares.

## Diferente do decidido

- **Em campo aberto, parado ou agachado a menos de 3 m, ele sempre vê.** Atrás de um móvel, continua 1 m.
- **A investida para depois de 14 m** se não houver parede, e também o deixa atordoado.
- **Ele só se refaz em outra zona do andar**, para não surgir na mesma sala.
- **A tira aponta para onde quem anda vai estar.** Parar ou voltar faz errar.
- **Investida e estilhaço descansam 10 e 8 s**, com ao menos 3 s entre um e outro. O pedido não dizia.
- **No confronto com a arma só há a garra.** Os golpes de longe o deixavam parado como alvo (mãos ruins venciam 87%; agora 71%, antes 69%). Essa luta não abre no jogo de hoje; o lote 3 decide.

## O que o dono deve olhar jogando

1. Parar na frente dele, vindo de uma corrida: tem de apanhar.
2. Se cada aviso se entende a tempo, sobretudo a varredura (0,4 s) e o estilhaço a mais de 10 m.
3. Os 14 sons novos: volume e se cada golpe se distingue de ouvido.
4. Se Alt é bom na mão. Em alguns ambientes o Alt com o mouse é do gerenciador de janelas.
5. Se a falta de fôlego se percebe sem barra.
6. Esconder-se no armário mais próximo depois de ser visto: agora ele abre.

## Sugestão e pendências

- **Sugestão, não aplicada:** a esquiva quase se sustenta sozinha. Quem só se esquiva evita 97% dos golpes, porque o terço gasto volta em 1,7 s. Se ficar fácil, o número a mexer é uma pausa de cerca de 1 s antes de o fôlego começar a voltar.
- Arma, pé de cabra, criaturas menores e escada ficaram de fora, como pedido.

## Retorno do lote 2

Executável recompilado em `bevy/target/release/deploy-de-sexta-bevy`. `./test.sh --tudo` (82 testes do Bevy, 629 das regras) e clippy passam.

O que o dono pediu depois de jogar. Onde esta seção contradiz o texto de cima (esquiva, arremesso como defesa, `Alt`, a sugestão de pausa no fôlego), vale esta.

| Pedido | Como ficou | Commit |
| --- | --- | --- |
| Som ofegante | Os ofegos repetidos saíram. Fica uma respiração só, de 0,4 s, ao esgotar o fôlego. A de quem está ferido não mudou | 6811b7f |
| Esquiva | Saiu, com a tecla `Alt` | d4274e5 |
| Arremesso como defesa | Saiu. Arremessar para distraí-lo continua | 848a46e |
| Primeira pessoa | Saiu, com a tecla `V`, as mãos diante dos olhos e a sensibilidade do mouse, que só servia para olhar | 5c2d9b0 |
| Computador usado agachado ao lado | Computador, terminal do RH e servidor antigo só de pé e de frente. Abaixar fecha o painel. Agachado de frente, a tela diz "Fique em pé para usar" | 84ce775 |
| Notebook | É um computador de mesa: gabinete, monitor com pé e teclado solto, também na tela de perto | 57e28b2 |
| Grunhido | O laço grave deu lugar a 9 gravações falhadas, cinco para a ronda e quatro para quando ele está mais quebrado | 2f8f977 |
| Curativo | Som novo, em ordem: papel rasgado duas vezes, fita, três voltas de pano, aperto e respiração | 90fd57a |
| Luz nas costas dele | Ele se vira | 819d185 |
| Desiste cedo | Vai até onde viu você por último | 819d185 |
| Roda a mesa sem fim | Percebe a volta e corta pelo outro lado, ou atira por cima | 819d185, d1b497b |

Fotos em `retorno/antes` e `retorno/depois`: o computador, a tela dele e as opções.

**Ninguém ouviu os sons.** O grunhido foi conferido por duração (1,5 a 2,3 s), volume e espectro, e em 8 noites simuladas: 20 a 27 por noite inteira, 12 a 19 deles audíveis, um a cada 37 a 60 s. O curativo antigo era um chiado de 3,05 s com quase metade da energia acima de 2 kHz; o novo tem 3,30 s, é 7 dB mais baixo e tem 13% ali.

### Primeira pessoa

- Opções e salvamentos antigos abrem: o que era dela é ignorado e o resto vale. Há um teste para cada arquivo.
- Os avisos diziam "Segure" para a porta da escada e as esperas do rollback. Um toque já bastava, então a palavra saiu. Outro toque larga.
- Os testes que olhavam pelas duas câmeras ficaram só com a mão. Saíram os que só verificavam a primeira pessoa.
- **A troca mostrou um defeito que já existia:** o grampeador podia parar no vão de uma porta ou ao lado de um armário, e `E` era sempre da porta ou do armário. Aconteceu em 14 de 1.500 arremessos; agora em nenhum (afeae0b).
- **O confronto com a arma é mais fácil na câmera de hoje do que o teste dizia.** O tiro perdoa 12 graus, e o erro de mouse do robô de mãos ruins cabia todo aí: ele vencia 100% das lutas. Troquei o erro pelo de quem vira o corpo em oito direções, e ele vence 42%, dentro do limite de sempre (35 a 75%). Quem mira bem vence 100%. Essa luta não abre no jogo de hoje; o lote 3 decide (3849efd).
- O teste da noite pelo teclado joga sem mouse, como o jogo.

### As três causas da caçada

1. **Luz nas costas.** Ele só via num cone de 100° à frente. A luz aumentava o alcance dentro do cone e, atrás, só contava quem estivesse a 1,4 m. Agora, luz a até 7,5 m o faz virar e perseguir em 0,4 s; de 7,5 a 13 m, ele vem ver depois de 0,9 s.
2. **Desistência.** As 19 perseguições medidas acabaram pelo relógio, 1,3 s depois de perder a vista, sem ele chegar ao último lugar. Agora 21 de 25 acabam lá, com 4,2 s sem ver (mediana).
3. **Volta na mesa.** O estado era o de **conferir barulho**, por até 25 de cada 30 s: no escuro ele enxerga metade, mas ouve a corrida a 14 m, e ia sempre ao ponto do último passo. Na perseguição, a garra saía do outro lado da mesa e não alcançava.

Rodando 32 móveis por 30 s, 6 vezes cada:

| Sem levar golpe | Antes | Agora |
| --- | --- | --- |
| ele vê quem roda | 23 de 192 | 3 de 192 |
| ele começa de costas | 48 de 192 | 23 de 192 |

Cinco testes novos falham no código antigo. O sexto, de quem empurra uma parede, protege contra um erro da minha primeira versão.

### Os robôs, em 48 noites

Mesmas sementes, nenhum limite baixado.

| Vitórias | Fim do lote 2 | Sem esquiva e arremesso, robô antigo | O mesmo jogo, robô de hoje | Agora |
| --- | --- | --- | --- | --- |
| Sabe onde tudo está | 45 | 37 | 43 | 41 |
| Faz o rollback | 44 | 32 | 34 | 35 |
| Perdido | 40 | 32 | 44 | 36 |
| Perdido, sem o monstro | 48 | 48 | 48 | 48 |
| Correndo com luz | 0 | 1 | 4 | 0 |

O robô também foi corrigido: ele recuava bem na linha da investida. Por isso a comparação justa é entre as duas últimas colunas. Nela o monstro novo tira 9 vitórias em 144 noites (121 para 112), quase todas de quem ainda não sabe onde os objetos estão. Nada foi afrouxado para compensar.

| Fuga que dá certo | Fim do lote 2 | Agora |
| --- | --- | --- |
| Só correr | 59% | 56% |
| Correr e bater a porta | 74% | 55% |
| Golpes evitados recuando como gente | 68% | 68% |

Parte da queda de quem bate a porta vem da câmera: a medida antiga era na primeira pessoa. Com a caçada nova e ainda nela, eram 61%.

### O que olhar jogando

1. O grunhido e o curativo, de ouvido.
2. Se ele ficou difícil demais: virar com a luz e persistir pesam mais para quem ainda procura os objetos.
3. Rodar uma mesa redonda de 2 m: é onde ele mais demora a acertar.
4. Usar o computador vindo dos lados: ele pede para ficar de frente.

Pendência antiga, não mexida: nas fotos `n-02-escada-*`, a câmera fixa da escada não mostra o corpo de quem joga. Já era assim nas fotos de `artifacts/partida`.

## Enigma do rollback

A lista de versões saiu. No lugar está a proposta 1, "O que o mantém de pé": achar as três máquinas marcadas, puxar o cabo de cada uma, e a velha recomeça sozinha. As regras estão em `rust/README.md`; as fotos de cada máquina, certa e comum, em `rollback/` (`todas.jpg` junta as principais).

Saíram também o computador da TI como coisa de usar, as duas esperas (preparar e confirmar), os dois papéis da lista e o aviso "Fique em pé para usar". Os papéis continuam 12.

### Diferente da proposta

- **A câmera chega mais perto diante de uma máquina** nos servidores, na Sala 5 e no auditório. Da câmera da sala, duas das cinco dos servidores ficavam de costas, e nas outras duas salas os sinais viravam pontinhos. Um teste confere que a frente de cada máquina se vê.
- **Salvamento antigo é recusado**, com a frase "é de uma versão anterior do jogo e não serve mais". Converter daria uma noite com o rollback pela metade.
- **A máquina da copa mudou de parede.** No primeiro lugar ela ficava na ponta do corredor entre as mesas e atrapalhava a passagem: em 72 noites do robô no Bevy, as derrotas subiam de 8 para 13. Onde está agora, são 8, como antes.
- **O verso da foto da entrega ganhou uma frase**: "O chão em volta delas amanhece limpo." É a ponte entre o papel e o sinal.
- **Fala "Ainda tem mais."** toca a cada uma das duas primeiras. A proposta a deixava para se fosse preciso.

### Os robôs, em 48 noites

Mesmas sementes, nenhum limite baixado.

| Vitórias | Antes | Agora |
| --- | --- | --- |
| Sabe onde tudo está | 41 | 42 |
| Faz o rollback, direto às três | 35 | 40 |
| Faz o rollback, procurando pelos sinais | não havia | 39 |
| Perdido | 36 | 35 |
| Perdido, sem o monstro | 48 | 48 |
| Correndo com luz | 0 | 0 |

Quem faz o rollback vence em 849 s (mediana; eram 834); procurando pelos sinais, em 856 s. O robô dos sinais conhece os nove lugares e só confere as marcas: não mede quanto uma pessoa demora a entender. Outro teste percorre os 120 sorteios possíveis: as três sempre se alcançam, e a saída sempre abre.

### Defeito achado no caminho

O grampeador arremessado podia parar onde `E` era sempre de outra coisa: uma máquina nova, uma porta ou a chave na mesa ao lado. Agora a queda usa a mesma regra do `E`. O teste, com 1.500 arremessos, passa. Com 12.000 sobram 3, em vãos de 30 cm atrás de estantes da TI e da sala ao lado; não mexi neles.

### O que olhar jogando

1. **Se dá para entender sem explicação** que são três e que os sulcos marcam as certas.
2. **Se alguém acha que acabou na primeira.** Seguram isso o papel, o zumbido, a tela velha parada e a fala.
3. **Os sinais no escuro.** Os sulcos se veem em todas as salas. O fiapo preto se lê nos servidores e quase some na TI, na copa e no auditório. O chão soprado se lê melhor de cima, e nos servidores os papéis das vizinhas ficam colados nele.
4. **O corte de câmera** ao chegar diante de uma máquina.
5. **O corpo que some por um instante** depois de cada cabo, na próxima vez que ele estiver à vista.

### O que ninguém viu nem ouviu

- **Os sons:** as três camadas do zumbido, o zumbido forçado, o cabo e a máquina velha foram conferidos por duração, volume e espectro.
- **As três falas novas:** um transcritor entendeu todas as palavras, mas ninguém as escutou.
- **O jogo em movimento:** olhei fotos paradas. A falha do corpo só foi conferida por teste, não por foto.
