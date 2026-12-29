# Segunda junção: curativos, demônio animado e derrota

Traz `4072444` (golpe, já com o monstro) para `leonardoksn/partida`. Compara com a junção anterior, `639523f`.

## Robôs, 48 noites por linha

Vitórias e, só das noites vencidas, tempo em segundos (menor, média, maior).

| Robô | Junção anterior | **Agora** | Tempo anterior | Tempo agora |
| --- | --- | --- | --- | --- |
| Sabe o caminho | 39 | **39** | 376, 550, 828 | 376, 550, 828 |
| Sabe e faz o rollback | 36 | **36** | 549, 737, 1030 | 549, 734, 1030 |
| Perdido | 37 | **37** | 528, 685, 1042 | 528, 679, 1042 |
| Perdido, sem o monstro | 48 | **48** | 353, 362, 372 | 353, 362, 372 |
| Correndo com a luz acesa | 4 | **4** | 168, 170, 170 | 168, 170, 170 |
| Terceira pessoa, sabe | 37 | **37** | 418, 598, 873 | 418, 598, 873 |
| Terceira pessoa, perdido | 33 | **34** | 486, 680, 1151 | 486, 693, 1151 |
| Terceira pessoa, perdido, sem o monstro | 48 | **48** | 372, 381, 391 | 372, 381, 391 |
| Terceira pessoa, correndo com a luz | 2 | **2** | 185, 205, 205 | 185, 205, 205 |

**Quase igual porque o robô mal usa o curativo.** Nas 48 noites de quem sabe o caminho, 3 usaram um e nenhuma abriu uma caixa da parede. A tabela mostra que a troca não quebrou nada, mas não diz se 4 curativos soltos e 2 caixas são a conta certa. Isso só se vê jogando.

## Fuga, 186 encontros por linha

| O que faz | Junção anterior | **Agora** |
| --- | --- | --- |
| Foge e se esconde | 61% escapa | **61%** |
| Só corre | 61% | **61%** |
| Corre em linha reta | 1% | **1%** |
| Fica parado | 0% | **0%** |
| Recua como gente (golpes evitados) | 70% | **70%** |
| Recua com 0,3 s fixos (golpes evitados) | 91% | **91%** |
| Corre e bate portas | 70% | **70%** |
| Com café | 72% | saiu: o curativo não acelera |
| Confronto, atira e corre | 100% | **100%** |
| Confronto, mãos ruins | 69% | **69%** |

Nenhum limite foi baixado. Suíte completa: 588 + 79 testes passaram, clippy limpo. Recuar segue no teto do teste (70%).

## O que fiz

- **Derrota vista de perto:** quem cai ergue os olhos conforme a distância, e o rosto dele fica no quadro, abaixo do título. Um teste cobre de 0,6 a 2,2 m.
- **Derrota em terceira pessoa:** corte seco para uma câmera baixa, ao lado de quem caiu, no lado mais livre. Ele ocupa metade da altura ou mais; antes, cerca de um quarto. Em troca, o corpo de quem joga quase não aparece.
- **Vapor:** sem café nem extintor, nada mais o produzia. Saiu de `ar.rs` e do shader.
- **Textos:** nenhuma fala cita café, extintor, agarrão ou lâmina, nem as 17 novas. Restam a cafeteira e a mancha de café, que são cenário, e a caneca do exame.
- **Final B:** conferido de novo em foto, já com a garra erguida do modelo novo.

## O que ficou

- Ele se curva a uns 2 m de quem caiu, e não por cima: depende da animação.
- O peito estoura em branco quando a lanterna bate de muito perto.
- 1,6 s sem controle depois do golpe: decidir jogando.
- Ninguém ouviu os sons novos nem as falas.

Fotos em `fotos/`: `derrota-*`, e `j-*` refeitas em terceira pessoa.

---

# Junção da fase 1: partida, golpe e demônio

Juntei `leonardoksn/golpe` (até `67d8679`, a garra) e `leonardoksn/monstro` (até `d0fe0a8`). O ajuste da garra já estava em commit quando o juntei; o aviso do coordenador não tinha chegado. O que o agente `golpe` fazia depois disso, ainda sem commit, não entrou.

## Robôs, 48 noites por linha

Tempos em segundos (menor, média, maior), só das noites vencidas.

| Robô | Antes da junção | Agora | Tempo antes | Tempo agora |
| --- | --- | --- | --- | --- |
| Sabe o caminho | 43 | **39** | 383, 541, 818 | 376, 550, 828 |
| Sabe e faz o rollback | 41 | **36** | 512, 718, 982 | 549, 737, 1030 |
| Perdido | 38 | **37** | 517, 658, 1007 | 528, 685, 1042 |
| Perdido, sem o monstro | 48 | **48** | 353, 362, 372 | 353, 362, 372 |
| Correndo com a luz acesa | 2 | **4** | 170, 171, 171 | 168, 170, 170 |
| Terceira pessoa, sabe | 41 | **37** | 397, 568, 867 | 418, 598, 873 |
| Terceira pessoa, perdido | 42 | **33** | 538, 715, 911 | 486, 680, 1151 |
| Terceira pessoa, perdido, sem o monstro | 48 | **48** | 372, 381, 391 | 372, 381, 391 |
| Terceira pessoa, correndo com a luz | 0 | **2** | | 185, 205, 205 |

A noite ficou mais difícil para quem é cuidadoso, sobretudo perdido em terceira pessoa (42 para 33). Sem o monstro nada mudou, então a diferença vem dele. Os limites dos testes têm folga (16 de 48).

## Fuga, 186 encontros por linha

| Conduta | Partida, com o agarrão | Golpe, com a lâmina | Agora, com a garra | Alvo |
| --- | --- | --- | --- | --- |
| Foge de quem o viu | 56% | 66% | **61%** | 50 a 70% |
| Só corre | 56% | 66% | **61%** | 55 a 75% |
| Corre em linha reta | 1% | 1% | **1%** | menos de 20% |
| Fica parado | 0% | 0% | **0%** (sempre atingido) | sempre atingido |
| Recua ao ver o aviso (golpes evitados) | não havia | 68% | **70%** | metade a dois terços; o teste aceita de 50 a 70% |
| O mesmo, reação sempre de 0,3 s | não havia | 87% | **91%** | |
| Bate as portas | 67% | 73% | **70%** | 50 a 75% |
| Com café | 73% | 77% | **72%** | até 85% |
| Confronto, atira e corre | | 100% | **100%** | 70% ou mais |
| Confronto, mãos ruins | | 69% | **69%** | 35 a 75% |

- Nenhum limite foi baixado. Suíte completa: 590 + 74 testes passaram, clippy limpo.
- **Recuar está no teto do teste (70%) e acima do alvo.** Qualquer ajuste a mais a favor de quem recua derruba o teste. Proposta: se ao jogar parecer fácil, encurtar o aviso, e não mexer no limite.

## O que decidi e fiz

- **Extintor: saiu por inteiro** (andar, mochila, mãos, salvamento, testes). Sem fogo não servia para nada, e como arma seria uma regra nova, fora desta fase. O objeto continua dentro de `jogador.glb`, sempre escondido.
- **Restos do incêndio: saíram** as três texturas da chama e os sons de alarme, fogo, jato, susto no fogo e as três tosses, com os geradores e os créditos deles.
- **Final B** (`rust/src/world/undoing.rs`, 4,4 s): no último tranco, com o rollback, ele está a um metro. Ergue a garra, a fenda apaga, o corpo some, o manto fica aberto sem ninguém e tomba no chão, onde fica. Quem joga não é atingido e só depois pode descer. Usa a animação `agarrando` do modelo atual. Ele surge ao lado da porta, não diante dela: de frente, a câmera saía pela porta aberta.
- **Derrota:** as pontas das lâminas deram lugar à barra do manto, que entra no facho, e à fenda, que desce no escuro.
- **Som novo:** `cloak_falls`, feito no projeto.

## Pendências

- **Ninguém ouviu** os sons novos (`cloak_falls`, `claw_*`) nem as falas.
- **Animações do demônio:** erguer, golpear e estocar ainda são `agarrando` com o corpo inclinado, até chegarem as do agente `demonio`.
- **O nome da empresa e o de quem joga** aparecem no crachá, vindos de `names.cfg`. Conferir antes de publicar.

## Fotos

Em `fotos/`, na ordem da partida: `j-01` a `j-07`, os finais em `n-final-*` e a derrota em `n-derrota-*`. As que acabam em `-pelos-olhos` são em primeira pessoa. As fotos são cenas montadas, menos `j-07`, que é jogada do último tranco até o manto cair.

---

# A partida nova (fase 1 de "O que respondeu")

Branch `leonardoksn/partida`, a partir de `5fd4c89`. Nada foi publicado, e nada desta fase deve sair antes do modelo novo do monstro: o corpo que aparecia era o antigo. **A junção com o golpe e o demônio está logo abaixo; o resto é o relato da primeira entrega.**

## O que mudou

- **Começo:** 21:47, de costas para a porta da escada, que bateu. A planta está caída logo à frente. Andar sem luz e sem rede.
- **Trancas:** recepção, sul (barra), norte (rede de volta), e o corta-fogo do corredor principal vira atalho do RH para a escada (crachá). Nenhuma parede mudou. O elevador é só uma porta. Testes percorrem a ordem inteira e provam que ela não trava.
- **Religar em vez de sabotar:** mesmos painéis e pistas. A energia acende 25 lâmpadas onde havia 6 de emergência, liga o leitor, o ponto e o notebook, e dobra a distância em que se é visto de luz apagada (3,8 m para 7,5 m).
- **Crachá:** o ponto do RH imprime a segunda via de quem joga.
- **Saída:** três trancos de 3 s segurando `E`, ouvidos a 30 m, com rangido a 12 m entre eles. Soltar perde só o tranco em curso. A folha cede um pouco a cada um, e nada na tela conta.
- **Primeira aparição:** nos servidores, 19 s depois da rede, fora da vista, salvo de quem está no armário da sala, que o vê se formar; aos 4 minutos, se a rede não voltar.
- **Rollback opcional:** versão certa no notebook, 20 s de preparo e 10 s de confirmação no servidor antigo, retomáveis. Fica em `Office::rollback_confirmed`.
- **Finais e derrota:** uma tela para cada, sem menu, e nenhuma se chama de ruim.
- **Textos:** papéis, mensagens e falas da parte 7. As 17 falas do jogador dos momentos novos têm voz, feita pelo processo local que já existia (sem download e sem serviço pago). **Ninguém as ouviu ainda.**
- **Saíram:** o incêndio, o alarme, o confronto obrigatório, os efeitos da sabotagem sobre o vilão e as falas dele sobre isso.
- **Salvamento:** versão 3; os antigos são recusados.

## O que foi medido

48 noites por linha; tempos em segundos (menor, média, maior), só das noites vencidas.

| Robô | Antes | Depois | Tempo antes | Tempo depois |
| --- | --- | --- | --- | --- |
| Sabe o caminho | 43/48 | **43/48** | 354, 452, 595 | 383, 541, 818 |
| Sabe e faz o rollback | não havia | **41/48** | | 512, 718, 982 |
| Perdido | 40/48 | **38/48** | 539, 672, 904 | 517, 658, 1007 |
| Perdido, sem o monstro | 48/48 | **48/48** | 388, 397, 415 | 353, 362, 372 |
| Correndo com a luz acesa | 13/48 | **2/48** | 161, 166, 189 | 170, 171, 171 |
| Terceira pessoa, sabe | 40/48 | **41/48** | 367, 499, 809 | 397, 568, 867 |
| Terceira pessoa, perdido | 39/48 | **42/48** | 569, 705, 969 | 538, 715, 911 |
| Terceira pessoa, perdido, sem o monstro | 48/48 | **48/48** | 407, 415, 419 | 372, 381, 391 |
| Terceira pessoa, correndo com a luz | 0/48 | **0/48** | | |

- Primeiro serviço feito aos 36 s por quem sabe (antes, 115 s) e aos 73 s pelo perdido: os servidores são a primeira parada.
- O descuidado passou de 13 para 2: os trancos fazem barulho e obrigam a ficar parado.
- No robô do Bevy, boa parte das derrotas vem do barulho dos trancos, que são o clímax pretendido.
- **Os números *(p)* ficaram como na proposta:** a medida não pediu ajuste. São de robô; o tempo de gente será maior.
- Nenhum limite de teste foi baixado.
- As medidas são com o monstro do agarrão. Refeitas acima.

## Defeitos encontrados no caminho

- **O monstro podia parar para sempre** ao lado de uma porta que não abre para ele (já existia). Corrigido.
- **O cálculo de caminho atravessava a porta de barra** pelo lado errado, e o robô parava diante dela. Corrigido.
- Post-it e foto do telão cintilavam no armário do RH sem servir para nada. Não cintilam mais.
- Um robô podia ficar com um papel aberto para sempre. Era do robô, não do jogo.

## Diferenças e mudanças nos testes

- As fugas (`escape_tests`) são medidas com a energia ligada. No escuro ele enxerga metade, e a medida deixaria de comparar com a antiga (56%, como antes).
- Os robôs forçavam o costume de trancar portas, já desligado no jogo. Agora jogam a regra do jogo.
- A noite do robô no Bevy usa a semente 20 em vez da 16, na qual ele agora é pego nos trancos.
- Saíram os testes do que saiu: fogo, alarme, crachá dele, anúncio de estágio e elevador que fecha.

## Pendências

- **Telão, post-it e foto** estão no andar, sem função, até a fase 4. **Arma e confronto** só rodam nos testes, até a fase 2.
- **Som sem licença confirmada:** o do tiro, que já estava assim.

## Fotos

Em `fotos/`: começo, escada, servidor antigo, luzes sem e com energia, papéis, notebook, finais A e B e derrota.
