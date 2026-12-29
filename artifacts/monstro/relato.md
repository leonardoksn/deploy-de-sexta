# O corpo suspenso, fase 0: aparência

Só a aparência, para o dono aprovar. Comportamento, sentidos, falas, planta e nomes não mudaram. O modelo novo já está no
lugar do antigo **neste worktree**; nada foi para a `main`.

**A origem mudou no meio do trabalho** (de elevador para software). O aviso chegou com o 3D já pronto, então segui com
ele, sem gastar mais. O que trocar está em "Com a origem de software".

## Veja primeiro

1. `antes-depois.png`: o vilão de hoje à esquerda, o novo à direita, nas mesmas cinco cenas.
2. `em-jogo/5-agarrao.png`: de perto, com a lanterna. É onde o rosto melhor se lê.
3. `em-jogo/3-diante-da-porta.png` e `em-jogo/2-escuro.png`.
4. `modelo/`: o corpo limpo, com os cabos (frente, três quartos, perfil, costas).

## O que foi feito

- **Conceito** (`conceito/`): quatro imagens. A escolhida é `2-frente-escolhida.png`: o rosto inteiro é chapa, os braços e as
  pernas estão soltos do corpo (o que o 3D precisa) e ela é realista. A `1` foi recusada: parecia desenho, com a chapa colada
  no rosto. A `3` (perfil) acertou a pose, mas pôs cabos demais. A `4` (corredor) é a referência de clima.
- **Modelo:** 1.956 triângulos (1.700 do corpo e o resto nas quatro argolas), textura de 256 px e 48 cores. O alto fica a
  2,15 m do chão.
- **Pose:** ombros içados, cabeça caída de lado, membros soltos, só a ponta dos pés no chão.
- **Quatro pontos de amarração** no arquivo do corpo: dois nos ombros e dois nas costas.
- **Cabos no jogo** (`bevy/src/cabos.rs`): vão do corpo ao teto, a 4,2 m. Na porta, os da frente descem em diagonal por baixo da
  verga e os de trás afrouxam. São só desenho: não batem em nada nem mudam regra.
- **Brilho:** tirei o reflexo do material do vilão, que de perto o deixava branco sob a lanterna.
- **Fotos:** oito cenas novas, `m-*`, no modo `fotos`; `DEPLOY_PRIMEIRA=1` fotografa em primeira pessoa.

## Custo

| Chamada (Atlas Cloud) | Entrada | US$ |
| --- | --- | --- |
| Nano Banana 2, texto para imagem: frente | só texto | 0,08 |
| Nano Banana 2, edição: frente escolhida | texto e a minha imagem | 0,08 |
| Nano Banana 2, edição: perfil | texto e a minha imagem | 0,08 |
| Nano Banana 2, edição: corredor | texto e a minha imagem | 0,08 |
| Tripo H3.1, imagem para 3D | a frente escolhida | 0,22 |
| **Total** | | **0,54** |

A primeira linha é o preço de tabela: a resposta do serviço trazia a cobrança ainda pendente. Usei as 4 imagens do limite e
1 das 2 gerações 3D.

## O que ficou bom

- A silhueta: ombros em ponta, cabeça caída e cabos subindo. Diante da porta, não se confunde com uma pessoa em pé.
- O rosto de perto: chapa amassada, sem olhos nem boca.
- Ao lado do vilão antigo, ele não estoura em branco.

## O que ficou ruim

- **A 8 m, em primeira pessoa, quase some.** É um vulto cinza na névoa, e o antigo se lê melhor ali por causa da camisa
  clara. Dá para clarear a pele, mas de perto ela já está no limite.
- **Parece vestir um pano.** Era para ser pele solta no quadril, e lê-se como tanga, na frente e nas costas.
- **De perto, a pele fica creme** e lembra estátua. Podia ser mais suja.
- **No escuro ele fica azul.** A regra das luzes ainda põe a tela de um celular na mão do vilão. Não mexi, por ser regra. Por
  isso a foto não é uma silhueta pura.
- **Na porta, os cabos ficam finos e serrilhados.** A diagonal se vê, mas é preciso procurar; os de trás mal aparecem.
- **Os cabos trocam de lugar de repente** ao chegar à porta: falta a animação.
- **Em terceira pessoa**, a câmera olha de cima e corta parte dos cabos, e a lanterna ainda clareia demais o quadril.
- **Mãos e pés são toscos:** dedos em lasca, visíveis nas imagens limpas.
- **Andar, correr e agarrar ainda são de quem pisa no chão.** Ele dá passos com os cabos presos. O jogo não quebra, mas não
  dá para julgar o monstro em movimento.
- As falas e os textos ainda são os do vilão antigo.

## Com a origem de software

- **Serve como está:** silhueta, pose, esqueleto, pontos de amarração e o cálculo dos cabos.
- **Cabos:** trocar cor, grossura e quantidade em `cabos.rs`: pretos e cinzentos, de grossuras diferentes, em feixe, com mais
  barriga. Sem custo de geração.
- **Argolas:** dar lugar a cabos que entram na pele. É geometria feita por código em `personagem.py`; também sem custo.
- **Ferrugem:** é do aço. Trocar por marcas escuras em volta das entradas, em `reduzir.py`.
- **Rosto:** a chapa pode ficar, se a história a explicar. Para outro rosto, uma pintura nova na textura resolve o que for
  plano; uma forma nova pede outra imagem de conceito (o limite acabou) e a segunda geração 3D.

Sugiro fechar a história antes de gastar a segunda geração, e aproveitar a mesma para resolver o pano e as mãos.

## O que a fase 1 precisa

1. Parado: balanço lento, com atraso entre o corpo e os membros.
2. Andar e perseguir: arrastado pelos cabos, aos trancos, sem passo.
3. Agarrão: içar e largar, com o par do jogador. Os seis de hoje foram medidos no corpo antigo, e `agarrao.py` parte da pose
   `parado`, que mudou: é preciso medir de novo.
4. Porta: animar a troca dos cabos.
5. Tirar a luz do celular do vilão e decidir o que o ilumina no escuro.
6. Conferir a leitura a 8 m depois da nova textura.

## Conferência

- `./test.sh`: 75 e 555 testes passaram, nenhum falhou, e o clippy passou. Ficaram de fora 36, entre medições e
  partidas simuladas lentas (`./test.sh --tudo`), que o `AGENTS.md` pede uma vez por lote, antes da `main`.
- As cenas de foto do vilão andando, perseguindo e agarrando rodaram sem quebrar.
- Olhei todas as fotos em jogo em tamanho cheio.
