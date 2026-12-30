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

## Para fotografar

`DEPLOY_MODELO=criatura.glb DEPLOY_SEM_PARTE=uniforme DEPLOY_POSE=golpeando:0.1 deploy-de-sexta-bevy fotos pasta m-de-frente`

As duas primeiras variáveis são novas e só valem para o corpo do monstro nas cenas de foto; `m-no-chao` aponta a lanterna para baixo.
