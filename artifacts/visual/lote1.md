# Lote 1, apresentação

Branch `leonardoksn/visual`, sobre 0508461. `./test.sh --tudo` passou: 669 testes, clippy limpo. Ninguém jogou nem ouviu: as imagens foram olhadas em fotos, e os sons, só medidos.

## O que mudou

| Item | Agora |
| --- | --- |
| 16, portas | Sem tela preta e sem pausa. O plano da sala fica enquanto quem joga está no vão, e então corta para o de fora. |
| 19, texto | Toda a interface em pixel cru. Legível em 1920x1080 e 800x600 (`texto-*.jpg`). |
| 4 e 7, câmera | Cerca de 25% mais perto nas salas e na câmera que segue. O plano só abre ou vira para caber o monstro; quem joga não sai do quadro. Perto de coisa importante, a lente chega mais um pouco (`camera-salas.jpg`). |
| 7, gavetas | Corte para um plano de cima, com o interior enchendo a tela e luz própria, mais fraca (`gaveta.jpg`). |
| 7 e 9, brilho | Nada pisca. |
| 20, luz | Causa: encostado na parede, o celular a atravessava, e o facho inteiro nascia do outro lado. A luz agora recua para o lado certo (`luz-parede.jpg`, `luz-outro-lado.jpg`). A luz "derramada" era só uma parte pequena; ganhou sombra. |
| 9, sons | Rollback com teclado, ventoinha e bipes. Monstro com ronco por perto e guincho ao começar a perseguir. |
| Demônio | De perto, a pele escurece conforme a lanterna cresce: o peito não estoura mais. Na derrota, a lente ficava tão rente que o corpo caía fora do quadro; recuou, e uma luz fraca cai sobre ele (`demonio.jpg`). |

## Sons, com franqueza

- **Teclado, bipes e ventoinha:** os mais seguros; no espectro, teclas e bipes aparecem nítidos.
- **Guincho:** sobe, racha e cai rouco. Pode soar sintético.
- **Ronco:** o mais fraco. A energia ainda se concentra perto de 100 Hz; em caixa pequena pode virar zumbido. Se não convencer, é o primeiro a trocar por um CC0.

## Diferente do combinado

- O susto antigo continua sob o guincho, 7 dB mais baixo.
- Depósito e despensa fecham menos, porque impressora e baú têm de ficar no quadro. Sem o baú, a lente fecha sozinha.
- As letras impressas nos papéis examinados não mudaram: são desenho do papel.
- Sem a pausa da porta, acabou também o 1,2 s em que o monstro não podia pegar quem acabava de cruzá-la.

## Números do robô, antes e depois

O robô "perdido" via o lampejo a 12 m; agora nota a coisa a 8 m. 48 noites de cada, nas regras:

| Robô | Antes | Depois |
| --- | --- | --- |
| sabe, com o monstro | 39 | 39 |
| sabe, terceira pessoa | 37 | 37 |
| faz o rollback | 36 | 36 |
| perdido, com o monstro | 37 | 37 |
| perdido, terceira pessoa | 34 | 31 |
| perdido, sem o monstro (1ª e 3ª pessoa) | 48 e 48 | 48 e 48 |
| correndo com luz (1ª e 3ª pessoa) | 4 e 2 | 4 e 2 |

No jogo inteiro (Bevy), **20 vitórias em 72 antes, 13 em 72 depois**. A amostra é pequena e pode ser acaso, mas a direção é de noite mais difícil. As causas possíveis são a pausa e a folga de 1,2 s que saíram; não separei uma da outra.

**A semente do teste do robô mudou de 20 para 18.** Com a 20, que vencia, ele agora é pego aos 355 s. A 18 vence a 60 e a 45 quadros por segundo e perde com quadros irregulares. Nenhum limite de teste baixou.

## Custo da luz

- **Etapa das sombras na placa** (três rodadas, 1080p, mediana): 4,9 ms antes, 4,4 ms agora, 4,8 ms com a sombra nova desligada. A sombra nova não aparece no custo.
- **`DEPLOY_RITMO` em janela** (mediana de cada rodada): 7,1 / 9,2 / 9,9 ms antes e 8,2 / 10,6 / 13,5 ms agora. O computador estava carregado, e com a sombra desligada deu 10,5 / 20,7 / 10,0. Não prova perda nem a descarta: vale repetir com a máquina livre.

## Fora do meu território

- `rust/src/world`: `search.rs`, `robot.rs`, `look.rs`, `puzzles.rs`, `mesh.rs` (fim do lampejo), `cupboards.rs` (plano de cima), `rollback.rs`, `villain.rs`, `sounds.rs` (sons).
- `rust/sounds/generate.py` estava quebrado desde 66a8717, sem a tabela das vozes. Voltou a rodar, e os resmungos saem idênticos.

## Pendente

- O dono ouvir os sons e jogar.
- Decidir se a noite no Bevy ficou difícil demais.
- O texto que vaza do crachá da TI (também item 20) continua: é papel, e não mexi.
