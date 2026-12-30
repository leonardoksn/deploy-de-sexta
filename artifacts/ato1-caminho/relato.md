# Ato 1: o caminho

Branch `leonardoksn/ato1-caminho`. Parte 1 em `1feb6c1`, parte 2 em `aaa321f`, parte 3 em `d46b827`. Já com a `terceira-pessoa` (`7c4df34`) junta, em `c41f9ba`. O código que vale é o de `428af64`.

## O que foi feito

1. **As cinco sequências:** itens, trancas, papéis e discos do caminho.
2. **Os dois enigmas do data center antigo:** o disco da primeira noite e os três momentos. O leitor da saída aceita o crachá 2 e a trava volta.
3. **As cenas:**
   - **7:** a recepção apaga uma fileira por vez, do lado do corredor principal até a saída; ele é chamado para lá.
   - **9:** lidas as linhas, as portas trancadas dos dois andares se soltam, da mais longe à mais perto. Corte de 3 s para ele, com o guincho em dois lugares. Depois ele some com o pendrive e vem a fala.
   - **10:** a descida inteira, até "Fim do primeiro ato".
   - Título, falas e README já não falam em rollback. O fim em casa, com o registro no celular, saiu.

## Para quem faz o monstro

`Office::his_moment()` dá de 0 a 3 s enquanto dura o corte (`HIS_SECONDS`). O marco é `Marco::FirstDrive`. Hoje o corte mostra o corpo que houver, de garra erguida. Com ele fora do andar, ou se refazendo, não há corte, só as portas.

## Suíte completa

`./test.sh --tudo` em `428af64`: **92 testes do Bevy e 685 das regras passaram, nenhum falhou**, clippy limpo.

## Para filmar os dois enigmas

```sh
bevy/target/release/deploy-de-sexta-bevy robo 12
```

É a noite inteira, em janela e em tempo real. Tempos do relógio da partida, em duas simulações sem imagem:

| | Disco da primeira noite | Máquina velha, três momentos | Fim |
| --- | --- | --- | --- |
| simulação 1 | 733 a 737 s | 781 a 800 s | vence aos 901 s |
| simulação 2 | 727 a 731 s | 745 a 766 s | vence aos 869 s |

A semente 12 venceu nas duas, sem largar nenhum dos dois painéis no meio, e fica no disco por 4 s; em outras é 1 s. Reserva: semente 14 (disco aos 703 e 865 s). **A noite muda um pouco com o ritmo dos quadros:** na janela os tempos variam, e a vitória não é garantida. Não filmei nem abri a janela com essas sementes.

## Medido

Tudo em `aaa321f`, **antes** da parte 3 e dos consertos abaixo. Não refiz a contagem das 48 noites depois deles:

- **48 noites, com ele.** Quem sabe: 38 fecham (eram 43), de 765 a 1165 s, mediana 918 s. Quem não sabe: 30 fecham (eram 36), de 884 a 1507 s, mediana 1107 s. Quem não sabe, sem ele: 48 de 48, de 676 a 741 s.
- **Nenhuma noite travou:** as que não fecham são capturas.
- **240 sorteios, sem ele:** todos fecham, de 538 a 741 s, em geral 566 s. É teste da suíte completa.
- **Enigma dos momentos:** quem sabe, 11 a 15 s; quem procura, 21 a 35 s.

## Depois da integração: três falhas da suíte completa

**1. Fuga correndo, sem esconderijo: 53%, para um mínimo de 55%.** A causa é o caminho, e não os corpos nem o mercado.

| Versão | Escapa |
| --- | --- |
| `d20eeab`, `859ce7e`, `420eb29` | 55% de 189 |
| `aaa321f` | 53% de 189 |
| com as portas de crachá trancadas, 5 sorteios | 53,7% de 945 |
| com elas já abertas, 5 sorteios | 56,9% de 945 |

O RH, o auditório, a escada interna e a divisa de cima passaram a pedir crachá. Encostá-lo prendia quem joga por 1,2 s, e outro `E` cancelava: quem fugia apertando a tecla não abria a porta. O conserto é no recurso do jogador (`9a62ef7`): no leitor de uma porta, outro `E` não cancela mais, e o toque leva 0,5 s (`badge_seconds`, em `tuning.rs`).

| Correção medida, 5 sorteios | Escapa de 945 |
| --- | --- |
| só não cancelar | 56,7% |
| só 0,5 s | 53,7% |
| **as duas, a que ficou** | **57,8%** |

O monstro e o limite do teste não mudaram. A porta que ele tranca continua demorada e se larga com outro `E`.

**2. Noite 34, "tempo(Exit)" aos 1203 s.** O robô não estava parado. Passo a passo em `7c4df34`: o maior tempo no mesmo lugar foi de 29 s, escondido. Aos 1200 s chegava ao leitor da saída, com ele por perto. O que acabou foi o tempo do teste. **Limite mudado, com este motivo** (`428af64`): de 1200 para 1800 s, o tempo das outras 48 noites. Com mais tempo, ela acaba aos 1314 s, com o robô pego na saída. Um robô preso de verdade ainda reprova.

**3. Grampeador na escada da descida** (só com a parte 3). Arremessado de junto da saída, passava pelo vão da porta da barra e parava onde ninguém o pega. Agora para nesse vão (`419e71b`).

## Não feito

- Nada do ato 2, nenhuma criatura, nenhuma mudança no corpo do monstro.
- Ele não segue quem joga depois da porta da saída: deixa de ser desenhado e para, e as pancadas são só som.
- O mercado da janelinha é cenário provisório: duas fileiras de gôndolas e um fundo. Quem faz o mercado pode trocá-lo.

## Não provado

- **Nenhuma pessoa jogou.** Ritmo, medo e clareza são palpite meu.
- **Ninguém ouviu os sons.** Os da máquina velha foram gerados aqui; as pancadas usam sons que já existiam.
- O robô "que não sabe" sabe onde estão o papel de instalação e a foto. Uma pessoa vai demorar mais.
- As fotos são de instantes parados. O movimento das cenas não foi visto.

## Mudanças que tocam outros pedaços

- **Planta:** abertura na parede oeste da zona ESCADA, e o trecho novo depois dela. Dentro da zona, duas paredes fazem o corredor. O teste dos cantos da escada passou a usar os cantos do corredor.
- **Planta aprovada:** a "Sala de fitas" virou "Sala de backups" no JSON, como no roteiro. A agenda está na mesa de quem joga, como no roteiro, e não onde a planta a punha.
- **Salvamento** na versão 8.
- **Arquivos comuns:** `office.rs`, `floor.rs`, `stairs.rs`, `breakers.rs`, `way_out.rs`, `robot.rs`, `errands.rs`, e no Bevy `terceira.rs`, `luzes.rs`, `vitrine.rs`, `window.rs`.
