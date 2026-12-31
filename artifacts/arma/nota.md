# O revólver do vigilante

Modelo novo da arma de fogo do ato 1. **Não está ligado ao jogo**: o jogo continua com a arma velha até alguém trocar.

## O que estava ruim na velha

- Parece brinquedo: uma pistola feita de blocos lisos, cinza-azulada, sem desgaste.
- Não tem tambor, cão nem madeira. De lado e de frente é uma caixa com um cabo.
- Na mão ela é aumentada uma vez e meia e brilha por inteiro: fica do tamanho do antebraço, como uma lâmpada.
- No armário, flutua de pé: o cabo atravessa a prateleira.
- Na tela de exame ela **não existe hoje**. A mochila só mostra o texto "pistola". Para a foto "antes", eu a pus ali.

## O que foi feito

Um revólver 38 de cano médio, sem marca e sem texto: tambor de seis câmaras, cão, guarda-mato, gatilho, vareta e mira. O cabo é
de madeira escura; o aço é gasto nas quinas e tem ferrugem no cano. São 1.290 triângulos com as seis balas (41 cada uma), sem textura.

| Arquivo | O que é |
| --- | --- |
| `bevy/modelos/gerador/revolver.py` | o gerador (`gerador/construir.sh revolver`) |
| `bevy/modelos/revolver.glb` | o modelo com as partes separadas |
| `rust/src/world/revolver_malha.rs` | a mesma malha, gravada pelo gerador; não mudar à mão |
| `rust/src/world/revolver.rs` | `Mesh::revolver(onde, balas, aberto)`, com dois testes |

A malha também sai em Rust porque a tela de exame não lê `.glb`. A mesma função serve aos três usos; o `.glb` fica de reserva.

## As partes

`corpo`, `cao`, `gatilho`, `tambor` e `bala_1` a `bala_6`, presas ao tambor. A `bala_1` é a de cima; as outras seguem contra o
relógio, para quem vê a arma de trás. O cano aponta para -Z, em metros e em tamanho real (cerca de 20 cm).

**Esconder uma bala.** Em Rust, `balas` é uma lista de seis: `[true, true, false, true, true, true]` tira a terceira. No `.glb`,
esconda a parte `bala_3`. Sem ela aparece o furo escuro da câmara.

**Abrir o tambor.** `aberto` vai de 0 a 1. No `.glb`, gire `tambor` em volta do eixo do cano, 92 graus para a esquerda. A contagem só
se lê com ele aberto e visto de trás. Com ele fechado, veem-se as pontas de algumas balas de frente e um fio de latão de lado.

**Onde a mão segura.** A origem do modelo (0, 0, 0) fica no alto do cabo, na altura do gatilho.

## Medidas que usei nas fotos

Só na minha cópia de fotos; quem ligar pode partir delas.

| Uso | Medida |
| --- | --- |
| Na mão | escala 1,35 (a velha usa 1,5). Brilho como hoje: 7 na mira e 11 abaixada |
| Apontada | da mão: 0,10 à frente, 0,02 à direita, 0,015 acima |
| Abaixada | da mão: 0,07 à frente, 0,05 à direita, 0,02 abaixo; bico 50 graus para baixo e 35 para fora |
| No armário | escala 1, deitada: `placed(v3(WEAPON_AT.x + 0.005, 1.012, WEAPON_AT.z), v3(0.0, yaw do armário + 90.0 + 12.0, -90.0))` |
| No exame | a mesma base do grampeador (giro de -90 graus); a foto do tambor aberto usa giro 115 e inclinação 14 |

**Escala das outras coisas na mão.** O pé de cabra (62 cm) e o celular, que é a lanterna, estão em tamanho real. Só a arma é aumentada.
Em 1,2 o revólver fica mais próximo do real, mas some mais cedo no escuro; por isso fiquei em 1,35.

## Para quem for ligar

- **O tambor tem seis câmaras, e a regra de hoje é de quatro tiros** (e caixas de quatro). Alguém precisa decidir: passar a seis, ou
  deixar duas câmaras sempre vazias. Não mexi na regra.
- O jogo escreve "pistola", "pistola vazia" e "pistola e cartuchos". Precisa virar "revólver".
- A arma precisa entrar na mochila como coisa que se examina.
- As fotos de exame têm a legenda "Grampeador" porque usei o lugar dele.

## O pé de cabra

**Atualização:** foi refeito depois desta nota; veja `pe-de-cabra.md`. O que segue é sobre o velho.

**Está fraco.** É um cano reto de seis lados, de um vermelho só, com três caixas nas pontas: não tem a curva nem a unha rachada, e de
longe parece um cabo de vassoura pintado. Não o refiz. Fotos: `fotos/pe-de-cabra-lado.jpg` e `fotos/pe-de-cabra-frente.jpg`.

## O que não ficou bom ou não foi provado

- De costas, apontada e com a lanterna acesa, a luz da mão estoura e a arma vira uma mancha clara. Isso já acontecia com a velha: vem da
  luz, não do modelo.
- No jogo normal, de costas, a arma ocupa poucos pontos da tela. No escuro vê-se que há uma arma, mas não que é um revólver.
- Abaixada, o cabo quase some no escuro e a arma parece um pouco solta da mão. A mão do corpo não fecha os dedos no cabo.
- Só vi fotos paradas. Não vi a arma em movimento, nem atirando, nem recarregando.

## Fotos

Em `artifacts/arma/fotos/`: `antes-e-depois.jpg` (tudo junto, a velha à esquerda de cada par), `lado-a-lado-*.jpg` (cada par, ampliado),
`antes-*.jpg` e `depois-*.jpg` (a tela inteira) e `estudio.jpg` (o modelo fora do jogo, de nove lados).
Cenas: `armario`, `costas`, `costas-baixa`, `lado`, `lado-baixa`, `frente`, `escuro`, `escuro-baixa`, `exame` e `exame-aberta`.

## Testes

`./test.sh` neste branch: 90 do Bevy e 670 das regras passaram, nenhum falhou, clippy sem aviso. Não rodei as partidas simuladas
(`--tudo`): nada do jogo chama a arma nova ainda.
O branch local `foto-arma` tem o remendo que usei só para fotografar; não é para juntar.
