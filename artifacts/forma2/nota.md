# As duas formas do monstro: como o jogo as usa

Esta nota substitui a parte "As etapas do monstro" de `artifacts/ato1-corpos/nota.md`. A da criatura menor continua lá.

| Forma | Arquivo | Altura até os chifres |
| --- | --- | --- |
| 1 | `bevy/modelos/vilao.glb` | 2,37 m |
| 2 | `bevy/modelos/vilao_2.glb` | 3,08 m |

Os dois arquivos têm os mesmos ossos e as mesmas 31 animações, com os mesmos nomes e durações. Quem escolhe é o recurso
`BodyStage` (1 ou 2), em `bevy/src/etapas.rs`. **Hoje ninguém o muda: a partida fica na 1.**

## Para o agente do combate: ligar a troca (marco `FirstDrive`)

1. No **começo** do corte, ponha `BodyStage(2)`.
2. Durante 3,0 s, peça a animação `crescendo` com o segundo contado pela regra (`held: Some(segundo)`), como já se faz com
   os golpes em `blow_clip`.
3. Depois, nada: ele segue na forma 2 em tudo.

O desenho faz o resto. Até 1,2 s ainda aparece a forma 1, e a 2 já espera escondida. O manto sai das costas dele, fecha-se na
frente em 0,95 s e esconde tudo. Em 1,2 s, lá dentro, um corpo toma o lugar do outro. De 1,3 s em diante o pano se rasga de
cima a baixo, e ele sai crescendo até 2,1 s.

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

## Portas

Na forma 2 ele passa dobrado (`estreito` e `estreito_correndo`, trocados sozinhos no vão): no máximo 2,37 m de altura,
numa porta de 2,60 m. O golpe da porta começa em 2,65 m, com o braço no alto: a garra pode cruzar a verga em 5 cm por uma pose.
De pé, com o braço erguido, a garra chega a 3,85 m, sob o teto de 4,2 m.

## Para fotografar e filmar

`parado` agora é um laço de 3,2 s, em que ele respira. Quem o pedir com o segundo contado (`held`), como o filme, passa o
segundo com `% 3.2`: acima disso ele fica na última pose.

O corte inteiro, 37 fotos a 12 por segundo (as poses dele mudam 12 vezes por segundo):

`DEPLOY_ETAPA=2 DEPLOY_POSE=crescendo bevy/target/release/deploy-de-sexta-bevy fotos pasta m-troca`

`DEPLOY_ETAPA=2` escolhe a forma em qualquer cena. `DEPLOY_POSE=animação:segundo` prende uma pose; sem o segundo, vale o
passo da cena. `m-corpo` fotografa frente, perfil e costas, com a lanterna e no escuro; `DEPLOY_OLHO` põe a câmera onde se
quiser. As fotos desta pasta usaram `DEPLOY_OLHO=-0.6,1.7,-35.7,-4,1.55,-36.5`.
