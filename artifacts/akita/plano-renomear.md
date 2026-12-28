# Passo 2: identificadores por papel (NÃO iniciado; espera o "pode renomear")

Hoje: cerca de 1.200 ocorrências de `daniel`/`leo` em `.rs`, `.py`, `.sh`, `.toml` e `.yml`.

## Antigo → novo

| Antigo | Novo |
| --- | --- |
| `rust/src/world/daniel.rs`, `mod daniel` e os testes `daniel_*` | `villain.rs`, `mod villain`, `villain_*` |
| `o.daniel`, `Daniel*` (tipos), `draw_daniel`, `tick_daniel`, `walk_daniel`, `turn_daniel` | `o.villain`, `Villain*`, `draw_villain`… |
| `with_daniel`, `without_daniel`, `IS_DANIEL`, `hit_daniel`, `fell_daniel`, `daniel_*` | os mesmos com `villain` |
| `Speaker::Daniel`, `Speaker::Leo` | `Speaker::Villain`, `Speaker::Player` |
| `LEO_*` (grupos de falas) | `PLAYER_*` |
| `IS_LEO`, `leo_feet`, `leo_beard`, `ombro_do_leo` | `IS_PLAYER`, `player_feet`… (`self.player` já existe: não criar `hero`) |
| `rust/sounds/voices/daniel_*.wav`, `leo_*.wav` e as chaves em `generate_voices.py` e `voices.rs` | `villain_*`, `player_*` (`git mv`, sem regravar) |
| `gerador/leo.py`, `FOTO_LEO` | `personagem.py`, `FOTO_JOGADOR` |
| `agarrao.py`: variáveis `leo`, `daniel` e o mapa `key` | `jogador`, `vilao` (some o mapa) |
| cena `daniel` de `medir`/`janela`/`measure` | `vilao` (atualizar os dois README) |

Ficam como estão: `step_manager_*`, `nucleo`, `docs/superpowers/`, `artifacts/`, `Leonardo` (autoria).

## Como fazer com segurança

1. Só depois de juntar os commits pendentes do outro agente; ramo limpo, a partir de `terceira-pessoa`.
2. Arquivos primeiro (`git mv`), depois uma troca por palavra inteira, a partir da lista acima (nunca `s/leo/…/` solto).
3. `salvar/carregar`: conferir em `snapshot_tests.rs` e no formato salvo se algum nome de campo vai para o disco.
4. `cargo test` e `clippy` nos dois, `./test.sh --tudo` uma vez, e comparar fotos 11 e 12 com as de antes.
5. Um commit só com a troca, sem mudança de comportamento.

## Teste que proíbe os nomes

Em `rust/src/names_tests.rs`: varrer `rust/src` e `bevy/**/*.rs` (fora de `target/`) e falhar se algum identificador,
texto ou nome de arquivo contiver o `jogador` ou o `vilao` padrão, ou `daniel`/`leo` como palavra entre `_`.
Os nomes vêm de `Names::parse("")`, para o teste não precisar escrevê-los.
