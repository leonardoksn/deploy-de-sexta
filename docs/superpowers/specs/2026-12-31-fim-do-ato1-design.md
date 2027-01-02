# Fim do ato 1: armadilha, chefe e fuga

Decidido com o dono em 2026-12-31, depois de ele jogar o ato 1. "Assumido" marca escolha feita pelo agente, que o dono
pode mudar jogando.

## 1. Golpe do jogador com o pé de cabra

O dono reprova o movimento, a falta de impacto e a velocidade. Refazer: preparo visível, peso no corpo, golpe mais
lento, parada curta no acerto, reação do alvo, som e tremor no acerto. Assumido: golpe de cerca de 1,1 s (hoje 0,75),
com o acerto perto de 0,5 s; a câmera não muda de plano.

## 2. Munição como item que empilha

Cartuchos são um item da mochila, em pilha, com a quantidade escrita no espaço. A recarga tira da pilha. Assumido:
uma pilha ocupa um espaço e vai até 24; pegar mais soma na pilha que já existe.

## 3. Jumpscare no crachá do RH

Ao pegar o crachá impresso no RH: susto e perseguição do demônio. Assumido: a perseguição acaba quando o jogador o
despista, e depois há trégua (o ato continua sendo de investigação).

## 4. Armadilha e chefe (sala da máquina velha, no data center antigo)

1. O jogador copia os três momentos e pega o pendrive.
2. É armadilha: o demônio tranca a porta e lacra a sala com a tecnologia dele.
3. Luta, com as duas coisas juntas: o demônio tem vida, que o pé de cabra e a arma gastam; a cada terço ele cai de
   joelhos, e o jogador arranca um cabo da máquina. No terceiro cabo ele cai de vez. Tem de dar para vencer sem a arma.
4. Morrer na luta volta ao momento em que o jogador entrou pela porta do data center.
5. Vencida a luta, os sistemas voltam e todas as portas destrancam sozinhas, a saída inclusive. Some a etapa de forçar
   a porta final (os três trancos com `E`).
6. O pendrive fica com o jogador.

**O demônio não morreu, e o jogador não pode saber.** Para ele, matou de verdade: a queda é própria e definitiva,
diferente de quando ele é só derrubado, e nada depois (fala, texto, som, aviso) sugere que volta.

## 5. Fuga

Vencida a luta, todos os Glitch Man são soltos e perseguem o jogador, mais rápidos e raivosos. A fuga é correr.
Assumido: voltam também os que tinham sido derrubados.

## 6. Glitch Man

Derrubar pede 6 golpes de pé de cabra ou 3 tiros (hoje 2 e 1). Há poucos hoje (oito): aumentar, depois do golpe novo.
Assumido: 16.

## 7. Combate, depois de o dono jogar (2027-01-01)

O dono reprovou o combate inteiro ("a pior boss fight") e decidiu:

- **Golpes encadeados** com o pé de cabra.
- **Atacar andando**: dá para se mover durante o golpe, mais devagar.
- **Resposta clara** a cada acerto e antes de cada ataque do inimigo, com a vida do chefe à vista.
- **Câmera** boa para a luta.
- **Não** quer esquiva. **Não** quer a luta em três fases.

Assumido: três golpes em sequência, o último mais forte; o primeiro sai rápido; andando a cerca de 60% enquanto golpeia.

## 8. O inimigo revida (2027-01-01)

O dono: a animação melhorou muito, mas dá para melhorar; e o inimigo atordoado a cada golpe deixa o jogo fácil demais,
porque depois que o combo encaixa ele não tem mais chance.

Assumido: os golpes 1 e 2 dão resposta (som, faísca, parada curta) sem interromper o ataque dele; só o 3º o
desequilibra, por pouco tempo; depois da sequência ele fica alguns segundos sem cambalear e revida. Vale para o chefe e
para o Glitch Man.

## 9. Bloqueio com o pé de cabra (2027-01-02)

Com o pé de cabra na mão, segurar a mira bloqueia e o dano cai pela metade, com animação própria.

Assumido: vale contra golpes vindos da frente; bloqueando se anda devagar e não se ataca.

Feito. Assumido: a frente vai até 75° de cada lado; anda-se a 40% do passo; encara o inimigo à vista até 9 m; apertado
no meio de um golpe, a barra sobe depois do acerto. Com ele na mão, a mira deixa de puxar a arma.

Medido com os jogadores de `revide_tests.rs`, em oitavos de vida (a vida cheia são 8), apertando o ataque sem parar,
sem e com a barra erguida quando o golpe vem: na luta de verdade, em 12 noites, 8,0 e 5,0, vencendo as 12 nos dois; no
treino, chefe 6 e 5, Glitch Man 2 e 2; colado no monstro do andar, caem os dois, o que bloqueia em 13 s e não em 7 s.
Bater e recuar continua melhor (0).

## 10. Sem combo (2027-01-02)

Sai o combo de três golpes: fica um golpe por aperto, com três variações de animação. Substitui o encadeamento da seção 7.

Assumido: a variação é sorteada sem repetir a anterior; as três têm o mesmo tempo, alcance, dano e efeito (nenhuma é finalizador); o total de golpes para matar cada inimigo continua parecido.

Somado pelo dono: os golpes mais simples e duros, como num jogo de PS1.

Feito. Um golpe dura 0,52 s e chega aos 0,18 s; um aperto no meio dele se perde. Assumido: guarda, armado, acerto e volta, em linha, com o armado e o acerto parados um instante; a parada do acerto é de 0,08 s.

Medido com `revide_tests.rs`, em oitavos de vida, antes → depois: como nenhum golpe interrompe mais, apertar sem parar na luta de verdade passou de 8,0 (vencendo as 12 noites) para 12,0 (vencendo nenhuma); com a barra, de 5,0 para 8,0 (12 de 12); bater e sair da frente continua em 0. No treino: chefe 6/5/0 → 14/7/2, Glitch Man 2/2/0 → 6/3/0.

## 11. Relato jogando (2027-01-02)

- Pé de cabra sempre nas duas mãos, sem entrar na perna ao andar; no fim do golpe ele aparece duplicado, com duas pontas.
- Celular com o aspecto de PS1.
- Inventário dividido (armas, itens, itens-chave) e mais bonito.
- Outro som de tiro.
- Com a câmera na mão do jogador, a mira não é automática.
- Animação de recuperar o fôlego quando cansado, e mais fôlego.

## 12. Andares (2027-01-02)

- A máquina de comida do primeiro andar está virada ou no lugar errado.
- O segundo andar está vazio, com cômodos e móveis repetidos: pensar com o dono antes de mudar a planta.

Resposta do dono à proposta (2027-01-02): no 2º andar nem todos os cômodos precisam abrir; algumas portas ficam emperradas, sem acesso, como em Silent Hill. Sala com pista, item ou caminho necessário fica aberta.

## 13. Sem grampeador (2027-01-02)

O grampeador sai do jogo; a caneca continua como distração.
