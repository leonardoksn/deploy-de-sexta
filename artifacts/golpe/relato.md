# O golpe, com o corpo novo e o curativo

Branch `leonardoksn/golpe`, já com o `leonardoksn/monstro` dentro. Nada foi publicado. A fase anterior (o golpe no lugar do agarrão) está no histórico deste arquivo, em `06e442c`.

`./test.sh --tudo` passou: 79 + 593 testes e clippy limpo. Nenhum limite de teste foi baixado. **Vi quadros parados e sequências de fotos; ninguém jogou nem ouviu os sons novos.**

## O que mudou

- **Garra e passo:** saíram a lâmina e os sons de metal. A garra chega a 1,23 m do meio dele, e um passo de 0,69 m na direção travada leva o corpo até o jogador.
- **Porta:** no vão, o mesmo aviso termina numa estocada, com a versão de porta do modelo. Porta fechada continua protegendo.
- **Corpo novo:** todas as posturas do golpe estão ligadas às animações (`posturas.md`). Entraram `Crawl` (arrastando) e `Defeat` (derrota); `Crawl` e `Rise` só serão usadas na fase 2.
- **Depois de um acerto ele não volta mais.** A regra já anda o passo; o desenho desconta o avanço da animação, e a garra chega no instante em que a regra acerta.
- **Derrota:** a noite acaba 2,9 s depois do golpe que mata, em vez de 0,9 s. O jogador fica sem controle nesse tempo.
- **Luz do celular do monstro:** saiu das regras.
- **Curativo no lugar do café:** devolve metade da vida em 3 s parado, com as mãos ocupadas, e pode ser largado sem se perder. São seis: quatro soltos, um na caixa da recepção e um na da cozinha. A cafeteira virou cenário.
- **Salvamento:** versão 4; os antigos são recusados.

## As medidas

186 encontros por conduta; 48 noites ou lutas por linha. "Antes" é a fase anterior, com lâmina e café. Saída completa em `medidas/depois-tudo.txt`.

| Conduta | Alvo | Antes | Agora |
| --- | --- | --- | --- |
| Foge de quem o viu | 50 a 70% | 66% | **61%** |
| Só corre | 55 a 75% | 66% | **61%** |
| Corre em linha reta | menos de 20% | 1% | **1%** |
| Fica parado | sempre atingido | 0% escapa | **0% escapa** |
| Recua ao ver o aviso, reação de 0,2 a 0,4 s | metade a dois terços | 68% dos golpes | **70%** |
| O mesmo, reação sempre de 0,3 s | | 87% | 91% |
| Bate as portas | 50 a 75% (teste) | 73% | 70% |

| Noite inteira | Antes | Agora | Em terceira pessoa, antes | Agora |
| --- | --- | --- | --- | --- |
| Cauteloso, sabe o caminho | 45 | **45** | 42 | **39** |
| Cauteloso, perdido | 40 | **38** | 40 | **41** |
| Correndo com a luz acesa | 13 | 18 | 1 | 4 |

- **O cauteloso não caiu o bastante para pôr mais curativos:** ficou entre 3 noites a menos e 1 a mais em 48. Mantive seis.
- **Recuar está no limite:** 70%, acima dos dois terços pedidos e na borda do teste. Se quiser mais aperto, o número a mexer é o passo.
- **Confronto:** quem atira e corre vence 100%; mãos ruins, 69% (o teste aceita de 35 a 75%).

## O passo tem três tamanhos

Com 0,69 m para todos, bater portas ia a 76% e mãos ruins venciam 94%, acima dos limites.

| Quando | Passo | Por quê |
| --- | --- | --- |
| Jogador parado ou andando | 0,69 m | dá para recuar |
| Atrás de quem corre | 0,95 m | ele não freia |
| Confronto | 1,5 m | com 1,2 m, mãos ruins venciam 88% |

Um móvel que impeça o passo protege em parte: ele dá a volta em vez de golpear.

## A luz e o escuro

- **Tirar o celular escureceu a chegada dele:** dos 87 esconderijos, os iluminados com ele na frente caíram de 71 para 14. Não muda quem ele acha: isso só depende da energia do setor.
- **Nenhum teste nem robô supõe que ele seja invisível no escuro.** O robô o percebe pelo som, pela distância e pela linha livre, não pela fenda. Uma pessoa, que vê a fenda a 9 m, terá um aviso que o robô não tem.

## O que ficou estranho nas fotos

- **Tela da derrota:** de muito perto, o rosto dele sai do quadro (`11-captura.png`).
- **Derrota em terceira pessoa:** a cena fica pequena e escura; ele se curva a uns 2 m de quem caiu, e não por cima.
- **Peito estourado:** no golpe, com a lanterna acesa, o peito e os chifres viram uma mancha branca.
- **Depois de acertar,** ele fica 1,6 s imóvel, de pé.
- **Erro com a garra presa:** a regra dá 0,55 s à animação de 1 s; só aparece o segundo puxão.
- **Enfaixar** ainda soma dois gestos antigos, sem o rolo na mão.
- **De caído a rastejando** não foi visto em sequência, porque nenhuma regra pede isso ainda.

## Para a junção com o `partida`

- **Salvamento:** versão 4, com `aid_taken`; saíram `coffee_left` e os campos da cafeteira.
- **Sons:** os números de `sounds.rs` andaram, porque saíram três e entraram dois.
- **`brewer.rs` virou `aid.rs`.** `Thing::Coffee` virou `Thing::Bandage`.
- **`robot.rs`:** `cure` procura curativos; e o robô sai do esconderijo em que entrou ao tentar pegar o crachá (uma noite em 72 travava nisso).
- **Testes de captura:** três esperam 2,9 s a mais, pela cena da derrota.
- **Do `monstro` mudei** `personagens.rs` (o avanço do golpe) e tirei o bloco do celular de `luzes.rs`. Não toquei em `bevy/modelos/`.

Apagados, com o café: `brew`, `brew_done`, `coffee_breath` e `coffee_end` em `assets/sounds_novos/`, e `gulp` em `rust/sounds/`. Estão no histórico do git.
