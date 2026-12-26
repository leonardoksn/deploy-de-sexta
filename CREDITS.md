# Créditos

O jogo não tem nenhum asset de terceiros. Texturas, fonte e sons são gerados pelos scripts do repositório, só com a biblioteca padrão do Python:

| Arquivos | Script |
| --- | --- |
| `assets/textures/*.png` | `tools/generate_textures.py` |
| `assets/fonts/deploy_pixel.*` | `tools/generate_font.py` |
| `assets/sounds/*.wav` | `tools/generate_sounds.py` |
| `rust/sounds/*.wav` | `rust/sounds/generate.py` |

As falas do Gerente e dos colegas são síntese por formantes feita no mesmo script de sons, sem gravação de voz. Elas são genéricas ("é sobre o sistema"): trocar um nome em `resources/names.tres` muda a legenda, mas não o áudio.

Se um asset externo for adicionado, só vale CC0 (Kenney.nl ou OpenGameArt), registrado aqui com arquivo, URL e licença.

## Personagens de teste no Bevy

`bevy/modelos/*.glb` ainda não faz parte do jogo. É montado a partir de assets CC0 do MakeHuman (https://static.makehumancommunity.org/about/license.html). Arquivos, autores, URLs e licenças estão em [`bevy/modelos/FONTES.md`](bevy/modelos/FONTES.md).
