# A partida nova (fase 1 de "O que respondeu")

Branch `leonardoksn/partida`, a partir de `5fd4c89`. Nada foi publicado, e nada desta fase deve sair antes do modelo novo do monstro: o corpo que aparece ainda é o de `vilao.glb`.

## O que mudou

- **Começo:** 21:47, de costas para a porta da escada, que bateu. A planta está caída logo à frente. Andar sem luz e sem rede.
- **Trancas:** recepção, sul (barra), norte (rede de volta), e o corta-fogo do corredor principal vira atalho do RH para a escada (crachá). Nenhuma parede mudou. O elevador é só uma porta. Testes percorrem a ordem inteira e provam que ela não trava.
- **Religar em vez de sabotar:** mesmos painéis e pistas. A energia acende 25 lâmpadas onde havia 6 de emergência, liga o leitor, o ponto e o notebook, e dobra a distância em que se é visto de luz apagada (3,8 m para 7,5 m).
- **Crachá:** o ponto do RH imprime a segunda via de quem joga.
- **Saída:** três trancos de 3 s segurando `E`, ouvidos a 30 m, com rangido a 12 m entre eles. Soltar perde só o tranco em curso. A folha cede um pouco a cada um, e nada na tela conta.
- **Primeira aparição:** nos servidores, 19 s depois da rede, fora da vista, salvo de quem está no armário da sala, que o vê se formar; aos 4 minutos, se a rede não voltar.
- **Rollback opcional:** versão certa no notebook, 20 s de preparo e 10 s de confirmação no servidor antigo, retomáveis. Fica em `Office::rollback_confirmed`.
- **Finais e derrota:** uma tela para cada, sem menu, e nenhuma se chama de ruim.
- **Textos:** papéis, mensagens e falas da parte 7. As 17 falas do jogador dos momentos novos têm voz, feita pelo processo local que já existia (sem download e sem serviço pago). **Ninguém as ouviu ainda.**
- **Saíram:** o incêndio, o alarme, o confronto obrigatório, os efeitos da sabotagem sobre o vilão e as falas dele sobre isso.
- **Salvamento:** versão 3; os antigos são recusados.

## O que foi medido

48 noites por linha; tempos em segundos (menor, média, maior), só das noites vencidas.

| Robô | Antes | Depois | Tempo antes | Tempo depois |
| --- | --- | --- | --- | --- |
| Sabe o caminho | 43/48 | **43/48** | 354, 452, 595 | 383, 541, 818 |
| Sabe e faz o rollback | não havia | **41/48** | | 512, 718, 982 |
| Perdido | 40/48 | **38/48** | 539, 672, 904 | 517, 658, 1007 |
| Perdido, sem o monstro | 48/48 | **48/48** | 388, 397, 415 | 353, 362, 372 |
| Correndo com a luz acesa | 13/48 | **2/48** | 161, 166, 189 | 170, 171, 171 |
| Terceira pessoa, sabe | 40/48 | **41/48** | 367, 499, 809 | 397, 568, 867 |
| Terceira pessoa, perdido | 39/48 | **42/48** | 569, 705, 969 | 538, 715, 911 |
| Terceira pessoa, perdido, sem o monstro | 48/48 | **48/48** | 407, 415, 419 | 372, 381, 391 |
| Terceira pessoa, correndo com a luz | 0/48 | **0/48** | | |

- Primeiro serviço feito aos 36 s por quem sabe (antes, 115 s) e aos 73 s pelo perdido: os servidores são a primeira parada.
- O descuidado passou de 13 para 2: os trancos fazem barulho e obrigam a ficar parado.
- No robô do Bevy, boa parte das derrotas vem do barulho dos trancos, que são o clímax pretendido.
- **Os números *(p)* ficaram como na proposta:** a medida não pediu ajuste. São de robô; o tempo de gente será maior.
- Nenhum limite de teste foi baixado.
- As medidas são com o monstro do agarrão. **Refazer depois de juntar o `golpe`.**

## Defeitos encontrados no caminho

- **O monstro podia parar para sempre** ao lado de uma porta que não abre para ele (já existia). Corrigido.
- **O cálculo de caminho atravessava a porta de barra** pelo lado errado, e o robô parava diante dela. Corrigido.
- Post-it e foto do telão cintilavam no armário do RH sem servir para nada. Não cintilam mais.
- Um robô podia ficar com um papel aberto para sempre. Era do robô, não do jogo.

## Diferenças e mudanças nos testes

- As fugas (`escape_tests`) são medidas com a energia ligada. No escuro ele enxerga metade, e a medida deixaria de comparar com a antiga (56%, como antes).
- Os robôs forçavam o costume de trancar portas, já desligado no jogo. Agora jogam a regra do jogo.
- A noite do robô no Bevy usa a semente 20 em vez da 16, na qual ele agora é pego nos trancos.
- Saíram os testes do que saiu: fogo, alarme, crachá dele, anúncio de estágio e elevador que fecha.

## Pendências

- **Final B:** a cena em que o monstro ergue a lâmina espera o modelo novo.
- **Telão, post-it e foto** estão no andar, sem função, até a fase 4. **Arma e confronto** só rodam nos testes, até a fase 2.
- **Extintor:** sem fogo, borrifa e não muda nada. Decidir se ganha outro uso ou sai.
- **Restos do incêndio:** textura da chama, sons de alarme, fogo e tosse continuam nos arquivos.
- **Som sem licença confirmada:** o do tiro, que já estava assim.

## Para juntar com o `golpe`

O branch dele não foi juntado. Haverá conflito; toquei no território dele em:

- `villain.rs` e `office.rs`: `is_shut_to_him`, para ele não esperar uma porta que não abre. Manter.
- `habits.rs`, `brain.rs`, `speech.rs`, `showdown.rs`: só a retirada da sabotagem, do fogo e do anúncio de estágio.
- `script.rs`, `voices.rs`, `roteiro.json`, `generate_voices.py`: falas novas do jogador. As falas e vozes dele que sobraram ficam para o `golpe` tirar.
- `tuning.rs`: números novos da partida; os de combate não mudaram.
- `save.rs`, `snapshot.rs` e `session.rs`: `rollback_confirmed` existe nos dois lados com o mesmo nome. Fica um só. A versão 3 também coincide.
- `robot.rs`: ordem nova e o fechamento do papel, em `Robot::play`.

## Fotos

Em `fotos/`: começo, escada, servidor antigo, luzes sem e com energia, papéis, notebook, finais A e B e derrota.
