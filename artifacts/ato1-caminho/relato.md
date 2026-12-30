# Ato 1: o caminho

Branch `leonardoksn/ato1-caminho`. Parte 1 em `1feb6c1`, parte 2 em `aaa321f`, parte 3 em `d46b827`.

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

## Medido

Tudo em `aaa321f`, **antes** da parte 3:

- **48 noites, com ele.** Quem sabe: 38 fecham (eram 43), de 765 a 1165 s, mediana 918 s. Quem não sabe: ver o fim deste relato.
- **Nenhuma noite travou:** as que não fecham são capturas.
- **240 sorteios, sem ele:** todos fecham, de 538 a 741 s, em geral 566 s. É teste da suíte completa.
- **Enigma dos momentos:** quem sabe, 11 a 15 s; quem procura, 21 a 35 s.

## Não feito

- Nada do ato 2, nenhuma criatura, nenhuma mudança no corpo do monstro.
- Ele não segue quem joga depois da porta da saída: some do andar, e as pancadas são só som.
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
