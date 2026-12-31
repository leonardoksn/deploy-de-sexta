# Deploy de Sexta no Bevy

O jogo, desenhado pelo Bevy 0.20.1. As regras vêm de [`../rust`](../rust/README.md). O relato da migração está em [`artifacts/bevy/migracao.md`](../artifacts/bevy/migracao.md); a arquitetura, em [`PLANO.md`](PLANO.md).

As regras, o andar, as falas, o som e as telas são os de `../rust/src`, compilados aqui sem cópia.

| Pasta | O que tem |
| --- | --- |
| `nucleo/` | o jogo sem motor: compila os arquivos de `../rust/src` e anota o que as telas mandam desenhar |
| `src/` | o que é do Bevy: janela, luzes, câmera, personagens, física, interface e som |

## Como rodar

Pede o Rust 1.101 e um driver Vulkan.

```sh
cargo build --release
target/release/deploy-de-sexta-bevy                       # joga
target/release/deploy-de-sexta-bevy robo [semente]        # um robô joga a noite inteira em uma janela
target/release/deploy-de-sexta-bevy janela vilao 20      # joga sozinho em uma janela e diz a velocidade
target/release/deploy-de-sexta-bevy fotos <pasta> [nomes] # uma foto de cada situação, sem janela
target/release/deploy-de-sexta-bevy medir vilao 20       # sem janela, na velocidade que der
target/release/deploy-de-sexta-bevy percurso              # uma volta pelo andar
target/release/deploy-de-sexta-bevy planta [arquivo]      # o andar visto de cima; não pede placa de vídeo
```

As cenas são `titulo`, `pausa`, `parado`, `celular`, `mochila`, `vilao` e `confronto`.

As opções e a partida salva ficam em `~/.config/deploy-de-sexta-bevy/` (ou em `$XDG_CONFIG_HOME`; no Windows, em `%APPDATA%`). A pasta `deploy-de-sexta-rust`, das versões antigas, não é lida.

## Conferir

```sh
./test.sh           # testes rápidos (regras e Bevy) e clippy
./test.sh --tudo    # também as partidas simuladas
cargo fmt -p deploy-de-sexta-bevy
```

`cargo fmt` sem `-p` segue as ligações do núcleo e muda arquivos de `../rust`.

## Teclas

Estão em [`../rust/README.md`](../rust/README.md#controles). O jogo inteiro se joga sem mouse:
`G` segurado mira e o espaço usa o que está na mão, ou atira. Mirando, a arma trava no vilão se o vê; sem
alvo, `A` e `D` viram o corpo. Os botões direito e esquerdo do mouse continuam valendo para mirar e atirar.

## Personagens com esqueleto

Um arquivo em `modelos/`, ao lado do programa, troca o corpo feito por código, sem recompilar. Quem não tem arquivo continua com o corpo de antes.

| Arquivo | Quem |
| --- | --- |
| `vilao.glb` | o vilão |
| `jogador.glb` | o jogador |

O modelo vem em metros, com os pés na origem e olhando para -Z. As animações são achadas pelo nome:

| De quem | Nomes |
| --- | --- |
| os dois | `parado`, `andando` |
| Vilão | `encarando`, `estreito`, `correndo`, `estreito_correndo`, `erguendo`, `golpeando`, `presa`, `erguendo_porta`, `golpeando_porta`, `derrota`, `agarrando`, `abaixando`, `ferido`, `ajoelhando`, `levantando`, `arrastando`, `caindo` |

A que faltar vira `parado`; sem `caindo`, ele tomba de costas. Em `andando` e `correndo`, uma volta da animação são dois passos.

## Câmera

A câmera segue quem joga de longe e do alto. Cada sala fechada tem um plano fixo só, escolhido pelo que se vê dela e
das portas dela, e cada esconderijo tem o seu: ali a câmera fica parada e só gira. `X` recentra atrás do personagem. `V`,
ou Opções, troca tudo isso pela câmera de ombro. Os planos estão em `src/planos.rs`.

Cruzar a porta de uma sala (as de vidro também: a persiana está descida) não escurece nem para nada: o plano da sala fica enquanto quem joga está no vão e a lente o vê, e então corta para o de fora. As regras estão em `src/porta.rs` e `src/planos.rs`.

Nas salas a lente fecha cerca de 25% e só abre ou vira o bastante para caber o monstro que se aproxima; quem joga nunca sai do quadro. Perto de uma coisa que conta (papel, chave, ferramenta), acesa pela lanterna, ela chega mais um pouco: é assim que se nota, porque nada pisca. Abrir uma gaveta ou um armário corta para um plano de cima, com o interior enchendo a tela.

Na derrota, a lente recua atrás de quem caiu, para o corpo e o monstro caberem juntos.

## Print

`F12` grava a tela em qualquer momento, sem pausar, em `prints/` ao lado do `settings.cfg` e do `save.cfg`
(no Linux, `~/.config/deploy-de-sexta-bevy/prints/`), com um `.txt` de mesmo nome dizendo onde e como a partida
estava, e um `.save` que a reabre: `print <arquivo.save>` no jogo, `fotos --print <arquivo.save> [pasta]` para
a foto. O que ele guarda e o que se perde está em [`../rust/README.md`](../rust/README.md#print).

## Para experimentar

- `DEPLOY_ATO=2`: começa no mercado, o lugar do segundo ato, em qualquer modo menos `robo` e `planta`. `mercado` como primeira palavra faz o mesmo para jogar. `janela mercado 60` e `medir mercado 60` passeiam por todas as salas dele.
- `DEPLOY_PRINTS=pasta`: nas fotos, aperta `F12` antes de cada uma e grava ali.
- `DEPLOY_GRAFICOS=leve|baixa|media|alta`: a qualidade nas fotos e medições. `troca` passa por todas.
- `DEPLOY_TELA=1920x1080`: o tamanho das imagens sem janela.
- `DEPLOY_JANELA=1`: `janela` não ocupa a tela inteira.
- `DEPLOY_SEM=ssr,ssao,taa,nevoa,contato,final,adiado,retro`: desliga essas partes.
- `DEPLOY_SEM=derramada,recuo,facho`: o derramado da lanterna sem sombra, a luz sem recuar da parede e sem a máscara do escuro.
- `DEPLOY_OLHO=x,y,z,x,y,z`: nas fotos, põe a câmera no primeiro ponto, olhando o segundo.
- `DEPLOY_ETAPA=2`: o monstro na segunda forma. Nas fotos, `DEPLOY_POSE=animação:segundo` o prende numa pose.
- `DEPLOY_ROBO=1`: o mesmo que `robo`. Ele usa as suas opções, mas não grava nem elas nem a partida.
- `DEPLOY_RITMO=arquivo.csv`: grava a cada segundo os quadros, a sala e o estado da partida, em qualquer modo com janela.
- `DEPLOY_CONTA=1`: o tempo de cada etapa da placa de vídeo.
