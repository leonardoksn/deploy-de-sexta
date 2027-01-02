# AGENTS.md

Guia para agentes de código neste repositório. Responda e documente em **português (PT-BR)**.

## O projeto

Deploy de Sexta: jogo de terror 3D em **Rust**. O jogo é um só, no Bevy. Não há mais Godot, Blood nem o programa em raylib; não recrie arquivos deles. O que o jogo é está em `README.md`; as regras detalhadas, em `rust/README.md`.

## Arquitetura

```
rust/src (regras, andar, falas, som)  ←  bevy/nucleo (sem Bevy)  ←  bevy/src (Bevy)
```

- **`bevy/` é o jogo** (Bevy 0.20.1, versão exata). O ECS só existe em `bevy/src`, e nenhum plugin decide regra.
- **`rust/src` é a fonte das regras e das telas**, em Rust puro. Não tem `Cargo.toml` e não é código morto: `bevy/nucleo` compila esses arquivos por `#[path]`, sem cópia.
- Um módulo novo em `rust/src/gfx`, `game` ou `high` precisa ser ligado em `bevy/nucleo/src`: sem isso não compila nem roda os testes dele (um teste acusa). `rules`, `world` e `audio` entram inteiros.
- `bevy/nucleo/src/gfx/rl.rs` é onde as telas desenham: anota o que elas mandam, e `bevy/src/interface.rs` leva à placa.

| Onde | O quê |
| --- | --- |
| `rust/src/rules/` | regras puras; os números de equilíbrio ficam em `tuning.rs` |
| `rust/src/world/` | andar, vilão, jogador, itens, robôs de teste |
| `rust/src/names.cfg` | nomes da empresa, das pessoas e dos sistemas |
| `rust/docs/roteiro.json` | falas; `SPOKEN`, em `world/script.rs`, escolhe as usadas |
| `rust/docs/mapa-aprovado.json`, `mapa-aprovado-dois-andares.json`, `mapa-aprovado-mercado.json` | plantas aprovadas; testes comparam os andares com elas |
| `docs/receitas.md` | os arquivos a mexer em cada tarefa repetida |
| `docs/superpowers/` | desenhos e planos das funções já feitas (registro histórico) |

Para achar um arquivo, liste os cabeçalhos `//!` por pasta: `grep -m1 -H '^//!' rust/src/world/*.rs`.

## Comandos

```sh
cd bevy
cargo run --release
./test.sh                              # testes rápidos (regras e Bevy) e clippy
./test.sh --tudo                       # também as partidas simuladas; uma vez por lote, antes da main
cargo fmt -p deploy-de-sexta-bevy      # sempre com -p: sem ele, reformata rust/
```

Fotos sem janela, para conferir mudança visual: `bevy/target/release/deploy-de-sexta-bevy fotos <pasta> [nomes]`. Olhe as imagens antes de dizer que ficou certo. `fotos --lista [nomes] 2>/dev/null` diz os nomes, por grupo, sem desenhar; `fotos --ajuda` explica as variáveis `DEPLOY_*`.
Para achar o que mudou: `python3 tools/comparar_fotos.py <antes> <depois>`, com as duas pastas tiradas com os mesmos nomes (outro filtro muda a imagem; a rodada completa leva mais de 20 min).

## Regras que os testes cobram

- Nenhum nome próprio escrito no código: use os de `names.cfg`.
- A versão é igual em `bevy/Cargo.toml` e `bevy/nucleo/Cargo.toml`.
- Um campo novo no estado da partida é classificado em `rust/src/world/snapshot_tests.rs` (salvo ou não).

## Cuidados

- **Não compile em `/tmp`**: é memória. `target/` e cópias ficam em disco.
- `artifacts/` está no `.gitignore`; relatos e fotos que devem ficar entram com `git add -f`.
- `assets/`, `rust/sounds/` e `bevy/modelos/` são lidos ao compilar ou ao abrir. Antes de apagar um arquivo, procure o nome dele em `rust/src` e `bevy`.
- Asset externo novo só vale CC0 ou CC BY, registrado em `CREDITS.md` (e em `docs/audios.md`, se for som).
- Mudou tecla ou regra: atualize `rust/README.md` e, se couber, `README.md`.

## Economia de contexto

- Saída de comando vai filtrada: só erros, falhas e o resumo.
- Leia o trecho que precisa, não o arquivo inteiro.
- Busca que varre muitos arquivos vai para um subagente, que devolve só a conclusão.
- Olhe fotos apenas em mudança visual, e só as cenas afetadas.
- Terminou a tarefa: registre o que faltar e avise o dono que é hora do `/clear`.

## Git e publicação

- Conventional commits em português, no imperativo, com linhas de até 72 caracteres.
- Vários worktrees trabalham ao mesmo tempo. A integração é a branch `terceira-pessoa`: junte lá, rode a suíte completa uma vez e só então leve à `main`.
- Sessão em worktree próprio roda só `./test.sh`; o `--tudo` é de quem integra, para não rodar duas vezes.
- A tag `vX.Y.Z-rust` dispara a release (`.github/workflows/release.yml`). Só crie depois do ok do dono, que joga antes.
