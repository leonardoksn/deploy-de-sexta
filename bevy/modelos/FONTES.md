# De onde vêm os personagens

Os três `.glb` são montados por `gerador/` a partir de assets CC0 do MakeHuman. As medidas do rosto e do corpo foram inventadas a partir da descrição do jogo: nenhuma foto de pessoa e nenhum arquivo do Silent Hill 3.

## O que entra nos arquivos

| O quê | De onde | Autor | Licença |
| --- | --- | --- | --- |
| Malha do corpo, formas do rosto e do corpo, esqueleto `game_engine` | dados do [MPFB 2.0.18](https://extensions.blender.org/add-ons/mpfb/) | equipe do MakeHuman | CC0 ([página da licença](https://static.makehumancommunity.org/about/license.html)) |
| Peles `middleage_caucasian_male` e `young_caucasian_male2`; olhos `high-poly` com `brown_eye`; `teeth_base`; `tongue01`; `eyelashes02`; `eyebrow006` e `eyebrow010`; cabelos `short02` e `short04`; sapatos `shoes04` e `shoes05`; roupa `male_casualsuit02` | [`makehuman_system_assets_cc0.zip`](https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip) | equipe do MakeHuman | CC0 |
| Terno `toigo_male_suit_tie_and_jacket` | [`suits01_cc0.zip`](https://files.makehumancommunity.org/asset_packs/suits01/suits01_cc0.zip), [página original](http://www.makehumancommunity.org/node/1265) | MargaretToigo | CC0 |
| Expressões do rosto | [`faceunits01.zip`](https://files.makehumancommunity.org/functional/faceunits01.zip) | Mika Suominen | CC0 |

A licença de cada asset está escrita no `packs/*.json` dentro do próprio pacote, e foi conferida ali. O mesmo pacote de ternos traz peças vizinhas com cabeçalho AGPL (várias `toigo_male_elegant_suit_*`); nenhuma foi usada, e nenhum arquivo dos assets acima menciona AGPL.

Os sha256 dos quatro arquivos baixados estão em `gerador/preparar.sh`, que recusa um arquivo diferente.

## O que é feito aqui

Pintura da pele, sardas, rugas, barba, sangue e feridas; tecidos, costuras e dobras; mechas do cabelo, bigode e barba; crachá, cordão, celular, caneca e óculos; as animações. Tudo sai de `gerador/*.py`.

## Só ferramenta

O código do MPFB é GPL-3.0-or-later e o Blender é GPL. Servem para montar os arquivos e não vão junto com o jogo.

## Como refazer

Pede o Blender 5.3, `curl` e `unzip`. Sem sudo e sem conta.

```sh
gerador/preparar.sh    # baixa 370 MB para ~/.cache/deploy-de-sexta-modelos e confere
gerador/construir.sh   # grava daniel.glb, monstro.glb e michel.glb aqui
```
