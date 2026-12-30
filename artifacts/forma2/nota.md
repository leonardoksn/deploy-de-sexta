# As duas formas do monstro: como o jogo as usa

Esta nota substitui a parte "As etapas do monstro" de `artifacts/ato1-corpos/nota.md`. A da criatura menor continua lá.

| Forma | Arquivo | Altura até os chifres |
| --- | --- | --- |
| 1 | `bevy/modelos/vilao.glb` | 2,37 m |
| 2 | `bevy/modelos/vilao_2.glb` | 3,08 m |

Os dois arquivos têm os mesmos ossos e as mesmas 31 animações, com os mesmos nomes e durações. A forma 2 tem mais cinco,
os gestos do mercado. Quem escolhe é o recurso
`BodyStage` (1 ou 2), em `bevy/src/etapas.rs`. **Hoje ninguém o muda: a partida fica na 1.**

## Para o agente do combate: ligar a troca (marco `FirstDrive`)

1. No **começo** do corte, ponha `BodyStage(2)`.
2. Durante 3,0 s, peça a animação `crescendo` com o segundo contado pela regra (`held: Some(segundo)`), como já se faz com
   os golpes em `blow_clip`.
3. Depois, nada: ele segue na forma 2 em tudo.

O desenho faz o resto. Até 1,2 s ainda aparece a forma 1, e a 2 já espera escondida. O manto sai das costas dele e fecha-se
na frente em cerca de 1 s. Em 1,2 s, lá dentro, um corpo toma o lugar do outro. De 1,35 s em diante um rasgo abre no peito e
cresce para cima e para baixo; ele sai por ali, primeiro as mãos, e está de pé em 2,2 s. Metade do pano velho cai atrás dele
e a outra metade, à esquerda dele, onde se vê de frente; tudo some até 3,0 s.

- `BodyStage(2)` sem `crescendo` troca o corpo na hora: é o que serve a uma partida salva depois da troca.
- A forma não é salva ainda. `BodyStage` é do desenho; derive-o do marco ao carregar.
- Ele não pode andar durante o corte: a animação é parada no lugar.
- No auge do gesto ele tem 3,5 m de largura e 3,55 m de altura. Precisa de lugar aberto.

## O que a regra ainda não sabe da forma 2

- **A caixa que recebe o tiro** (`BODY`, em `rust/src/world/showdown.rs`) tem 2,05 m de altura. Na forma 2 a cabeça fica
  acima dela: um tiro no rosto passa sem acertar. Sugestão: 2,75 m na forma 2.
- O alcance dos golpes é o mesmo. No golpe do alto e no da porta os braços se dobram para a garra chegar onde chega a da
  forma 1 (2,26 m e 2,30 m; na forma 1, 2,25 m e 2,28 m). **Na varredura a garra vai 0,59 m mais longe do que a da
  forma 1** (1,61 m contra 1,02 m): se a regra não mudar, ela passa por quem não é atingido.

## Animações que a partida tem de pedir pelo nome

| Animação | Dura | Como toca |
| --- | --- | --- |
| `crescendo` | 3,0 s | uma vez: o corte da troca |
| `de_joelhos` | 2,0 s | uma vez; cai em 0,4 s e fica na última pose o tempo que a regra quiser |
| `levantando_dos_joelhos` | 2,1 s | uma vez, depois dela; a cabeça sobe antes do corpo |
| `arrombando` | 1,2 s | uma vez, com ele andando 2,3 m; o ombro chega à porta em 0,33 s |
| `refazendo` | 1,0 s | uma vez, com ele andando 2 m |

## Os gestos do mercado (só na forma 2)

Pedidos à forma 1, ela fica em `parado`. Nenhuma regra os chama ainda.

| Animação | Dura | Como toca | Momento que importa |
| --- | --- | --- | --- |
| `arrancando_lampada` | 3,1 s | uma vez, com ele andando: são três voltas do passo de `andando` | olha para ela em 0,4 s; agarra em 1,27 s; puxa de 1,33 s a 1,5 s: apague a lâmpada em 1,33 s |
| `correndo_no_chao` | 0,53 s | em laço, seguindo o chão pelo passo da perseguição | cada volta anda 3,93 m: 7,4 m/s na marcha natural |
| `cravando` | 4,2 s | uma vez, parado | as garras entram no piso em 0,77 s e saem em 2,7 s; de pé, de braços erguidos, em 3,67 s |
| `rasgando` | 2,8 s | uma vez, parado | pega no chão em 0,37 s, a 1 m dele; ergue até 0,7 s; rasga entre 1,07 s e 1,2 s; solta a metade da direita em 1,7 s |
| `dobrando_portao` | 3,2 s | uma vez, parado, a 0,9 m da folha | três trancos, em 0,53 s, 1,13 s e 1,77 s, com meio segundo de parada entre eles; as mãos vão de 0,3 m a 2,2 m; solta em 2,4 s |

Cada gesto em pé acaba de um jeito, e a última pose fica até outra animação ser pedida:

| Animação | Como acaba |
| --- | --- |
| `arrancando_lampada` | traz a mão ao rosto, olha o que pegou, abre os dedos e segue andando |
| `cravando` | de braços erguidos e dedos abertos, à espera do que mandou levantar |
| `rasgando` | joga fora uma metade e olha a que ficou na mão esquerda |
| `dobrando_portao` | larga a folha e se abaixa para passar por baixo: ande com ele a partir de 2,9 s, em `estreito` |

- **A lâmpada: use a luminária com a base a 4,0 m do chão.** A garra direita chega a **4,03 m** no quadro em que agarra, na
  ponta dos cascos e com uma pata sempre no chão. É o que o corpo dá: mais alto, ele teria de saltar. Numa sala de 4,2 m, a
  luminária rente ao teto fica 17 cm acima da garra; pendure-a 20 cm. Na área de venda e no depósito (6,4 m) ele **não
  alcança**: faltam 2,4 m. Ali, sugiro que uma tira do manto saia da mão em 1,27 s, bata na luminária e a derrube no puxão. A
  tira voando já existe em `lancando`. Espera a decisão do dono.
- **As criaturas.** Ligue o começo do levantar delas em 0,77 s e o fim em 3,67 s: sobem 2,9 s junto com ele.
- **A corrida no chão.** Tem 1,05 m de largura e 2,13 m de altura no máximo: passa numa porta de 2,60 m sem trocar de
  animação. A largura é a mesma de `estreito`. O manto se estende cerca de 2 m atrás dele.
- **Rasgar e dobrar** são só o corpo dele: a criatura e a folha do portão têm de ser movidas por quem ligar, pelas mãos.

## Portas

Na forma 2 ele passa dobrado (`estreito` e `estreito_correndo`, trocados sozinhos no vão): no máximo 2,37 m de altura,
numa porta de 2,60 m. O golpe da porta começa em 2,65 m, com o braço no alto: a garra pode cruzar a verga em 5 cm por uma pose.
De pé, com o braço erguido, a garra chega a 3,85 m, sob o teto de 4,2 m.

## Para fotografar e filmar

`parado` agora é um laço de 3,2 s, em que ele respira. Quem o pedir com o segundo contado (`held`), como o filme, passa o
segundo com `% 3.2`: acima disso ele fica na última pose. O mesmo vale para `correndo_no_chao`, com `% 0.533`. Nas fotos com
`DEPLOY_POSE` isso já é feito.

O corte inteiro, 37 fotos a 12 por segundo (as poses dele mudam 12 vezes por segundo):

`DEPLOY_ETAPA=2 DEPLOY_POSE=crescendo bevy/target/release/deploy-de-sexta-bevy fotos pasta m-troca`

`DEPLOY_ETAPA=2` escolhe a forma em qualquer cena. `DEPLOY_POSE=animação:segundo` prende uma pose; sem o segundo, vale o
passo da cena. `m-corpo` fotografa frente, perfil e costas, com a lanterna e no escuro; `DEPLOY_OLHO` põe a câmera onde se
quiser. As fotos desta pasta usaram `DEPLOY_OLHO=-0.6,1.7,-35.7,-4,1.55,-36.5`.
