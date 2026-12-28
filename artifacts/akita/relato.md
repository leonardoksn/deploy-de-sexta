# Vilão novo (Plantonista) e nomes por papel

O Akita foi recusado pelo dono como vilão. O Plantonista foi aprovado por ele depois de ver o modelo.

## O que mudou

- **Modelo:** `bevy/modelos/vilao.glb` (1.700 triângulos, curvado, 2,16 m), gerado na Atlas Cloud/Tripo a partir de conceito
  só de texto, sem foto nem pessoa real. `daniel.glb` e `monstro.glb` saíram; `leo.glb` virou `jogador.glb`.
- **Esqueleto e animações:** os mesmos `parado`, `andando`, `correndo`, `agarrando` e os seis agarrões, medidos de novo.
  O corpo anterior também não tinha clips de queda ou de ferido; o jogo continua usando os mesmos substitutos.
- **Nomes:** `names.cfg` tem `jogador = Leo` e `vilao = Plantonista`. `gerente` continua lido como sinônimo, para não
  quebrar um `nomes.cfg` antigo. O roteiro usa `{vilao}`, `{jogador}` e `{vilao_gago}`.
- **Crachá com foto:** redesenhado para o Plantonista.
- **Docs:** papéis no lugar dos nomes, seção "Como trocar o vilão ou o protagonista", `FONTES.md` reescrito.

Comparação antes/depois: `comparacao.png`. Poses no corredor: `vilao-clips.png`.

## Pendente

- `leo_afraid_3.wav` ainda diz "Daniel". Não toca (fora de `SPOKEN`). Não regravei porque o Maya1 usa a placa de vídeo e
  havia outra medição de desempenho rodando. Comando em `docs/audios.md` (local, sem custo).
- As outras falas que dizem um nome dizem "Leo", que não mudou. As vozes do vilão são as mesmas de antes.
- Manchas escuras finas sob as axilas do modelo, vistas de frente nos renders.
- `cargo fmt --check` acusa diferenças em `bevy/src` (ex.: ordem dos `mod` em `main.rs`) que já existiam; não reformatei.
- Passo 2 (renomear identificadores): só o plano, em `plano-renomear.md`.

## Testes

- `bevy`: `cargo test --release --workspace` (67 e 545 passaram, 0 falhas) e clippy com `-D warnings` limpo.
- `rust`: `./test.sh` (535 passaram) e clippy. `--tudo` não rodou.
- Fotos pelo modo `fotos` (11 e 12), olhadas. Ninguém jogou nem ouviu.
