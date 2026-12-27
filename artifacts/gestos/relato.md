# Relato `gestos`: o Leo pega o item e abre/fecha a porta com o corpo

Base: `25eebf2` (`terceira-pessoa`). Vale na terceira pessoa do Bevy. Na primeira pessoa e na raylib nada mudou:
continua tudo de um toque.

## O que mudou

**Caminho escolhido: pose calculada em código sobre os ossos**, não clipes no `leo.glb`. O ponto muda a cada vez
(chão, mesa, alto, cada lado, maçaneta que anda com a folha), e só a conta na hora faz a mão chegar nele. O
`leo.glb` não foi tocado.

- **Regras** (`rust/src/world/reaching.rs`, novo): um "alcance" curto. Guarda o ponto em que a mão tem de chegar,
  o segundo em que ela fecha e o segundo em que o braço já voltou. **A coisa só sai do andar no quadro em que a
  mão fecha**; a folha da porta só começa a andar quando a mão chega à maçaneta.
- **Bevy** (`bevy/src/alcance.rs`, novo): depois da animação, o tronco vira e se inclina o que falta, e ombro,
  cotovelo e pulso se resolvem por cinemática inversa de dois ossos até a palma encostar. As pernas continuam com
  os passos. O peso do gesto anda em degraus de 12 poses por segundo, como o resto do corpo; a conta do braço é
  refeita a cada quadro, para a mão não largar a maçaneta entre uma pose e outra.

### Pegar

- Vale para item, objeto solto, papel/pista, chave, crachá da mesa, planta e arma. Revistar o corpo do Daniel já
  era uma ação com clipe próprio e ficou como estava.
- Altura, pelo ponto do item: abaixo de 0,5 m o corpo desce pelo mesmo caminho de quem agacha; até 1,5 m o tronco
  se inclina; acima disso ele encosta no móvel e estica o braço para cima.
- Direção: vai o braço do lado da coisa e o tronco vira um pouco. Com a lanterna ou o celular na mão direita, vai
  sempre a esquerda, e o tronco vira mais. Atrás ou longe, o corpo vira antes e dá um ou dois passos.
- **Decisão: quem joga fica parado até a mão fechar**: 0,26 s para mesa e alto, 0,42 s para o chão, mais até
  0,55 s se precisar virar ou chegar perto. Sem isso a mão não encosta: correndo, o corpo anda mais de um metro
  nesse tempo. Depois que a mão fecha ele já anda, e o braço volta por cima dos passos em 0,3 s.

### Porta

- A mão vai à maçaneta do lado da folha em que ele está, com o braço desse lado. A maçaneta desce com a mão.
- Andando: a mão chega em 0,18 s sem ele parar, a folha abre e a mão a acompanha até ficar a 0,95 m do ombro.
- Correndo: 0,08 s, tronco para a frente, antebraço atravessado na folha um pouco acima da maçaneta. A folha
  abre em 0,26 s em vez de 0,45 s.
- Fechar: o mesmo gesto, com o tronco virando até 65° para a folha que ficou atrás.
- Trancada sem a chave: a mão vai, a maçaneta desce e bate duas vezes, e o braço volta em 0,34 s. O som e a fala
  são os de antes.
- Com chave, crachá ou barra continua valendo a ação com clipe que já existia.

### Para o `armarios`

`Office::reach_for(ponto, segundos_até_chegar, segundos_lá)` leva a mão a qualquer ponto e volta, sem prender
quem joga e sem pegar nada. O braço, a inclinação e o agachar saem do ponto. Não liguei em nada dele.

## Efeito nos robôs de teste

- Na terceira pessoa, `E` num item passa a levar de 0,26 a 0,97 s até o item entrar na mochila, e a porta abre
  0,18 s depois do toque (0,08 s correndo). Outro `E` com a mão a caminho não faz nada.
- `Robot::finish_work` agora espera a mão fechar depois de usar algo.
- Um teste de `assist.rs` esperava o item no mesmo passo do toque; agora dá 1 s ao gesto.
- **Não rodei a suíte lenta** (as noites inteiras dos robôs em terceira pessoa): é ela que diz se o tempo a mais
  muda quantas noites eles terminam.

## Barulho da porta correndo

A regra **não distingue** andar de correr: `use_door` faz sempre `make_noise(4.5)` e toca o mesmo som. Não mexi.
Só a folha abre mais depressa, o que não muda o que o Daniel ouve. Se quiser o tranco mais barulhento, é uma
decisão de equilíbrio da coordenação.

## Fotos

Cenas novas `h-*` no comando de fotos, seis quadros cada: o toque, o braço a caminho, a mão encostando, o quadro
em que ela fecha, logo depois e a volta. Não há "antes": esses gestos não existiam, e o item sumia no toque.

Folhas em `artifacts/gestos/folhas/`:

| Folha | O que mostra |
| --- | --- |
| `pegar-chao-alto.jpg` | chão de pé, chão agachado, chão com lanterna, em cima do armário |
| `pegar-lados-mesa-atras.jpg` | esquerda, direita, direita com lanterna (de cima), mesa, atrás |
| `porta-andando.jpg` | abrir dos dois lados da folha, de dois ângulos, e com lanterna |
| `porta-correndo.jpg` | o tranco, dos dois lados |
| `porta-fechar.jpg` | fechar andando e correndo |
| `porta-trancada-lanterna.jpg` | trancada, de dois ângulos |

Os PNG em tamanho cheio estão em `artifacts/gestos/fotos/` (`a/` e `b/` são as portas a ±40°, `c/` o fechar de
cima). A pasta `artifacts/` é ignorada pelo git: commitei só este relato e as folhas.

As fotos usam duas ajudas só delas: uma luz de trabalho sobre o Leo e `DEPLOY_GIRO=graus,recuo,subida`, que põe
a câmera de lado e perto (de trás, o corpo tapa a mão). `DEPLOY_ALCANCE=1` imprime quanto faltou para a palma
encostar.

**A mão encosta?** Medido no quadro em que ela fecha:

| Cena | Faltou |
| --- | --- |
| chão, mesa, esquerda, direita, atrás | 0 a 1 mm |
| abrir andando, correndo, trancada | 0 |
| fechar (no momento em que pega) | 0; depois a folha se afasta e a mão larga |
| em cima do armário de 1,9 m | 5 cm: a mão chega à beirada do tampo, não ao meio do grampeador |

## O que conferi e o que não

- Parado, agachado (chão), andando e correndo (porta): nas fotos. Pegar andando ou correndo não existe como
  estado, porque ele para até a mão fechar.
- O fechar ficou mal fotografado: nas duas cenas o corpo ou a folha tapam a mão, e a câmera corta quando a porta
  fecha. O contato ali está confirmado pela medida, não pela imagem.
- **Não joguei ao vivo**: vi tudo por fotos, que não esperam o corpo abaixar nem mostram os degraus do peso. O
  ritmo real do gesto ainda precisa de um olho humano.

## Testes rápidos

- `rust/`: `./test.sh`: 500 passam, 30 ignorados (os lentos), clippy limpo.
- `bevy/`: `cargo test --release --workspace`: 65 + 510 passam; `cargo clippy --release --workspace
  --all-targets -- -D warnings` limpo.
- Novos: 5 nas regras (`reaching_tests.rs`) e 3 no Bevy (`alcance.rs`).

## Pendências

- Rodar a suíte lenta e olhar o gesto jogando.
- A mão não fecha os dedos nem muda de orientação: os ossos dos dedos existem, mas não mexi neles.
- O que foi pego não aparece na mão depois de sair do andar.
- No alto, o tronco ainda entra um pouco no móvel, e acima de 1,9 m a mão fica curta: faltaria ficar na ponta
  dos pés.
- O aviso `[E] Pegar ...` continua na tela durante o gesto (é do HUD, fora do meu território).
- Ligar `reach_for` nos armários e gavetas.

## Arquivos fora do território pedido

- **`bevy/src/main.rs`**: uma linha de `mod` e o registro dos dois sistemas do alcance.
- **`rust/src/world/office.rs`**: o campo `reaching` e o valor inicial dele.
- **`rust/src/world/player.rs`**: duas linhas, `tick_reach` no passo e `start_reach` em `use_target`.
- **`rust/src/world/robot.rs`**: a espera em `finish_work`.
- **`rust/src/world/assist.rs`** e **`snapshot_tests.rs`**: só testes.
- **`rust/src/game/tools.rs`**: as cenas `h-*`.
- `rust/src/world/acts.rs` (citado na tarefa): a maçaneta desce com a mão.
- Não toquei em `locks.rs`, `furniture/`, celular, inventário, exame nem painéis.

Em `personagens.rs` há uma mudança que vale para todas as fotos: nelas o corpo agacha de uma vez, em vez de
depender do relógio do quadro.
