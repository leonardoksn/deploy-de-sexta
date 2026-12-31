# Como o jogo usa os corpos

Os dois arquivos olham para -Z, em metros, com os pés na origem, como os de hoje. **Uma parte é um material:** cada
material vira uma peça à parte no Bevy, com o nome dele em `GltfMaterialName`. Para esconder uma parte, ponha
`Visibility::Hidden` nas peças com aquele nome.

## A criatura menor: `criatura.glb`

| Material | O que é | Quando aparece |
| --- | --- | --- |
| `criatura` | pano, braço e máscara | sempre |
| `uniforme` | camisa e avental de loja, por cima do pano | só no Mostruário e no Treinamento; nas outras, escondido |

Onde a ação é a mesma do monstro, o nome também é.

| Animação | Dura | Como toca | O que mostra |
| --- | --- | --- | --- |
| `parado` | pose única | fixa | em pé, imóvel: passa por manequim |
| `acordando` | 2,0 s | uma vez | só a máscara vira, espera, e depois o braço desprende |
| `caido` | pose única | fixa | um monte de pano, com os dedos aparecendo |
| `mexendo` | 2,5 s | uma vez, de tempos em tempos | algo sobe por baixo do pano, e a mão sai |
| `levantando` | 2,6 s | uma vez, depois de `caido` ou `mexendo` | a mão puxa o chão e o pano sobe pela máscara |
| `andando` | 2 m por volta | pelo passo, com a mesma conta de `phase_of` | dois arrancos por volta, com o braço na frente |
| `erguendo` | 0,6 s | uma vez | o aviso: a mão a 1,88 m |
| `golpeando` | 0,8 s | uma vez | acerta em 0,07 s; a mão chega a 1,09 m do centro dela |
| `ferido` | 0,9 s | uma vez, sem transição | o pano dobra para trás e ela quase cai |
| `murchando` | 1,6 s | uma vez, e fica na última pose | o braço some para dentro, e o pano assenta vazio |

- Em pé ela tem 1,67 m de altura e 0,69 de largura. No chão, 1 m de largura.
- `murchando` acaba quase na pose de `caido`, mais rasa e sem a mão. No ato 2, `levantando` serve para erguê-la de novo.
- Ela não tem pernas nem luz própria que se veja de longe. No escuro total, só aparece com algo claro atrás.
- Deixe a sombra ligada e sem descarte pela caixa (`NoFrustumCulling`), como no monstro.

## As etapas do monstro: `vilao.glb`

> **Cancelado em 30/12.** O monstro tem só duas formas: vale `artifacts/forma2/nota.md`. O que segue é registro.

O jogo já escolhe sozinho: basta mudar o recurso `BodyStage` (de 1 a 4), em `bevy/src/etapas.rs`. Ele esconde e mostra as
partes, troca as animações que têm versão da etapa e muda o tamanho. **Hoje ninguém o muda: a partida fica na 1.**

| Material | Etapas | O que é |
| --- | --- | --- |
| `pele`, `fenda` | todas | corpo e primeira fenda |
| `manto` | 1 | o de sempre, preso aos pulsos |
| `manto_2` | 2 e 3 | rasgado, solto do cotovelo para baixo |
| `manto_4` | 4 | aberto, dos ombros até o chão, mais largo |
| `chifres_3` | 3 em diante | as pontas crescem para a frente |
| `chifres_4` | 4 em diante | outro par, para cima |
| `fenda_2` | 4 em diante | a segunda fenda |

Na etapa 4 o corpo é 1,12 vez maior, e a ponta dos chifres fica a 4,2 m, rente ao teto.

**Trocam sozinhas:** `encarando_2`; `parado_3`, `andando_3`, `correndo_3`, `estreito_correndo_3`, `golpeando_3`; `parado_4`,
`andando_4`, `estreito_4`, `estreito_correndo_4`. As outras servem em todas as etapas.

**A partida tem de pedir pelo nome:**

| Animação | Dura | Como toca |
| --- | --- | --- |
| `de_joelhos` | 2,0 s | uma vez, em qualquer etapa; cai em 0,4 s e fica na última pose o tempo que a regra quiser |
| `levantando_dos_joelhos` | 2,1 s | uma vez, depois dela; a cabeça sobe antes do corpo |
| `crescendo` | 3,0 s | uma vez; passe `BodyStage` a 4 em **1,1 s**, quando ele está fechado e a troca de manto não se vê |
| `arrombando` | 1,2 s | uma vez, com ele andando 2,3 m; o ombro chega à porta em 0,33 s, e até 0,77 s ele cabe no vão |
| `refazendo` | 1,0 s | uma vez, com ele andando 2 m; acaba no passo em que `andando_4` começa |

- `golpeando_3` acerta na segunda pose, como `golpeando`, e **outra vez em 0,5 s**, com a esquerda. A regra só conta o
  primeiro acerto, e pode cortar o segundo se passar a `presa` antes disso.
- Em `encarando_2` só a cabeça vira, de 0,3 a 1,7 s; o corpo vai atrás até 3 s. A regra precisa esperar esse tempo.
- **Etapas 5 e 6:** entram como mais linhas nas duas tabelas de `etapas.rs` (e `LAST`). Os quatro braços pedem ossos novos.

## Para fotografar

`DEPLOY_MODELO=criatura.glb DEPLOY_SEM_PARTE=uniforme DEPLOY_POSE=golpeando:0.1 deploy-de-sexta-bevy fotos pasta m-de-frente`

`DEPLOY_ETAPA=3` escolhe a etapa do monstro. As duas primeiras variáveis são novas e só valem para o corpo do monstro nas cenas de foto; `m-no-chao` aponta a lanterna para baixo.
