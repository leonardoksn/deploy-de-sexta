# Sala de teste no Bevy

Desenha com o Bevy 0.20.1 as mesmas cenas e câmeras da amostra C (`rust/src/sample/`), para decidir se vale trocar o desenho do jogo. Não é o jogo: não tem menu, som, textos na tela nem controle. O resultado e a recomendação estão em [`artifacts/bevy/report.md`](../artifacts/bevy/report.md).

## Como funciona

O código de `../rust/src` é compilado aqui sem nenhuma mudança. Só uma parte é trocada: `gfx/rl.rs`, a que chama a raylib. A daqui (`src/rl.rs`) anota cada quadro que o jogo desenharia, com modelos, lugares, luzes e câmera, e `src/cena.rs` passa isso para o Bevy.

| Arquivo | O que faz |
| --- | --- |
| `src/rl.rs` | anota o que o jogo manda desenhar |
| `src/materiais.rs` | texturas e modelos do jogo nos formatos do Bevy |
| `src/cena.rs` | luzes, câmera, névoa e efeitos; leitura da imagem pronta |
| `folhas.sh` | monta as folhas lado a lado |
| `src/gente.rs` | os personagens novos no lugar dos de hoje, só nos comandos `modelos*` |
| `modelos/` | Daniel, o monstro e o Michel em `.glb`, e [de onde vêm](modelos/FONTES.md) |

## Como rodar

Pede o Rust 1.101 e um driver Vulkan. Não pede a raylib nem bibliotecas de desenvolvimento do sistema. No Linux, o modo `janela` pede a `libxkbcommon-x11`.

```sh
cargo build --release
target/release/sala-bevy janela            # em um PC com placa de vídeo: o título mostra os quadros por segundo
target/release/sala-bevy fotos <pasta>
target/release/sala-bevy video <arquivo.mp4>   # pede o ffmpeg
target/release/sala-bevy medir daniel 30 10
target/release/sala-bevy abrir
target/release/sala-bevy modelos <pasta>         # fotos dos personagens de hoje e dos novos
target/release/sala-bevy modelos-video <pasta>   # pede o ffmpeg
target/release/sala-bevy modelos-medir
modelos/folhas.sh <pasta> <saída>                # folhas e vídeo lado a lado
```

Para experimentar:

- `SALA_CENA=2-corredor,5-lanterna`: só essas fotos.
- `SALA_QUADROS=6`: menos quadros para a imagem assentar (o normal é 16).
- `SALA_SEM=ssr,ssao,taa,nevoa,contato,final,sombras,adiado`: desliga essas partes.
- `SALA_TEMPOS=1`: escreve o tempo de cada quadro.
