# Receitas

Os arquivos a mexer em cada tarefa repetida. Caminhos sem prefixo são de `rust/src`.

## Fala

- `rust/docs/roteiro.json`
- `world/script.rs`: `SPOKEN` (quais linhas se dizem); momento novo pede também a constante `Pool`
- `world/speech_tests.rs`: momento novo entra em `every_pool`
- quem a diz, em `world/`

## Item (`Thing`)

- `world/tricks.rs`: `Thing`, `THINGS` e o nome
- `rules/save.rs`: `THINGS` (o nome no arquivo salvo)
- `world/search.rs` (o que o caracteriza), `world/pack.rs` (uso e forma do modelo)
- `gfx/pack_screen.rs` (a legenda), `gfx/exam_screen.rs` (como é visto de perto)
- quem o põe no andar e o usa, em `world/`
- `rust/README.md`

## Cena de foto

- `game/shots_<tema>.rs`: um método `pub(super) fn` em `impl Shots`
- `game/tools.rs`: uma linha no fim de `OFFICE` ou `MARKET`
- tema novo: também é um módulo novo

## Campo de estado da partida

- a estrutura que o guarda, em `world/`
- `world/snapshot_tests.rs`: `fingerprint` diz se é salvo; salvo, `busy_night` tem de mudá-lo
- salvo, também: `rules/save.rs` (`saved_fields!`) e `world/snapshot.rs` (`snapshot` e `restore`)

## Módulo novo

- `gfx/`: `bevy/nucleo/src/gfx/mod.rs`
- `game/`: `bevy/nucleo/src/game/mod.rs`
- `high/`: `bevy/nucleo/src/high.rs`
- `rules/`, `world/`, `audio/`: o `mod.rs` da própria pasta
- `bevy/src/`: `bevy/src/main.rs`
