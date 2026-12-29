# Lote 2: o monstro e as defesas

Executável: `bevy/target/release/deploy-de-sexta-bevy`, neste worktree. `./test.sh --tudo` e clippy passam (84 testes do Bevy, 622 das regras). **Ninguém ouviu os sons novos nem jogou com as mãos**: os sons foram conferidos por duração, envelope e espectro, e o resto por teste, robô e foto.

## O que mudou

| Item | Como ficou |
| --- | --- |
| Esconder (10) | Cada esconderijo vale uma vez. Ao perder quem joga, ele abre todos os que ficam a até 6 m dali e olha embaixo das mesas |
| Fôlego (11) | 6 s correndo, 5 s para recuperar. Só se nota pela respiração e pelo passo. Quem esgota volta a correr com um terço |
| Teleporte (12) | 90 s sem perceber ninguém e mais de 25 m de caminho: refaz-se de 12 a 15 m, fora da vista, com 3 s de som, no máximo a cada 2 min |
| Garra (21) | 1,8 m, aviso de 0,6 s, metade |
| Investida | de 4 a 7 m, aviso de 0,8 s, metade; errando, bate na parede e fica 1,5 s atordoado |
| Varredura | ao lado ou atrás, até 1,5 m, aviso de 0,4 s, um quarto |
| Estilhaço (23) | até 12 m, a fenda se acende por 1 s, um quarto; móvel, quina e porta seguram; nunca contra quem corre |
| Esquiva (24) | **Alt com WASD**: 1,6 m para o lado, o golpe em curso erra, um terço do fôlego |
| Arremesso | caneca ou grampeador nele durante o aviso cancela o golpe e se gasta |
| Celular | cabe inteiro em qualquer sala (commit 7142272) |

A tecla está na tela de teclas e nos dois README. Fotos dos avisos e do estilhaço em `golpes/`; do celular, em `celular/`.

## A garra que errava quem estava parado

Havia duas causas, e nenhuma era a animação:

1. **Ele avisava de longe demais.** O aviso começa contando com meio segundo do passo de quem vem na direção dele: até 4,1 m, se vem correndo. Avanço, passo e braço somam uns 3,7 m. Quem parava quando a garra subia via o golpe passar no vazio.
2. **Ele só conferia o primeiro 0,69 m do chão.** Um móvel ou uma quina no resto do caminho o segurava, com a garra já no alto.

Agora ele só avisa de onde alcança quem parar naquele instante, com o caminho todo livre. Medido em pontos sorteados do andar inteiro, junto de móveis e quinas e com ele virado para qualquer lado:

| Garra e varredura, 400 golpes por caso | Erravam antes | Erram agora |
| --- | --- | --- |
| Vem andando e para | 27 (7%) | 0 |
| Vem correndo e para | 53 (13%) | 0 |
| Parado desde antes, de pé ou agachado | 0 | 0 |

Os "0" de parado desde antes descontam medições que acabaram no meio do golpe. Investida e estilhaço também não erram. Depois do conserto, 13 sementes (mais de 57 mil golpes) não deram um erro. O teste que fica é `blows_never_miss_whoever_stands_still`.

## Os robôs

Vitórias em 48 noites:

| Robô | Antes do lote | Regras de antes, robô de agora | Lote 2 |
| --- | --- | --- | --- |
| sabe | 39 | 44 | 45 |
| faz o rollback | 38 | 41 | 43 |
| perdido | 34 | 41 | 41 |
| perdido, sem o monstro | 48 | 48 | 48 |
| correndo com luz | 3 | 3 | 2 |
| sabe, 3ª pessoa | 35 | 44 | 45 |
| perdido, 3ª pessoa | 30 | 44 | 40 |
| perdido, sem o monstro, 3ª pessoa | 48 | 48 | 48 |
| correndo com luz, 3ª pessoa | 1 | 1 | 0 |

**A coluna do meio é a comparação justa**, porque o robô aprendeu a jogar melhor. Com o mesmo robô, a dificuldade ficou igual: 214 vitórias em 240 antes e 214 depois. O robô do Bevy foi de 46 para 68 noites vencidas em 72, também por jogar melhor.

O que derrubava os números no meio do trabalho era o robô, não o jogo: com o robô antigo e só a regra dos esconderijos, "sabe" vencia 2 de 48. Ele aprendeu a:

- não se esconder a menos de 7,5 m de onde foi visto, nem voltar a um esconderijo usado;
- entrar no armário que escolheu, e não no vizinho, quando estão em fila (só em terceira pessoa);
- fugir por onde some da vista, em vez de só para longe;
- esquivar-se enquanto há fôlego.

| Fugas, de 186 | Antes | Agora |
| --- | --- | --- |
| foge correndo | 56% | 59% |
| foge batendo portas | 74% | 74% |
| corre em linha reta | 1% | 1% |
| parado, ou andando em linha reta | 0% | 0% |

Nenhum limite baixou e nenhuma semente mudou. Três medidas mudaram de forma:

- as fugas começam com um quarto da vida, porque os golpes novos tiram um quarto e "a um golpe do fim" passou a ser isso;
- quem foge agora se esquiva;
- a comparação com a velocidade antiga corre sem limite de fôlego, que é o que ela mede.

Dois testes de espera ganharam tempo: 10 para 20 s e 20 para 45 s, porque ele revista mais lugares.

## Diferente do decidido

- **Em campo aberto, parado ou agachado a menos de 3 m, ele sempre vê.** Atrás de um móvel, continua 1 m.
- **A investida para depois de 14 m** se não houver parede, e também o deixa atordoado.
- **Ele só se refaz em outra zona do andar**, para não surgir na mesma sala.
- **A tira aponta para onde quem anda vai estar.** Parar ou voltar faz errar.
- **Investida e estilhaço descansam 10 e 8 s**, com ao menos 3 s entre um e outro. O pedido não dizia.
- **No confronto com a arma só há a garra.** Os golpes de longe o deixavam parado como alvo (mãos ruins venciam 87%; agora 71%, antes 69%). Essa luta não abre no jogo de hoje; o lote 3 decide.

## O que o dono deve olhar jogando

1. Parar na frente dele, vindo de uma corrida: tem de apanhar.
2. Se cada aviso se entende a tempo, sobretudo a varredura (0,4 s) e o estilhaço a mais de 10 m.
3. Os 14 sons novos: volume e se cada golpe se distingue de ouvido.
4. Se Alt é bom na mão. Em alguns ambientes o Alt com o mouse é do gerenciador de janelas.
5. Se a falta de fôlego se percebe sem barra.
6. Esconder-se no armário mais próximo depois de ser visto: agora ele abre.

## Sugestão e pendências

- **Sugestão, não aplicada:** a esquiva quase se sustenta sozinha. Quem só se esquiva evita 97% dos golpes, porque o terço gasto volta em 1,7 s. Se ficar fácil, o número a mexer é uma pausa de cerca de 1 s antes de o fôlego começar a voltar.
- Arma, pé de cabra, criaturas menores e escada ficaram de fora, como pedido.
