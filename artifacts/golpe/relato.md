# O golpe no lugar do agarrão (fase 1)

Branch `leonardoksn/golpe`, a partir de `5fd4c89`. Nada foi publicado, e nada desta fase deve sair antes do modelo novo do monstro.

## O que mudou

- **Golpe** (`rust/src/world/strike.rs`, números em `StrikeTuning`): ergue a lâmina, acompanha, trava a direção e golpeia. Acerto tira metade da vida, empurra e tira o controle por 0,4 s; erro deixa a ponta presa. Porta fechada no meio protege, mesmo fechada durante o aviso. Agachar ou apagar a luz não protege. No esconderijo, só golpeia se viu entrar ou se abriu para revistar.
- **Tiro:** um acerto durante o aviso cancela o golpe (`cancel_warning`, chamado em `hit_villain`). É o gancho para a fase 2.
- **Derrota:** o segundo golpe derruba o jogador; a noite acaba 0,9 s depois, com os olhos no chão.
- **Sentidos:** parado há 0,5 s, com a luz apagada e fora de perseguição, só é achado a 1,0 m. Mãos ocupadas, painel aberto e celular na mão contam como movimento (decisão minha: a tela e os gestos entregam).
- **Mudo:** saíram as falas, as mensagens, a convocação, as 31 gravações e os 3 resmungos dele. A chegada é só o elevador. Antes de revistar um esconderijo a lâmina raspa, no lugar da fala que avisava. O costume de trancar portas está desligado em `HE_LOCKS_DOORS`.
- **Rollback:** com `Office::rollback_confirmed`, ele trava de tempos em tempos, até com a lâmina no alto (o golpe atrasa, não se perde). Medido: a perseguição cai de 3,9 para 3,5 m/s em média.
- **Posturas:** `Raise`, `Strike`, `Stuck` e `Rise`, com os nomes de animação `erguendo`, `golpeando`, `presa` e `levantando`. As outras já existiam: `Walk` (parado e andar), `Chase`, `Hurt`, `Fallen`. Enquanto o arquivo não tem essas animações, tocam as de hoje com o corpo inclinado; quando tiver, elas entram sozinhas.
- **Sons novos:** `blade_up`, `blade_down` e `blade_free`, feitos por `rust/sounds/generate.py`. **Ninguém os ouviu ainda.**
- **Salvamento:** versão 3; os antigos são recusados.

## O que foi medido

186 encontros por conduta e 48 noites ou lutas por linha. As saídas completas estão em `medidas/`. As noites inteiras e o confronto foram medidos antes de o café cair para 12%; a suíte completa rodou depois e passou.

| Medida | Alvo | Antes (agarrão) | Agora |
| --- | --- | --- | --- |
| Foge de quem o viu | 50 a 70% | 56% | **66%** |
| Só corre | 55 a 75% | 56% | **66%** |
| Corre em linha reta | menos de 20% | 1% | **1%** |
| Fica parado | sempre atingido | 0% escapa | **0% escapa** |
| Recua ao ver o aviso, reação de 0,2 a 0,4 s | metade a dois terços | não havia | **68%** dos golpes |
| O mesmo, reação sempre de 0,3 s | | não havia | 87% dos golpes |
| Bate as portas | 50 a 75% (teste) | 67% | 73% |
| Com café | até 85% (teste) | 73% | 77% |
| Confronto, atira e corre | 70% ou mais (teste) | 96% | 100% |
| Confronto, mãos ruins | 35 a 75% (teste) | 69% | 69% |
| Noite inteira, cauteloso | | 43/48 | 45/48 |
| Noite inteira, cauteloso em terceira pessoa | | 40/48 | 42/48 |
| Noite inteira, correndo com a luz acesa | pego em metade ou mais (teste) | 13/48 | 13/48 |

Nenhum limite de teste foi baixado.

- **A esquiva depende muito da reação.** Reagindo sempre em 0,3 s, o robô evita 87%, acima do alvo; variando entre 0,2 e 0,4 s, 68%, um ponto acima de dois terços. Por isso a medida cobrada pelo teste é a segunda. Precisa de gente jogando para confirmar.
- **Esconder-se em plena fuga quase não conta:** "foge" e "só corre" deram o mesmo resultado, porque o robô nunca acha tempo de entrar num armário. Antes já era quase assim (81 e 82 pegos).

## O que ficou diferente da proposta

Com os números da proposta, fugir ficou fácil demais: 89%. Era o risco previsto. Ajustei na ordem pedida, e ela sozinha não bastou.

| Número | Proposta | Agora | Por quê |
| --- | --- | --- | --- |
| Avanço no começo do aviso | nenhum | 0,3 s, só atrás de quem corre | 89% → 77%. Avançar também contra quem está parado zerava a esquiva |
| Ponta presa | 1,2 s | 0,9 s | pesa pouco |
| Perseguição | 3,8 m/s | 4,2 m/s | traz a fuga e as portas batidas para o alvo |
| Começo do aviso | 1,8 m | 1,8 m, ou antes se o jogador corre na direção dele (0,5 s de antecedência) | **fora da ordem pedida**: sem isso, passar correndo ao lado dele era seguro, e correr com a luz acesa vencia 35 de 48 noites |
| Avanço no confronto | não dizia | o aviso inteiro, 0,6 s | **fora da ordem pedida**: sem isso, mãos ruins venciam 98% |
| Café | 18% mais rápido | 12% | é número do jogador, acertado por este mesmo teste; com 18%, fugir com café ia a 91% |

## Território do `partida`

O `partida` ainda não tinha commits. Mexi no mínimo, mas 37 arquivos mudaram nos dois lados. Os que pedem atenção na junção:

- **`rollback_confirmed`:** ele criou o mesmo campo, com o mesmo nome, em `Office` e no salvamento. Fica um só. A versão 3 do salvamento também é igual nos dois.
- **`robot.rs`:** `dodge` entra em `Robot::tick`; e o robô tenta outro lado quando a folha de uma porta cobre o crachá no corpo (ficava preso em 13 de 240 noites; uma pessoa não fica).
- **`tuning.rs`:** `StrikeTuning` é novo; `LifeTuning` e `ManagerTuning` perderam os campos do agarrão e da voz.
- **`script.rs`, `speech.rs`, `roteiro.json`, `sabotagem.rs`:** saíram as falas dele e o anúncio dos estágios.
- **`session.rs`:** os motivos da derrota dizem "Ele", sem o nome.
- **`showdown.rs`:** saíram as falas dele e entrou o cancelamento do aviso.
- **`sounds.rs`:** os sons 33 a 35 são da lâmina, e `S_VOICE` e `S_SAID` andaram; os dele, no fim da lista, não colidem.

## Pendências

- **Com o `partida`:** o título "Você foi alinhado.", a mensagem da Diretoria que cita o monstro, e o nome dele no texto da arma, no objetivo do confronto e na mensagem da Portaria.
- **Com o modelo novo:** as animações das posturas; e tirar `agarrao_*` e `gerador/agarrao.py` de `bevy/modelos/`, que não toquei. O celular aceso na mão dele também continua nas regras.
- **Fase 2:** não se refazer depois de derrubado com o rollback feito. `Stance::Rise` está pronta e ainda não é usada.
- **Ouvir os três sons da lâmina** e jogar uma perseguição de verdade.

## Verificação

- Testes rápidos e `clippy`: passam.
- `./test.sh --tudo`, uma vez no fim: 668 testes, nenhuma falha, clippy limpo. Depois dela só mudou a trava do rollback (de 0,6 para 0,4 s); refiz os testes rápidos, as fugas e o clippy.
- Fotos em `fotos/`, olhadas uma a uma: aviso, golpe, empurrão, ferido, queda, captura e as três posturas novas de frente e de lado.
