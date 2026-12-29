# Posturas do monstro e as animações delas

Quem liga uma à outra são `clip_of` e `blow_clip`, em `bevy/src/personagens.rs`. Todas as animações já estão no arquivo.

## Do golpe

| Postura | Animação | Na regra | Como toca |
| --- | --- | --- | --- |
| `Raise` | `erguendo` | 0,6 s | uma vez; a última pose segura. No último décimo de segundo já entra `golpeando` |
| `Strike` | `golpeando` | 0,35 s | a regra acerta na segunda pose, quando a garra chega |
| `Draw` | `erguendo_porta` | 0,6 s | o mesmo aviso, no vão de uma porta |
| `Thrust` | `golpeando_porta` | 0,35 s | o mesmo golpe, em estocada |
| `Missed` | `presa` | 0,55 s | só o segundo puxão (de 0,4 s em diante): o erro da regra é mais curto do que a animação |
| `Defeat` | `derrota` | 2,55 s | depois do golpe que mata |
| `Rise` | `levantando` | sem uso | para a fase 2 |
| `Crawl` | `arrastando` | sem uso | para a fase 2; anda pelo chão percorrido |

- **Quem anda é a regra.** O passo é de até 0,69 m (0,95 m atrás de quem corre, 1,5 m no confronto), nos últimos 0,2 s do aviso. O desenho desconta os 0,9 m que a animação avança (`advance_of`): ele não anda duas vezes nem volta no fim. Quem mudar esse avanço no modelo muda `ADVANCE`.
- **Alcance:** na regra, a garra chega a 1,23 m do meio do corpo. No modelo, a 1,35 m: sobram 12 cm a favor de quem joga.
- **Vão de porta:** 1,2 m de largura por 2,6 m de altura. A regra escolhe a estocada.

## As outras

| Postura | Animação |
| --- | --- |
| `Walk` | `parado`, `andando`; `encarando`, se parou desconfiado |
| `Chase` | `correndo`; `encarando`, antes de começar |
| `Reach` | `agarrando`: abre o esconderijo e enfia a cabeça |
| `Stoop` | `abaixando` |
| `Hurt`, `Kneel`, `Fallen` | `ferido`, `ajoelhando`, `caindo` |

Num vão de porta, `andando` e `correndo` viram `estreito` e `estreito_correndo`.

## Do jogador

Falta um gesto de **enfaixar**: 3 s, parado, a mão esquerda dando voltas no antebraço direito, com o rolo de gaze. Por enquanto o jogo soma `ler` e `chave`. `beber`, `cafe` e a caneca do `jogador.glb` não se usam mais.
