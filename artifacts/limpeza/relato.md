# Limpeza sobre o commit 14cd62d (branch `leonardoksn/limpeza`)

Sem push, sem merge. Nenhum teste apagado ou mudado em comportamento, nenhum número de equilíbrio tocado.

## O que foi limpo

| Commit | O quê | Linhas |
| --- | --- | --- |
| `6478776` remove: sons antigos | 14 falas dos colegas (`voice_*`), `typing`, `rollback_done`, `totem_busy`, `totem_step` e `reader_alarm`, que o jogo não carrega. O gerador deixou de gravá-los e `docs/audios.md` perdeu a frase sobre dois deles | +4 −8, 19 arquivos de som |
| `1cc2908` remove: texturas em PNG | 29 das 36 texturas não eram carregadas (rostos do vilão humano e dos colegas, paredes, ícones). O gerador ficou só com as 7 usadas | +1 −386, 29 imagens |
| `4a94150` remove: lista de versões | `row_area` e `CONFIRM`, sobra do rollback | −6 |
| `8782213` remove: sem chamada | `FILE_TOP`, `SCREEN`, `place_name` e `SHORT_WORDS` | −18 |
| `c41080c` docs: cabeçalhos de teste | citações a scripts `.gd` e `.blood`, que saíram do repositório | +8 −12 |
| `50e2a77` remove: rascunho de interações | `rust/docs/design-interacoes.md` (colegas, extintor) e a exceção dele em `roles_tests.rs`. Você mandou apagar. Conferido: nada no repositório cita o arquivo. O commit saiu com a suíte completa ainda rodando (sem interrompê-la), e o `./test.sh` passou depois dele | +1 −19 |

Total: 64 arquivos, +14 −449 linhas, 48 arquivos binários a menos (1,7 MB).

Conferências dos geradores: as 7 texturas e os 30 sons regenerados numa pasta à parte saíram iguais, byte a byte, aos do repositório.

## Testes

Antes (14cd62d, `./test.sh`, saída 0, clippy limpo):

```
test result: ok. 89 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 88.84s
test result: ok. 668 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 211.04s
```

Depois de `4a94150`, `8782213` e `c41080c`: os mesmos 89 (Bevy) e 668 (núcleo), com os mesmos ignorados, saída 0 e clippy limpo. Último:

```
test result: ok. 89 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 74.53s
test result: ok. 668 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 183.08s
```

No commit final (`50e2a77`), saída 0 e clippy limpo:

```
test result: ok. 89 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 56.44s
test result: ok. 668 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 190.42s
```

Os dois commits de assets (`6478776`, `1cc2908`) **não** tiveram uma rodada própria: foram feitos enquanto a base compilava. Nenhum arquivo removido é lido na compilação, e as rodadas seguintes partem deles.

### Suíte completa (`./test.sh --tudo`)

**Não terminou.** Rodou sobre `c41080c` (antes do último commit) e, quando este relato foi fechado, estava havia 1 h 39 min na parte do Bevy, sem nenhuma falha até ali e sem nenhuma linha `test result`. Faltava a medição lenta `robo::tests::medida_de_como_acabam_as_noites_do_robo`, e depois o núcleo inteiro. A máquina estava com carga entre 60 e 200, pelas suítes de outros agentes. Saída em `artifacts/limpeza/tudo.log`. **Precisa rodar até o fim antes da `main`.**

## Guardado por decisão sua

- **O vilão trancando portas** (`HE_LOCKS_DOORS = false`, `he_locks`, `his_lock`): você mandou guardar. Não é candidato a remoção.

## O que ficou de fora, e por quê

- **Duas falas do roteiro que `SPOKEN` não usa** ("Não dá pra ver nada. Cadê a lanterna?" e "Está carregada."). Um teste diz que o cortado fica no arquivo, e tirá-las desloca os índices e as gravações.
- `WEAPON_AT`: sem uso no código, mas o `rust/README.md` o cita como o ponto da arma.
- `Z_WAITING`, `D_ROOM_5`, `S_ELEVATOR`, `S_SEARCH_WORK`: sem uso, mas fazem parte de tabelas numeradas.
- `allow(unused_imports)` em `world/mod.rs`: não testei tirar; a `ato1-combate` insere linhas ali.
- Os sons antigos que têm versão nova (`assets/sounds`): ficam de propósito, para voltar atrás e como referência de volume dos geradores.
- `docs/superpowers/` e `bevy/PLANO.md`: registro histórico.

## Achado e não mexido (áreas de outros agentes)

- **`rust/README.md`, "Números do vilão e da luz", está errado**: diz "correr não cansa", e hoje há fôlego. O "desiste 1,3 s depois" também não bate com a tabela da caçada. A `ato1-combate` reescreveu essa linha e manteve o "correr não cansa": vale avisar quem está nela.
- `rust/README.md`, mercado: "Ninguém anda por lá ainda" é ambíguo, já que o jogador anda por lá com `DEPLOY_ATO=2`.
- Cabeçalhos que ainda citam o Godot: `world/robot.rs`, `world/robot_tests.rs`, `rules/tuning.rs`, `rules/brain_tests.rs` (este cita até os colegas).
- `market_robot.rs:144` repete um trecho de `market_round.rs:84`.
- `bevy/src/gestos.rs`: `caneca` e `extintor` continuam na lista só para ficarem escondidos; saem junto quando o modelo do jogador for refeito.
- `ManagerTuning` e afins ainda usam "Manager/gerente" para o monstro. A chave `gerente` do `names.cfg` é compatibilidade e deve ficar.

## O que não conferi

- Não joguei nem tirei fotos: as mudanças no código são remoções sem chamada e comentários.
- A busca por código morto foi por nome (script próprio) e pelo clippy. Não pega cadeias que só se chamam entre si, nem campo gravado e nunca lido com nome repetido em outro lugar.
- Não fiz uma varredura de duplicação além de blocos quase idênticos, nem revisei nomes confusos um a um.
- Simulei o merge com `terceira-pessoa`, `ato1-combate`, `filme-combate`, `filme`, `forma2` e `criaturas-digitais`: nenhum conflito nos arquivos que mudei. Só vale para o que está commitado nelas.
- A linha `Co-Authored-By` dos commits diz "Claude Opus 5.6", como foi pedido; quem executou foi o Claude Sonnet 5.6. Dá para corrigir antes do merge.
