# Créditos

Texturas, fonte e os sons abaixo são gerados pelos scripts do repositório, quase todos só com a biblioteca padrão do Python:

| Arquivos | Script |
| --- | --- |
| `assets/textures/*.png` | `tools/generate_textures.py` |
| `assets/fonts/deploy_pixel.*` | `tools/generate_font.py` |
| `assets/sounds/*.wav` | `tools/generate_sounds.py` |
| `assets/fonts/papel/letras.*` | `tools/generate_paper_letters.py` (este pede o Pillow) |
| `rust/sounds/*.wav` | `rust/sounds/generate.py` |

As letras da planta de papel vêm de duas fontes livres, guardadas com a licença em `assets/fonts/papel/`:

- `hand.ttf`: [Caveat](https://github.com/googlefonts/caveat), Copyright 2014 The Caveat Project Authors (SIL Open Font License 1.1)
- `type.ttf`: Special Elite, de Astigmatic (Apache License 2.0)

As falas são em inglês, geradas por `rust/sounds/generate_voices.py`: as do jogador, o único que fala, pelo Maya1 (Apache 2.0), com o decodificador SNAC (MIT). As legendas são em português. Trocar um nome em `rust/src/names.cfg` muda só a legenda: as falas que dizem um nome estão listadas em `docs/audios.md`.

A malha e a textura do vilão vêm do Tripo H3.1, pela Atlas Cloud, a partir de uma imagem de conceito de uma criatura original (Nano Banana 2, gerada só de texto); as da criatura menor, do mesmo jeito; as do revólver (ainda sem uso no jogo), a partir de um render do nosso próprio modelo; as do jogador, do mesmo serviço, a partir de imagens feitas de fotos do próprio autor. Detalhes em `bevy/modelos/FONTES.md`.

## Sons de terceiros

`assets/sounds_novos/` vem de fora. A lista completa, com a licença de cada arquivo, está em `docs/audios.md`. **Parte não tem origem nem licença e precisa ser trocada antes de publicar.**

Crédito exigido (CC BY), sons cortados e com volume ajustado:

- subtletransmissions, https://freesound.org/s/496221/ (CC BY 3.0): `server_hum`
- nikolino, https://freesound.org/s/108619/ (CC BY 3.0): `sting_caught`
- orangefreesounds, https://freesound.org/s/263479/ (CC BY 3.0): `victory`
- inspectorj, https://freesound.org/s/431117/ (CC BY 4.0): `door_open`
- inspectorj, https://freesound.org/s/431118/ (CC BY 4.0): `door_close`
- funwithsound, https://freesound.org/s/361167/ (CC BY 4.0): `door_held`
- roganderrick, https://freesound.org/s/260434/ (CC BY 3.0): `mug_break`
- fartbiscuit1700, https://freesound.org/s/322477/ (CC BY 3.0): `stapler_drop`

As ações que levam tempo (trechos cortados, filtrados e misturados):

- julius_galla, https://freesound.org/s/421641/ (CC BY 4.0): `key_work`
- vitawrap, https://freesound.org/s/345675/ (CC BY 4.0): `bar_done`, `pry_done`
- MrAuralization, https://freesound.org/s/320845/ (CC BY 4.0): `fuse_work`
- NemoDaedalus, https://freesound.org/s/60453/ (CC BY 4.0): `print_work`
- flag2, https://freesound.org/s/63318/ (CC BY 4.0): `print_done`

Os demais trechos dessas ações são CC0 e estão em `docs/audios.md`.

O chiado do celular:

- DiArchangeli, https://freesound.org/s/116395/ (CC0, sem crédito exigido): `phone_static`

O tiro do revólver (a prévia HQ em MP3, primeiro disparo, cortado e com volume ajustado):

- Nox_Sound, https://freesound.org/people/Nox_Sound/sounds/541818/ (CC0, sem crédito exigido; página lida em 02/01/2027), arquivo `Weapon_Revolver_Shots_Stereo.wav`: `gun_shot`

A voz do jogador ferido:

- georgisound, https://freesound.org/s/369294/ (CC0, sem crédito exigido): `hurt_breath_1`, `hurt_breath_2` e `hurt_breath_3`
- thecluegeek, https://freesound.org/s/140585/: `hurt_gasp`. **O som foi apagado do freesound e a licença não pode ser verificada: confirmar ou trocar antes de publicar.**

Asset externo novo só vale CC0 ou CC BY, registrado com arquivo, URL e licença.
