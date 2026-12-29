# Posturas do monstro e as animações delas

Lista final para o modelo. O nome à direita é o da animação no arquivo; quando ela existe, entra sozinha, e o improviso de hoje (corpo inclinado) deixa de valer. Quem liga um ao outro é `clip_of`, em `bevy/src/personagens.rs`.

## Do golpe

| Postura | Animação | Duração | Como toca |
| --- | --- | --- | --- |
| `Raise` | `erguendo` | 0,6 s | aviso: a garra sobe e fica no alto. Uma vez; a última pose segura |
| `Strike` | `golpeando` | 0,35 s | a garra desce. **A primeira pose já é a do acerto.** Uma vez; a última segura (até 2 s parado, se acertou) |
| `Draw` | `armando` | 0,6 s | aviso no vão de uma porta: a garra recua à altura do peito. Uma vez; a última segura |
| `Thrust` | `estocando` | 0,35 s | a garra sai reta para a frente. A primeira pose já é a do acerto. Uma vez; a última segura |
| `Missed` | `desequilibrado` | 0,55 s | depois de errar, dos dois golpes: a garra lá embaixo, o corpo caído para a frente, e ele se recompõe. Uma vez |
| `Rise` | `levantando` | livre | refazer-se depois de derrubado. Só na fase 2; ainda não é usada |

- **Quem anda é a regra.** Nos últimos 0,2 s do aviso o corpo avança até 0,69 m (0,95 m atrás de quem corre; até 1,5 m no confronto). As animações ficam no lugar: nada de deslocar a raiz.
- **Alcance:** no acerto, a ponta da garra fica a 1,23 m do meio do corpo, à frente, nos dois golpes.
- **Vão de porta:** 1,2 m de largura por 2,6 m de altura. `armando` e `estocando` têm de caber nele inteiras, com os chifres. `erguendo` e `golpeando` nunca tocam ali.
- **O tempo é o da regra**, não o do relógio da animação: se o golpe atrasa (depois do rollback ele trava 0,4 s), a pose para junto.
- **Mudança na sua `golpe` de 0,9 s:** aqui a descida e a volta são duas. A descida é `golpeando`; a volta, `desequilibrado`.

## As que já existiam

| Postura | Animação | Como toca |
| --- | --- | --- |
| `Walk`, parado | `parado` | repete |
| `Walk`, andando | `andando` | repete, pelo chão percorrido |
| `Chase` | `correndo` | repete, pelo chão percorrido |
| `Reach` | `agarrando` | abre porta ou esconderijo; o nome é antigo, e não há mais agarrão |
| `Stoop` | `abaixando` | olha embaixo de uma mesa |
| `Hurt` | `ferido` | leva um tiro |
| `Kneel` | `ajoelhando` | no confronto |
| `Fallen` | `caindo` | uma vez, e fica no chão |

`estreito`, o andar encolhido no vão de uma porta, é do modelo: a regra não tem postura para ele.

## Do jogador

Falta um gesto de **enfaixar**: 3 s, parado, as duas mãos, a esquerda dando voltas no antebraço direito, com o rolo de gaze na mão. Por enquanto o jogo soma `ler` (braço direito erguido) e `chave` (mão esquerda). `beber`, `cafe` e a caneca do `jogador.glb` não se usam mais.
