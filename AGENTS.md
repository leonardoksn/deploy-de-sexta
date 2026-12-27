# AGENTS.md

Guia para agentes de código neste repositório. Responda e documente em **português (PT-BR)**.

## O projeto

Deploy de Sexta: jogo de terror 3D em **Rust**. Não há mais Godot nem Blood; não recrie arquivos deles. O que o jogo é está em `README.md`; as regras detalhadas, em `rust/README.md`.

## Arquitetura

```
rust/src (regras, andar, falas, som)  ←  bevy/nucleo (sem Bevy)  ←  bevy/src (Bevy)
```

- **`bevy/` é o jogo publicado** (Bevy 0.20.1, versão exata). O ECS só existe em `bevy/src`, e nenhum plugin decide regra.
- **`rust/` é a fonte das regras** e também um programa próprio, com raylib e sem crates. Não é código morto: `bevy/nucleo` compila `rust/src` por `#[path]`, sem cópia. Mudar uma regra lá muda os dois jogos.
- Um módulo novo em `rust/src/gfx`, `game` ou `high` precisa ser ligado em `bevy/nucleo/src` se o Bevy for usá-lo. `rules`, `world` e `audio` entram inteiros.
- `bevy/nucleo/src/gfx/rl.rs` faz o papel da raylib: anota o que a interface mandou desenhar.

| Onde | O quê |
| --- | --- |
| `rust/src/rules/` | regras puras; os números de equilíbrio ficam em `tuning.rs` |
| `rust/src/world/` | andar, Daniel, jogador, itens, robôs de teste |
| `rust/src/names.cfg` | nomes da empresa, das pessoas e dos sistemas |
| `rust/docs/roteiro.json` | falas; `SPOKEN`, em `world/script.rs`, escolhe as usadas |
| `rust/docs/mapa-aprovado.json` | planta aprovada; testes comparam o andar com ela |
| `docs/superpowers/` | desenhos e planos das funções já feitas (registro histórico) |

## Comandos

```sh
cd bevy
cargo run --release
cargo test --release --workspace
cargo clippy --release --workspace --all-targets -- -D warnings
cargo fmt -p deploy-de-sexta-bevy      # sempre com -p: sem ele, reformata rust/

cd rust                                # pede a raylib em ~/.local/raylib/link (veja rust/README.md)
./test.sh                              # testes rápidos e clippy
./test.sh --tudo                       # também as partidas simuladas; uma vez por lote, antes da main
```

Fotos sem janela, para conferir mudança visual: `bevy/target/release/deploy-de-sexta-bevy fotos <pasta> [nomes]`. Olhe as imagens antes de dizer que ficou certo.

## Regras que os testes cobram

- Nenhum nome próprio escrito no código: use os de `names.cfg`.
- A versão é igual em `bevy/Cargo.toml` e `rust/Cargo.toml`.
- Um campo novo no estado da partida é classificado em `rust/src/world/snapshot_tests.rs` (salvo ou não).

## Cuidados

- **Não compile em `/tmp`**: é memória. `target/` e cópias ficam em disco.
- `artifacts/` está no `.gitignore`; relatos e fotos que devem ficar entram com `git add -f`.
- `assets/`, `rust/sounds/` e `bevy/modelos/` são lidos ao compilar ou ao abrir. Antes de apagar um arquivo, procure o nome dele em `rust/src` e `bevy`.
- Asset externo novo só vale CC0 ou CC BY, registrado em `CREDITS.md` (e em `docs/audios.md`, se for som).
- Mudou tecla ou regra: atualize `rust/README.md`, `rust/LEIA-ME.txt` e, se couber, `README.md`.

## Git e publicação

- Conventional commits em português, no imperativo, com linhas de até 72 caracteres.
- Vários worktrees trabalham ao mesmo tempo. A integração é a branch `terceira-pessoa`: junte lá, rode a suíte completa uma vez e só então leve à `main`.
- A tag `vX.Y.Z-rust` dispara a release (`.github/workflows/release.yml`). Só crie depois do ok do dono, que joga antes.
