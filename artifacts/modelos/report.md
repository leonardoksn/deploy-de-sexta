# Personagens realistas: Daniel, o monstro e o Michel

Três personagens novos em `.glb`, com esqueleto, texturas e animações, em [`bevy/modelos/`](../../bevy/modelos/). Eles são bem mais humanos que os de hoje. Ainda não chegam ao Silent Hill 3, principalmente no cabelo e no tecido.

- Comece por [`folha-comparativa.jpg`](folha-comparativa.jpg) e [`video-comparativo.mp4`](video-comparativo.mp4) (20 s).
- De perto: [`rostos.jpg`](rostos.jpg). Correndo e agarrando: [`perseguicao.jpg`](perseguicao.jpg). Os movimentos: [`movimentos.jpg`](movimentos.jpg).
- No jogo que está sendo migrado: [`no-jogo-bevy.jpg`](no-jogo-bevy.jpg).

Todas as imagens foram desenhadas pelo Bevy, nenhuma pelo Blender. O pedido original era a raylib; mudou para glTF e Bevy com a decisão de migrar. O jogo normal não mudou.

## Quão perto ficou da referência

**Perto:**

- proporções do corpo, formato do rosto, olhos, boca e orelhas;
- pele com sardas, rugas, manchas e barba por fazer pintadas;
- mãos de verdade, segurando o celular e a caneca;
- o monstro: boca aberta, olhos claros, sangue e feridas.

**Longe:**

- **Cabelo.** As mechas têm transparência, mas de perto as pontas parecem recortadas. No Daniel e no Michel sobram tufos soltos perto da orelha. O bigode do Daniel é grosso demais.
- **Blazer.** Tem trama, costura, bolso, botões e dobras, mas quase não se vê a lapela. De longe parece um cardigã.
- **Monstro magro.** Ele ficou mais alto e perdeu parte da barriga; o Daniel de hoje é mais largo. O de hoje também é mais grotesco e aparece melhor de longe. O novo é mais crível e menos chamativo.
- **Pele sem luz por dentro.** O material usado não espalha a luz na pele, e com a lanterna forte ela parece seca.
- **Rosto parado.** Cada um tem uma expressão só. Não piscam nem falam.
- **Detalhes.** O celular do monstro atravessa um pouco os dedos, e o cordão do crachá não balança.

## O que muda na comparação

- "Atual" é o corpo feito por código, desenhado na mesma sala do Bevy, com a mesma câmera.
- Hoje o Daniel só existe como monstro. A versão humana é nova, sem par para comparar.
- A câmera de perto fica no mesmo lugar e se vira para a altura do rosto de cada um.
- Nestas fotos a lanterna está a 30% da força e há uma lâmpada fraca a mais, iguais para o corpo atual e o novo. Com a lanterna inteira, os dois estouram. O jogo não tem esse ajuste, como se vê em `no-jogo-bevy.jpg`.

## Tamanho e memória

| | Arquivo | Vértices | Triângulos | Texturas na placa (calculado) |
| --- | --- | --- | --- | --- |
| `daniel.glb` | 6,8 MB | 40.037 | 52.488 | 85 MB |
| `monstro.glb` | 9,7 MB | 44.784 | 60.056 | 91 MB |
| `michel.glb` | 7,4 MB | 57.570 | 65.710 | 85 MB |

Texturas: duas de 2048, seis ou sete de 1024 e o resto menor. Sem compressão. Em BC7, a conta cairia para um quarto (cerca de 22 MB cada); não foi feito.

Medido neste PC (RX 6700 XT), com o monstro perto da câmera:

- **Memória do programa:** cerca de 240 a 260 MB a mais com o monstro carregado.
- **Tempo por quadro:** 21 a 23 ms com o corpo atual e 26 a 31 ms com o monstro, ou seja, 4 a 9 ms a mais.

Esse tempo serve só para comparar. A sala espera cada quadro ficar pronto e traz a imagem de volta, e outro trabalho usava o PC ao mesmo tempo. Não descobri que parte do custo é da malha, da sombra ou do cabelo. Antes de pôr vários personagens na tela, vale medir no jogo e fazer uma versão mais leve para longe.

## No jogo em Bevy

Copiei `monstro.glb` e `michel.glb` para uma cópia da branch `bevy` (ea63cb2), sem mudar código. Os dois abrem, andam e olham para o lado certo. Falta:

- **Quatro posturas do monstro:** `abaixando`, `ferido`, `ajoelhando` e `caindo`. Hoje ele fica parado nas três primeiras e cai duro na última. Aos colegas falta `preso`.
- **O passo.** No jogo, uma volta da animação do monstro cobre 2,10 m andando e 2,90 m correndo; nos arquivos, 1,24 m e 2,00 m. O pé vai escorregar. A solução é dividir a distância andada pelo número `metros`, que está nos `extras` de cada animação.
- **Lanterna:** a pele e o blazer clareiam demais.

Os arquivos olham para −Z, como o jogo pede. O costume do glTF é +Z, então em outros programas eles aparecem de costas.

## Esforço para o resto

O gerador já existe e monta os três em cerca de um minuto e meio.

- **Cada colega (Gabriel, Ben-Hur e Brian):** medidas do rosto, pele, cabelo, roupa e acessórios. O que mais dá trabalho são cabelo e roupa, que pedem várias rodadas de olhar e corrigir.
- **Cada postura:** é escrita uma vez e serve para todos, porque o esqueleto é o mesmo. `caindo` e `ajoelhando` são as mais difíceis, pelo contato com o chão.
- **Para chegar mais perto da referência:** mechas de cabelo feitas à mão e um blazer modelado com lapela. São trabalhos de artista; ajustar o gerador não deve bastar.

## Origens e licenças

Só assets CC0, sem conta e sem foto de pessoa. Os endereços e a conferência estão em [`FONTES.md`](../../bevy/modelos/FONTES.md).

| O quê | Autor | Licença |
| --- | --- | --- |
| Corpo, formas e esqueleto do [MPFB 2.0.18](https://extensions.blender.org/add-ons/mpfb/) | equipe do MakeHuman | CC0 |
| Peles, olhos, dentes, língua, cílios, sobrancelhas, cabelos, sapatos e a roupa do Michel: [`makehuman_system_assets`](https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip) | equipe do MakeHuman | CC0 |
| Terno do Daniel: [`suits01`](https://files.makehumancommunity.org/asset_packs/suits01/suits01_cc0.zip) | MargaretToigo | CC0 |
| Expressões: [`faceunits01`](https://files.makehumancommunity.org/functional/faceunits01.zip) | Mika Suominen | CC0 |

O MPFB (código GPL-3.0) e o Blender só montam os arquivos e não vão no jogo.

## Testes

- `rust/test.sh`: 329 passaram.
- `bevy/tests/modelos.rs` (novo): 2 passaram. Conferem o esqueleto, as animações, a altura, os pés no chão, as normais e os pesos, abrindo os arquivos com o próprio Bevy.
- As fotos de sempre da sala do Bevy saem iguais às de antes, a menos de 1 parte em 90 mil.
- O gerador recusa uma animação em que o pé de apoio escorregue mais de 3 cm. O pior caso deu 0,7 cm.
- Refeitos a partir de uma cache nova, o monstro e o Michel saem idênticos. O Daniel sai com bytes diferentes e as mesmas contagens; não investiguei por quê.
- `cargo test` inteiro na pasta `bevy/` não compila, e já era assim na branch `bevy-teste`: os testes do jogo usam funções que a sala troca. Por isso os novos rodam com `cargo test --release --test modelos`.

## Como repetir

```sh
cd bevy
modelos/gerador/preparar.sh && modelos/gerador/construir.sh
cargo build --release
target/release/sala-bevy modelos <pasta>
target/release/sala-bevy modelos-video <pasta>
target/release/sala-bevy modelos-medir
modelos/folhas.sh <pasta> ../artifacts/modelos
```
