# O monstro de lâminas

Está no jogo, parado, no lugar do corpo recusado. Comece por `em-jogo/` e `leitura-8m.png`; os renders limpos estão em
`modelo/` (`folha.png` junta todos).

## O que ele é

Uma coisa de 2,41 m apoiada em quatro lâminas, com a cabeça pequena no alto e só uma boca aberta no rosto. Nada
tecnológico no corpo. Dos três conceitos, escolhi o 2 (`conceito/`): cabeça mais alta, corpo mais estreito para as portas
e lâminas mais largas para se ver de longe.

Da imagem de referência ficou o tipo de corpo. São daqui o rosto só de boca, as duas fileiras de placas grossas nas
costas, as lâminas em forma de cutelo e a pose. A imagem não foi enviada a serviço nenhum nem está no repositório.

| | |
| --- | --- |
| Triângulos | 2.400 (o Tripo entregou 11.926) |
| Textura | 256 px, 48 cores |
| Parado | 1,73 m de largura, 1,24 de fundo, 2,41 de altura |
| Na porta | 0,92 m de largura, 2,39 de altura (o vão tem 1,2 × 2,6) |
| Lâmina erguida | 3,12 m de altura (o teto tem 4,2) |
| Custo desta rodada | US$ 0,46: três imagens a 0,08 (preço de tabela) e um 3D a 0,22 |
| Custo somado do monstro | US$ 1,48 |

## O que ficou bom

- A 8 m com lanterna, cabeça, ombros, antebraços e o vermelho das lâminas aparecem separados. O recusado virava um risco.
- Lê-se como ameaça parado, e a lâmina erguida se vê inteira a 5 m.
- Passa na porta sem atravessar o batente.

## O que ficou ruim

- A 8 m, o tronco e as pontas das lâminas somem na névoa: sobram manchas claras e vermelhas, não o contorno inteiro.
- No escuro a silhueta só existe com algo atrás dele. Num corredor todo apagado, a 6 m, ele é invisível.
- De costas é o lado mais fraco: o fio das lâminas de trás parece madeira ou carne, não corte.
- As lâminas são facetadas e às vezes uma face inteira brilha.
- Ele desliza, e troca de pose de um quadro para o outro ao chegar à porta. Ao cair, tomba reto como uma tábua.

## O golpe

- **Quem bate:** a lâmina da frente, do lado esquerdo dele. As outras três ficam no chão.
- **Aviso:** o tronco recua e a lâmina sobe acima da cabeça, a 3,1 m (`em-jogo/6-golpe.png`).
- **Alcance:** perto de 2 m do centro dele, na altura do peito do jogador. É conta pelo comprimento do braço, não teste.
- **Tempo:** andando a 2,3 m/s, o jogador recua 1,4 m em 0,6 s. Sugiro começar com esse aviso e ajustar jogando.
- **Na porta:** a lâmina erguida não cabe no vão. Ali o golpe precisa ser estocada, para a frente.

A pose erguida já aparece quando ele estende o braço para pegar o jogador. **A regra ainda é a do agarrão**, e a tela ainda
diz "agarrão": não mudei comportamento nem fala nesta fase.

## O que a fase 1 precisa

Animações no esqueleto novo, todas a fazer: **andar, perseguir, erguer a lâmina, golpear, ser atingido, cair, levantar**.
As do corpo antigo não servem: ele tem quatro apoios. Além delas:

- trocar a regra do agarrão pelo golpe com dano, e tirar as animações em par e os textos de agarrão;
- transição entre a pose aberta e a estreita antes da porta;
- rever onde o tiro acerta: a caixa tem 0,72 m de lado e 2,05 de altura, então a cabeça (até 2,41) e as lâminas abertas
  ficam de fora;
- cair com cabeça e peito ao alcance do pé de cabra e as lâminas para os lados;
- conferir a virada no corredor de 3 m.

## A luz do celular

O brilho azul do vilão antigo saiu do desenho. Na regra ele continua: o jogo ainda conta essa luz ao calcular a claridade
do lugar. Tirar de vez muda comportamento, então ficou para a fase 1.

## Conferência

`./test.sh` passou: 72 + 555 testes, 36 ignorados, clippy sem aviso. As cenas de foto antigas do vilão e do agarrão rodam
sem quebrar. Não rodei `./test.sh --tudo` (partidas simuladas) nem joguei uma partida; as fotos são de cenas montadas.
