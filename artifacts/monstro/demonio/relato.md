# O demônio

Está no jogo, no lugar do corpo de lâminas. Comece por `em-jogo/` e `leitura-8m.png`; os renders limpos estão em `modelo/`
(`folha.png` junta parado, manto aberto e manto fechado).

## O que ele é

Um humanoide de 2,30 m, magro, de pele cinza-violeta. O rosto é uma máscara lisa com uma só fenda em pé, acesa em
vermelho. Dois chifres claros de osso saem da cabeça, dobram e descem por fora dos ombros. O manto rasgado vai de um pulso ao
outro, passando por trás da cintura: preto por fora, vermelho por dentro.

Da referência ficou o tipo de corpo. São daqui a máscara com a fenda de alto a baixo, os chifres anelados, o manto preso
só nos pulsos e na cintura, com rasgos em pé, a cor e a pose. A imagem não foi enviada a serviço nenhum nem está no
repositório. Dos três conceitos (`conceito/`), o 3 foi para o 3D; o manto é todo feito por código.

| | |
| --- | --- |
| Triângulos | 2.386: corpo 2.050, manto 320, fenda 16 |
| Textura | duas de 256 px e 48 cores (corpo e manto), mais as de luz própria |
| Altura | 2,30 m até a cabeça, 2,37 com os chifres |
| Largura | parado 1,45 m; andando 1,38; correndo 1,57; na porta 1,03 (o vão tem 1,2) |
| Custo desta rodada | US$ 0,46: três imagens a 0,08 (preço de tabela) e um 3D a 0,22 |
| Custo somado do monstro | US$ 1,94 |

## O que ficou bom

- **A 8 m com lanterna** leem-se os chifres, a fenda, os ombros e as duas manchas do manto.
- **No escuro total, a 6 m,** a fenda aparece sozinha: um risco vermelho parado no preto.
- **Anda de verdade.** O andar e o correr humanos serviram, e na porta ele passa andando, de manto fechado.
- O braço erguido abre o manto e mostra o vermelho. Lê-se a 5 m.
- Destaca-se da parede clara e da escura.

## O que ficou ruim

- **De perto, com lanterna,** o peito clareia demais e o forro fica vermelho vivo, quase limpo. Podia ser mais sujo.
- **No escuro, a 6 m, só há a fenda.** A névoa do jogo cobre todo o resto; não é a cor do corpo.
- **O pano da cintura** parece uma tanga lisa, e de perto é a parte mais pobre.
- **O manto é duro.** Cai em linha reta da mão ao chão e, na corrida, o pé de trás ainda o atravessa.
- **A mão erguida** é escura e se perde contra o teto; quem avisa é o manto.
- **As trocas de pose são secas,** inclusive a do manto ao entrar e sair da porta.
- Os pés são duas cunhas, sem dedos.

## Uma decisão para o dono

Para a fenda aparecer no escuro, tirei a névoa dela. Ela aparece inteira até 9 m e some aos 12. É só desenho, mas **ajuda
o jogador a ver o monstro de lanterna apagada**, quando ele está de frente. A distância é `EMBER_SEEN`, em
`bevy/src/personagens.rs`.

## O que cada animação faz

| Animação | Corpo | Manto e chifres |
| --- | --- | --- |
| `parado` | pose única, braços abertos e baixos | aberto em sino |
| `andando` | o andar que já existia, com menos balanço de braço | a barra segue os pulsos com atraso |
| `correndo` | a corrida que já existia, tronco à frente | arrasta para trás, o vermelho aparece de frente |
| `estreito` | o mesmo andar, braços junto do corpo | fechado; a cabeça baixa um pouco |
| `agarrando` | o braço direito sobe em 0,4 s e fica | abre e sobe com o braço |
| `golpe` | a garra desce e volta, 0,9 s | acompanha a mão |

Os chifres são rígidos e seguem a cabeça. O manto tem sete ossos.

## O golpe

- **Quem bate:** a mão direita. A garra erguida chega a 2,82 m, então **não cabe no vão da porta** (2,6 m).
- **Alcance:** 1,23 m do centro dele, a 1,5 m do chão, medido na pose. É curto: para acertar a 2 m, precisa dar um passo.
- `golpe` já está no arquivo, mas o jogo ainda não o usa. O aviso aparece onde hoje ele estende o braço para agarrar.

## O que falta

- Animações: **ser atingido, ajoelhar, cair, levantar, abaixar para procurar**. Sem elas, ele fica em pé e tomba reto.
- Ligar `golpe` à regra nova e juntar um passo à frente.
- Transição entre as poses.
- Rever onde o tiro acerta: a caixa vai até 2,05 m e a cabeça, até 2,30.
- Falas e textos ainda são os do vilão antigo.

## Conferência

`./test.sh` passou: 72 + 555 testes, 36 ignorados, clippy sem aviso. As cenas antigas do vilão e do agarrão rodam sem
quebrar. Não rodei `./test.sh --tudo` nem joguei uma partida; as fotos são de cenas montadas.
