# Criaturas digitais: relato

Quatro criaturas da imagem do dono, mais uma versão pequena do Data Daemon, pedida depois. São protótipos: nada está ligado a regra, roteiro, marcos, combate nem aparecimento. Tudo é código de Blender, sem serviço pago e sem baixar nada. A imagem do dono ficou fora do git e não foi enviada a serviço nenhum.

## O que foi feito

| Criatura | Arquivo em `bevy/modelos` | Triângulos | Ossos | Altura |
| --- | --- | --- | --- | --- |
| Glitch Man | `glitch.glb` | 1.292 | 28 | 2,5 m |
| Corrupted Process | `processo.glb` | 1.444 | 24 | 1,8 m com os cabos |
| Window Spirit | `janelas.glb` | 766 | 15 | 2,3 m |
| Data Daemon | `daemon.glb` | 1.488 | 25 | 2,4 m |
| Data Daemon pequeno | `daemon_pequeno.glb` | 988 | 23 | 0,9 m com os galhos; 0,8 m até o alto do anel |

- Textura da pele: 256 px. As das telas têm 64 px, e as das janelas, 128 px.
- Cada uma tem cinco animações: parado, andar ou deslizar, um ataque, ser atingido e cair.
- As que têm tela têm dois estados, acesa e apagada. Nada pisca.
- O Data Daemon pequeno tem uma sexta, `apontando`: a seta sai do anel, cresce e trava em quem está à frente.
- A seta dos dois Data Daemon gira num osso só dela, `cursor`, e pode apontar para qualquer lado.
- As janelas não têm texto, marca nem sistema de verdade: só barras, traços e retângulos.

## Data Daemon pequeno: o que escolhi

- **Tamanho e forma:** da coxa à cintura do jogador. O anel é grande demais para o corpo, os braços são curtos, há menos tiras, e ele olha para cima, para o jogador.
- **Por que o grande some:** a partir de uns 5 m, o jogo cobre com escuro tudo o que emite pouca luz (`facho.wesl`). Clarear a cor ou tirar a névoa do material não bastou; testei, e o corpo continuou sumindo.
- **O que resolveu:** uma borda violeta, com o azul acima desse limite. O shader do jogo não mudou.
- **Corpo sólido:** a primeira versão era quase preta, e só se viam pontinhos. A pedido do dono, engrossei o tronco, os braços e as garras, enchi tudo com a pele de cacos cinza-arroxeados, e a borda virou uma faixa contínua do lado de fora de cada peça. Seis tiras torcidas sobem pelo tronco. Soltos, ficaram só três blocos pequenos.
- **A versão de pontinhos** está no commit `c508fd2`. O corpo sólido é um commit só, e revertê-lo a traz de volta.
- **Anel:** cinza claro, também com luz própria.
- **Clarão:** uma luz azul fraca e parada, presa à cabeça, que cai no corpo e no chão em volta. Com a tela apagada, ela sai, e a borda fica.

### Serviria ao grande?

Sim. Num modelo de teste, fora do repositório, a borda da primeira versão, de pontinhos, e o anel claro fizeram o corpo inteiro aparecer a 8 m sem lanterna, com a tela acesa e apagada. O grande do jogo não mudou. As fotos estão em `fotos/daemon-grande-teste.jpg`: em cima, o de hoje, o de teste e o de teste com a tela apagada; embaixo, à esquerda, os dois lado a lado.

O preço é o mesmo nos dois, e pesa mais no grande: de perto a borda parece neon, e ele deixa de ser um vulto preto. O limite do jogo obriga a isso. Para uma borda discreta de perto e visível de longe, seria preciso mudar o `facho.wesl`, que é de todos; não mexi nele.

## Fotos

Tiradas dentro do jogo, em `artifacts/criaturas-digitais/fotos/` (os PNG inteiros estão em `jogo/`, só nesta máquina):

- `glitch.jpg`, `processo.jpg`, `janelas.jpg` e `daemon.jpg`: frente, lado, de perto com a lanterna, 8 m com a lanterna e quadros do ataque. As do Window Spirit são de antes de eu corrigir o verso das janelas, que sumia visto por trás.
- `escala-e-escuro.jpg`: as quatro ao lado do jogador e a 8 m sem lanterna, com a tela acesa e apagada.
- `daemon-pequeno.jpg`: o pequeno, nas mesmas situações, e ao lado do grande.
- `daemon-pequeno-antes-depois.jpg`: à esquerda, a versão de pontinhos; à direita, a sólida.
- `glitch-antes-depois.jpg`: o aviso, o golpe e as costas do Glitch Man, antes (à esquerda) e depois do filme.
- `glitch-retoques.jpg`: depois do segundo filme. As costas antes e depois, o golpe, o corpo caído com a tela apagada, o aviso e o caído visto do corredor.
- `daemon-pequeno-aponta.jpg`: a pose de apontar, a 8 m e a 3 m sem lanterna, de frente e de lado.
- `daemon-grande-teste.jpg`: o grande de hoje e o de teste, e o Window Spirit de costas e de lado.

As folhas ao lado da imagem do dono estão em `folhas/`, só nesta máquina, porque contêm a imagem.

## Onde não ficou fiel à imagem

- **Todas:** os cacos de cor da pele são mais borrados e menos nítidos que os da imagem.
- **Glitch Man:** de lado, é menos curvado. Os pedaços de luz, os blocos das costas e o contorno do monitor não existem na imagem, e a garra direita é mais grossa: entraram depois dos filmes, para ele se ler no escuro.
- **Corrupted Process:** as patas são mais lisas e retas, sem os nós. A baba é mais vermelha e mais cheia, e as garras são mais finas.
- **Window Spirit:** o cone tem menos camadas, e as janelas são mais limpas. A imagem não mostra os lados; inventei.
- **Data Daemon:** o tronco é mais liso, parece uma árvore, e o monte de tiras no chão é menor. Por trás, a cabeça aparece inteira; na imagem, ela quase some entre os galhos.
- **Data Daemon pequeno:** não está na imagem. A borda violeta é mais forte do que qualquer coisa que ela mostra.

Nomes, tempos, alcance do golpe e como acender a tela estão em `nota-para-o-jogo.md`.

## Medido

- **Suíte rápida:** 738 testes passaram e nenhum falhou (90 do Bevy e 648 das regras). O clippy passou.
- **Testes lentos do Bevy:** passaram. Interrompi `medida_de_como_acabam_as_noites_do_robo`, uma medição sem verificação, porque a máquina estava muito carregada.
- **Testes lentos das regras (31):** ainda rodando. Até aqui, um falhou: `escape_running_out_of_sight_works_without_any_hiding_place`. O relato do ato 2 já registra a falha desse teste (53,4%, e ele pede 55%), e este branch não muda regra nenhuma.

## O que mudou em arquivos de outros

- `bevy/src/personagens.rs`: os materiais `tela` e `borda` ficam fora da névoa. Nas fotos, `DEPLOY_SEM_PARTE` também tira uma luz do modelo pelo nome. Há um teste que confere as animações e as telas dos cinco arquivos.
- `rust/src/game/tools.rs`: duas cenas de foto, `m-escuro-8m` e `m-ao-lado`.
- `bevy/modelos/gerador/construir.sh` e `bevy/modelos/FONTES.md`: as cinco entradas novas.

`criatura.glb` e `vilao.glb` não mudaram. O `daemon.glb` grande saiu idêntico, byte a byte, depois que o código do olho passou a ser comum aos dois.

## Não feito e não provado

- **A vida do parado não aparece no jogo.** A animação existe, mas o jogo congela `parado` no primeiro quadro. Só se vê nas fotos de pose.
- **A 8 m sem lanterna, o pequeno ainda aparece em pontos.** Ele tem uns 18 pixels de altura ali. Veem-se o anel e o contorno do corpo, mas a pele cheia só aparece mais perto, ou com a lanterna.
- **O rumo da seta não se distingue a 8 m.** Em `apontando` ela brilha e cresce, e chama a atenção de longe, mas ali tem uns 10 pixels. A 3 m, no escuro, já se vê a forma; de perto, o rumo é claro.
- **Só vi fotos, não vi movimento.** A 8 m, a borda do pequeno tem um ou dois pixels. Andando, ela pode cintilar, e isso contaria como piscar. É preciso ver em movimento antes de usá-lo.
- **Pontas atravessam o chão ao cair:** até 63 cm no Data Daemon, 17 cm no Glitch Man (também na pose final), 26 cm no Window Spirit e 28 cm no pequeno, em quadros de passagem.
- **O limite de 1.500 triângulos não é cobrado por teste.** Medi à parte.
- Sem som e sem colisão. Não medi o custo em quadros por segundo, nem o da luz do pequeno.

## Como ver

```sh
cd bevy/target/release
DEPLOY_MODELO=daemon_pequeno.glb DEPLOY_POSE=golpeando:0.87 ./deploy-de-sexta-bevy fotos <pasta> m-de-frente
```

Para a tela apagada, some `DEPLOY_SEM_PARTE=tela,clarao`. O executável está em `bevy/target/release/deploy-de-sexta-bevy`, com o link `modelos` ao lado.
