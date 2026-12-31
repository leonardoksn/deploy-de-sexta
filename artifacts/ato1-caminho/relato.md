# Ato 1: o caminho

Branch `leonardoksn/ato1-caminho`. Parte 1 em `1feb6c1`, parte 2 em `aaa321f`, parte 3 em `d46b827`. Já com a `terceira-pessoa` (`7c4df34`) junta, em `c41f9ba`. Depois dela entrou a limpeza (`f0fa0d1`), em `71a0e1d`. **O código que vale é o de `b31d192`.** A investigação vem depois dele, em commits próprios.

## O que foi feito

1. **As cinco sequências:** itens, trancas, papéis e discos do caminho.
2. **Os dois enigmas do data center antigo:** o disco da primeira noite e os três momentos. O leitor da saída aceita o crachá 2 e a trava volta.
3. **As cenas:**
   - **7:** a recepção apaga uma fileira por vez, do lado do corredor principal até a saída; ele é chamado para lá.
   - **9:** lidas as linhas, as portas trancadas dos dois andares se soltam, da mais longe à mais perto. Corte de 3 s para ele, com o guincho em dois lugares. Depois ele some com o pendrive e vem a fala.
   - **10:** a descida inteira, até "Fim do primeiro ato".
   - Título, falas e README já não falam em rollback. O fim em casa, com o registro no celular, saiu.

## Para quem faz o monstro

`Office::his_moment()` dá de 0 a 3 s enquanto dura o corte (`HIS_SECONDS`). O marco é `Marco::FirstDrive`. Hoje o corte mostra o corpo que houver, de garra erguida. Com ele fora do andar, ou se refazendo, não há corte, só as portas.

## Depois do filme: os dois enigmas que não se entendiam

Base `14cd62d`. Um commit por ponto. Fotos em `fotos/enigma-*.png`.

1. **Três momentos, três imagens** (`082230e`). Cada um muda a tela, as luzes e o disco:

| Momento | Tela | Luzes | Disco |
| --- | --- | --- | --- |
| antes da força | preta | apagadas | parado |
| força | símbolos soltos, com preto entre eles | bloco cheio | três riscos girando |
| giro | retângulo cheio e aceso | anel | anéis claros e firmes |
| chamada | quatro barras em pé | colunas | anéis claros e firmes |

   As luzes viraram uma placa de 7 por 7, e o disco aparece numa janela redonda; o móvel no andar ganhou os dois. Distinguem-se numa miniatura de 160 pontos de largura (`enigma-momentos-miniatura.png`), e um teste cobra pelo menos 15 luzes de diferença entre dois quaisquer.
2. **Resposta ao acerto e ao erro** (`6817e9f`). Certo: tranco para baixo, som novo, um terço da tela fica claro e não se mexe mais, e a fala "Um pedaço. Faltam os outros dois momentos." Com os três, a tela inteira fica clara até o pendrive mudar de entrada. Errado: ela treme, o resto da tela e as luzes se apagam e voltam em 1,6 s, o que já foi copiado continua, e a fala distingue "não há nada aqui", "vem depois" e "já copiei".
3. **O que procurar** (`539b10a`). O papel de instalação já lido fica preso debaixo da tela, com os três momentos. Quem não leu ouve que deve haver um papel nos servidores. As teclas dizem o que fazem.
4. **A foto junto das gavetas** (`2bfabb1`), para quem já a viu.

**Um defeito achado no caminho:** com um painel aberto, o jogo não desenhava legenda nenhuma. Nem "Falta um disco" aparecia. Agora a legenda sai embaixo das teclas, só na máquina e nas gavetas. Os outros painéis continuam sem ela.

## O dono jogando: portas de crachá e a planta

**Portas** (`901d0f4`, foto `portas-de-cracha.jpg`: por porta, sem e com energia, dos dois lados). As trancas estavam certas pelo roteiro. O leitor existia em todas, mas era quase preto e nunca acendia, e na 23 o último armário o tapava.

| Porta | Onde | Tranca |
| --- | --- | --- |
| 2 | RH | crachá 1 |
| 6 | auditório | crachá 1 |
| 23 | escada interna, no corredor dos armários | crachá 1 |
| 27 | divisa do andar de cima | crachá 1 |
| 48 | data center antigo | crachá 2 |
| 14 | corta-fogo do norte, embaixo | tem leitor, mas quem a solta é a rede |

- O leitor é uma caixa clara, dos dois lados, com o visor apagado sem energia e aceso e parado com ela. A etiqueta tem um traço por nível. O da saída é o mesmo aparelho.
- A folha dessas seis é de chapa de aço. O aviso diz "Trancada: o leitor ao lado está sem energia".
- Na 23, do lado dos armários, o leitor fica do lado da dobradiça: do outro, o armário o esconde.
- `every_badge_door_shows_its_reader_and_no_other_door_talks_of_one` cobra o leitor, a luz e as palavras.
- **Limite:** no corredor do RH a câmera olha ao longo da parede, e o leitor só se vê de perfil. Sem energia, quase não se vê.
- **Ato 2, não mexi:** três portas do mercado (x 13 z 42,5; x 18 z 57; x 13 z 50) respondem "O leitor recusa o meu crachá" e não têm leitor desenhado. `Plan::reader` serve para lá.

**Sons das portas de leitor** (`ab7eddd`), a pedido do dono. São a mais, só nas seis portas da tabela: a trava elétrica que solta (`door_strike`), a folha de aço que abre (`steel_open`) e a que fecha e prende (`steel_shut`). O som do crachá aceito continua junto. Fechar a porta na cara dele mantém o som antigo, também nas de aço. Ninguém ouviu.

**Portas que se soltam depois da leitura** (`b31d192`). Só a última se ouvia, e na cabeça: o mesmo som, pedido de novo, cala o anterior. Agora são três vozes em rodízio e uma para a cabeça, com alcance de 130 m (era 32).

**Planta e foto** (`5422dd0`, foto `planta-andar-de-cima.jpg`). O Estoque de informática e o Ambulatório saíam em branco: o nome não cabia na folha única do andar de cima.

- O andar de cima tem uma folha por ala, com todos os nomes inteiros, antes de visitar. `V` passa para a mesma parte do outro andar, e o pé da folha diz para onde vai. `Z` troca de ala no mesmo andar.
- Na folha do andar inteiro essas duas salas continuam sem nome.
- Quem lê o papel de instalação diz que deve haver foto da máquina no estoque de informática, em cima, e a sala é circulada. O mesmo ao abrir as gavetas de discos, para quem já viu a máquina, e depois de 4 min sem o disco.

## Suíte completa

`./test.sh --tudo` em `b31d192`: **92 testes do Bevy e 708 das regras passaram, nenhum falhou.** O clippy, rodado à parte no mesmo commit, ficou limpo.

**Robôs antes e depois dos consertos dos enigmas** (`14cd62d` contra `2bfabb1`): o que sabe o caminho jogou as mesmas 48 noites com o mesmo fim em todas, 34 vencidas e 14 pegas. O perdido também, nas 48: 32 e 16. Os tempos são iguais ao segundo. Os tempos do vídeo da noite 12 são de antes disto.

**Arquivos comuns que mexi:** `interface.rs`, `scenery.rs`, `sheets.rs`, `tools.rs`, `tuning.rs`, `sounds.rs`, `script.rs`, `locks.rs`, `office.rs`, `scenes.rs`, `floor.rs`, `market_rooms.rs`, `paper_map.rs`, `vitrine.rs`, `encaixe.rs`, `paper.rs`, `entrada.rs`, `session.rs`.

## Para filmar os dois enigmas

```sh
bevy/target/release/deploy-de-sexta-bevy robo 12
```

É a noite inteira, em janela e em tempo real. Tempos do relógio da partida, em duas simulações sem imagem:

| | Disco da primeira noite | Máquina velha, três momentos | Fim |
| --- | --- | --- | --- |
| simulação 1 | 733 a 737 s | 781 a 800 s | vence aos 901 s |
| simulação 2 | 727 a 731 s | 745 a 766 s | vence aos 869 s |

A semente 12 venceu nas duas, sem largar nenhum dos dois painéis no meio, e fica no disco por 4 s; em outras é 1 s. Reserva: semente 14 (disco aos 703 e 865 s). **A noite muda um pouco com o ritmo dos quadros:** na janela os tempos variam, e a vitória não é garantida. Não filmei nem abri a janela com essas sementes.

## Medido

Tudo em `aaa321f`, **antes** da parte 3 e dos consertos abaixo. Não refiz a contagem das 48 noites depois deles:

- **48 noites, com ele.** Quem sabe: 38 fecham (eram 43), de 765 a 1165 s, mediana 918 s. Quem não sabe: 30 fecham (eram 36), de 884 a 1507 s, mediana 1107 s. Quem não sabe, sem ele: 48 de 48, de 676 a 741 s.
- **Nenhuma noite travou:** as que não fecham são capturas.
- **240 sorteios, sem ele:** todos fecham, de 538 a 741 s, em geral 566 s. É teste da suíte completa.
- **Enigma dos momentos:** quem sabe, 11 a 15 s; quem procura, 21 a 35 s.

## Depois da integração: três falhas da suíte completa

**1. Fuga correndo, sem esconderijo: 53%, para um mínimo de 55%.** A causa é o caminho, e não os corpos nem o mercado.

| Versão | Escapa |
| --- | --- |
| `d20eeab`, `859ce7e`, `420eb29` | 55% de 189 |
| `aaa321f` | 53% de 189 |
| com as portas de crachá trancadas, 5 sorteios | 53,7% de 945 |
| com elas já abertas, 5 sorteios | 56,9% de 945 |

O RH, o auditório, a escada interna e a divisa de cima passaram a pedir crachá. Encostá-lo prendia quem joga por 1,2 s, e outro `E` cancelava: quem fugia apertando a tecla não abria a porta. O conserto é no recurso do jogador (`9a62ef7`): no leitor de uma porta, outro `E` não cancela mais, e o toque leva 0,5 s (`badge_seconds`, em `tuning.rs`).

| Correção medida, 5 sorteios | Escapa de 945 |
| --- | --- |
| só não cancelar | 56,7% |
| só 0,5 s | 53,7% |
| **as duas, a que ficou** | **57,8%** |

O monstro e o limite do teste não mudaram. A porta que ele tranca continua demorada e se larga com outro `E`.

**2. Noite 34, "tempo(Exit)" aos 1203 s.** O robô não estava parado. Passo a passo em `7c4df34`: o maior tempo no mesmo lugar foi de 29 s, escondido. Aos 1200 s chegava ao leitor da saída, com ele por perto. O que acabou foi o tempo do teste. **Limite mudado, com este motivo** (`428af64`): de 1200 para 1800 s, o tempo das outras 48 noites. Com mais tempo, ela acaba aos 1314 s, com o robô pego na saída. Um robô preso de verdade ainda reprova.

**3. Grampeador na escada da descida** (só com a parte 3). Arremessado de junto da saída, passava pelo vão da porta da barra e parava onde ninguém o pega. Agora para nesse vão (`419e71b`).

## Não feito

- Nada do ato 2, nenhuma criatura, nenhuma mudança no corpo do monstro.
- Ele não segue quem joga depois da porta da saída: deixa de ser desenhado e para, e as pancadas são só som.
- O mercado da janelinha é cenário provisório: duas fileiras de gôndolas e um fundo. Quem faz o mercado pode trocá-lo.

## Não provado

- **Nenhuma pessoa jogou.** Ritmo, medo e clareza são palpite meu.
- **Ninguém ouviu os sons.** Os da máquina velha foram gerados aqui; as pancadas usam sons que já existiam.
- O robô "que não sabe" sabe onde estão o papel de instalação e a foto. Uma pessoa vai demorar mais.
- As fotos são de instantes parados. O movimento das cenas não foi visto.

## Mudanças que tocam outros pedaços

- **Planta:** abertura na parede oeste da zona ESCADA, e o trecho novo depois dela. Dentro da zona, duas paredes fazem o corredor. O teste dos cantos da escada passou a usar os cantos do corredor.
- **Planta aprovada:** a "Sala de fitas" virou "Sala de backups" no JSON, como no roteiro. A agenda está na mesa de quem joga, como no roteiro, e não onde a planta a punha.
- **Salvamento** na versão 8.
- **Arquivos comuns:** `office.rs`, `floor.rs`, `stairs.rs`, `breakers.rs`, `way_out.rs`, `robot.rs`, `errands.rs`, e no Bevy `terceira.rs`, `luzes.rs`, `vitrine.rs`, `window.rs`.

## Investigação, parte 1: as cenas de exame

Segue a seção "A investigação" do roteiro. São 26 pontos em seis lugares. O relógio do celular começa às 22:40.

- **Como funciona:** `E` corta para um plano próximo, com a fala embaixo; usar de novo ou andar volta. O caderno já guarda as linhas e é salvo com a partida, mas **ainda não aparece na tela**: é a parte 2.
- **O que vem antes de um ponto:** papel por ler, porta, esconderijo, painel e, para quem tem o crachá 2, o leitor da saída. A primeira versão tapava o leitor e prendia o robô na saída; há teste para isso.
- **Casa de máquinas:** o cano só cede ao pé de cabra, com barulho; o armário se arrasta por dentro e fica ao lado da porta. O monstro não entra enquanto as duas estão travadas.
- **Estoque:** a porta da galeria fica aberta e as pegadas saem para o corredor. Só se veem com a lanterna.
- **Data da entrega:** sorteada de 1 a 4 meses antes da primeira noite. Um teste confere, em 2000 sorteios, que ela e o mês da foto dão um disco só. O papel da foto ainda mostra mês e ano: muda na parte 3.
- **Mudança num robô de teste:** o que dá a volta por cima pula a Casa de máquinas se não tem o pé de cabra na mão, porque ela agora não abre. Nenhum limite de tempo mudou.
- **Textos que escrevi,** para a história conferir: "Travada por dentro." e "Cede um dedo e para. Tem algo pesado atrás." (portas); "Olhar de perto", "Forçar com o pé de cabra", "Arrastar o armário", "Tem algo pesado do outro lado" (legendas da mão).

Testes rápidos: 89 do Bevy e 684 das regras, clippy limpo. **As partidas simuladas longas não rodaram nesta parte;** rodam no fim do lote. Fotos em `fotos/exame-*.jpg`.

## Investigação, parte 2: o caderno, e a planta que não aponta

- **Caderno:** primeira vaga dos papéis, na bolsa. Páginas à mão por assunto, com a hora; abre na linha mais nova. O canto "ANOTADO" dos painéis mostra as linhas do assunto dele.
- **"Fazer":** as cinco linhas do roteiro, sem lugar. Um teste recusa nome de sala nelas.
- **Planta:** saíram o círculo de "procure aqui", o marca-texto do próximo passo e o destaque da saída. Um painel só entra nela depois de visto ou aberto; ler um papel não o põe mais lá.
- **Falas que diziam onde ir:** saíram a da planta na mão, a da foto no estoque e a de quatro minutos sem o disco.
- **Linhas do caderno que ainda não disparam:** passos no teto, primeiro Glitch Man, ele passando pela porta e o vulto atrás do vidro. Dependem do combate e das criaturas.
- **Janelas:** ganharam peitoril, montantes e verga. Os pontos coloridos nas paredes eram as luzes da cidade vistas por uma parede toda de vidro. A Casa de máquinas, os depósitos e as salas de concreto ficaram sem janela.
- **Porta do estoque:** luz de emergência nos dois lados do vão, para ser vista da galeria sem lanterna.

**O robô "perdido" mudou, e o limite dele também.** Ele se guiava pelo círculo da planta. Agora anda de sala em sala, até onde as portas deixam, e olha em volta. Doze noites de cada, com o ritmo **antigo** do monstro:

| Robô | Sozinho no andar | Com o monstro |
| --- | --- | --- |
| sabe onde estão os papéis | 12 de 12, 563 a 592 s | ver a tabela da entrega |
| perdido, sem marcas | 12 de 12, 1.278 a 1.893 s | a mais longa vencida levou 2.306 s |

Com 1.800 s de limite quase nenhuma noite dele cabia, e o robô não estava preso: faltava só chegar à saída. **Limite do perdido: de 1.800 para 3.600 s.** O de quem sabe não mudou. Um robô preso continua a reprovar.

## Investigação, parte 3: os enigmas

### A rede

- **O que se liga:** a agenda mostra os cabos como eram antes de uma troca, e diz que um dos dois trocados era o dos ramais. O fio do interfone, na recepção, mostra a cor dos ramais agora. Logo, as duas cores que não batem trocaram entre si.
- **Efeito:** cada cabo certo acende a luz da porta dele. Ramais: o interfone toca uma vez. Wi-fi: o celular vibra. Errado: nada, sem barulho nem castigo; o cabo fica ali, e quem joga o tira. Pôr um cabo numa porta ocupada tira o outro para a mão; sem isso, com as quatro cheias, não se destrocavam dois.
- **Uma resposta só:** um teste percorre 400 sorteios e confere que as três pistas deixam um arranjo só, e que saem os 12 pares possíveis de cor certa e cor trocada.
- **Dá para acertar por tentativa,** vendo as luzes. É do roteiro ("sem castigo") e não prende ninguém.
- **Robôs:** quem joga sozinho agora também olha o interfone antes de ir ao painel.
- **Som novo:** `intercom_ring`, gerado aqui. Ninguém ouviu.
- **Texto meu, para quem cuida da história conferir:** no papel ao lado do painel, "Hoje trocou dois. O dos ramais era um."
- **Teste que mudou de sentido:** o painel de rede saiu dos dois testes que exigem barulho no erro, porque o roteiro tirou o castigo.

### A energia

- **O que se liga:** a ordem de serviço pede uma sala por vez, na ordem de uso. O quadro branco traz as horas pela ordem das salas, com uma apagada. A hora que falta está num papel na porta daquela sala. O cartão diz a sala de cada alavanca.
- **Efeito:** cada alavanca certa corta por 1 s para a sala dela: escura, e então a luz entra. Ela fica acesa. Um toque encurta o corte. A errada derruba todas, com um estalo e barulho alto.
- **Só com os papéis:** o teste que resolve os painéis só com o que está escrito passou a usar a hora do papel da porta, em 300 sorteios. Outro confere, em 400, que o quadro não traz a hora que falta e que a sala nunca é a do próprio quadro.
- **Luz:** algumas salas só tinham lâmpadas queimadas. Pela alavanca acendem todas. Enquanto o resto do andar está apagado a luz é mais forte; com a energia toda de volta, fica como a de um setor com fusível.
- **Esconderijo:** numa sala acesa, o monstro vê de mais longe, como em qualquer lugar com energia.
- **Robôs:** quem joga sozinho lê os três papéis e depois vai à porta da sala sem hora.
- **Textos meus, para quem cuida da história conferir:** ao olhar o papel, "Reservada: {hora}."; no caderno, "Porta da sala {n}: {hora}."; anotado, "Na ordem de hoje".

## A junção com o combate (`terceira-pessoa` em `2892ab1`)

**Ligado:** pegar a chave da escada de serviço chama o vislumbre na sala dela; o corredor por onde ele passou fica com a
faixa molhada, que vale do caderno e por isso se salva. As quatro linhas do caderno que esperavam o combate:

| Linha | Quando se escreve |
| --- | --- |
| Passos no teto | na primeira vez em que se ouvem os passos de cima |
| Primeiro Glitch Man | quando um de pé entra na vista, a até 11 m (p); não quando chega ao andar |
| Ele passou pela porta | depois da fenda no visor da divisa, quando se vê o monstro do lado de cá |
| Vulto no vidro | no vislumbre |

**As 48 noites.** Mesmas sementes, contra o combate sozinho (`2fb4ae2`):

| Robô | Combate sozinho | Com a investigação |
| --- | --- | --- |
| Sabe o caminho | vence 46, de 667 a 878 s | vence 40, de 684 a 928 s |
| Perdido, até 3600 s | vence 43, de 804 a 1135 s | vence 27, de 1417 a 2239 s |
| Perdido, sem o monstro | vence 48, de 698 a 763 s | vence 44; as outras 4 perdem para um Glitch Man |
| Passeia em cima | não medido | vence 39, pego em 6, sem tempo em 3 |

- **Quem sabe é pego sempre no mesmo trecho:** as 8 derrotas são logo depois do primeiro pendrive, em volta do data center
  antigo. A suspeita é a Casa de máquinas, que agora está trancada e antes servia de rota e de esconderijo. Falta provar.
- **O perdido demora mais do dobro**, porque nada mais diz onde estão os papéis, e cai no mesmo trecho.
- **Dois testes lentos reprovam hoje, e nenhum limite foi mudado:** o perdido com o monstro (27 contra 40; o piso é três
  quartos, 30) e o perdido sem ninguém (44; o piso é 45). Os 240 sorteios fecham em 239: a semente 16 perde para um Glitch
  Man em Móveis Parados. Fica para a parte dos robôs.
- **Laço sem fim no robô, consertado:** o limite de tempo só valia entre uma tarefa e outra. Em volta de uma criatura, o robô
  andava para sempre sem chegar nem ficar parado, e uma medida rodou quase seis horas. Agora todo laço dele respeita o prazo.
- **A semente do robô do Bevy** passou de 20 para 8: com as ondas, a noite 20 virou derrota. A 8 vence em três ritmos de quadro.

## Enigma do crachá 2

O e-mail não diz mais o cargo, nem onde está o cartão; o cartão não diz mais onde está a escala. Quem recebe todo mundo que
chega, o dia e o mês se juntam na cabeça de quem joga. O anotado do painel leva a escala inteira, e não só a linha certa.
A senha errada é recusada com um toque baixo, e não chama ninguém; a certa põe o crachá na bandeja no mesmo instante.
Testes: uma data só em 60 sorteios, e nenhum dos três papéis fala em diretoria, financeiro, escala ou cartão.

**Teste mudado, com o motivo:** "um erro em qualquer painel é alto" passou a valer só para a energia e o telão, porque o roteiro
pede que o ponto recuse sem barulho. O que mede os passos dele com o painel aberto agora o chama com um barulho qualquer.

**Texto meu, para conferir:** "Dia e mês: aniversário de quem recebe todo mundo", "Folga no mês em que nasceu" (anotado) e
"Do outro lado, à caneta: um dia, e quem assina." (legenda do cartão).

## Enigma do disco

A foto mostra só o mês. O ano sai da caixa de madeira: o primeiro mês da foto depois da entrega. Às vezes o ano vira no meio.
Quem já olhou a caixa tem a data anotada ao lado da foto, com as gavetas abertas. O disco certo é puxado para dentro, e os
símbolos param; o errado volta com o tranco e o barulho de antes. Nada se perde.
Testes: uma resposta só em 2000 sorteios, nenhum papel diz o ano do disco em 60, e o ano vira no meio em alguns deles.
Nenhum teste mudou de limite.

## Quem empaca

4 minutos (p) sem linha, papel, achado, conserto nem avanço num painel, e quem joga relê uma linha do caderno do assunto de
agora, tal como está lá; mais 4, outra. Sem linha do assunto, diz a do roteiro. O tempo é `stuck_seconds`, em `tuning.rs`.
"Aceitou o crachá. E fechou de novo." só cabe depois de a saída se fechar de novo, e aí o objetivo já é a máquina e o caderno
tem as linhas da saída. Por isso, no jogo, ela só sairia com o caderno vazio. **Pergunta para a história:** ela deve ser dita na
etapa da máquina?

## Os robôs

**A suspeita, provada:** quem sabia perdia mais porque a Casa de máquinas agora começa trancada, e ela era a rota de fuga do
antigo data center. As mesmas 48 noites, mudando só isso: trancada, 40; com as duas portas abertas, 46, o número do combate
sozinho. As oito derrotas da sala trancada são todas logo depois do pendrive.

**O que mudou foi só o robô;** nem o monstro, nem uma criatura, nem um limite de teste:

- com o pé de cabra que abriu a gaveta, abre a Casa de máquinas e empurra o armário antes de usar a máquina velha;
- perdido, olha a data da caixa, que o disco passou a exigir;
- perdido e desarmado, larga uma sala que uma criatura guarda e volta a ela depois. Antes, andava em volta dela até morrer.

| 48 noites | antes | depois |
| --- | --- | --- |
| sabe, com o monstro | 40 | 46 |
| perdido, com o monstro | 27 | 47 (1489 a 2323 s, em geral 2108) |
| perdido, sem o monstro | 44 | 48 |

A coluna "antes" do perdido com o monstro é de antes do crachá e do disco novos. Com eles, e o robô ainda sem ir à Casa de
máquinas, foram 21. O "sabe" foi medido antes da regra de largar a sala, que só vale para quem procura.

**Aviso para o equilíbrio:** quem joga e nunca abre a Casa de máquinas fica sem essa saída quando o monstro vem depois do
pendrive. O robô perdido, assim, foi pego ali em 25 de 48 noites. O recurso existe (o pé de cabra, que a gaveta já exige), mas
nada obriga a usá-lo. A decidir com o combate: outro esconderijo ali, ou deixar como prêmio de quem investiga.

**Suíte completa em `bd9b184`:** Bevy 101 passaram; núcleo 781 mais as 11 medidas; nenhuma falha, nenhum teste ignorado.
Clippy limpo. Os três testes lentos que falhavam passam, com os limites de antes, inclusive o dos 240 sorteios.
