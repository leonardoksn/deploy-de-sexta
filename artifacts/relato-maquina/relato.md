# Máquina velha e papel dos painéis (itens 2 e 6)

Branch `leonardoksn/relato-maquina`, a partir de `terceira-pessoa` (`d74a190`). Sem push.

## Item 2: a máquina se explica (`eb7bc8c`)
- Faixa na tela, embaixo do programa: sem disco, lendo, recusado e devolvido (em vermelho, até entrar outro), aceito sem unidade, cópia, cópia completa e falta o Escritório.
- Na cópia: três casas (uma por parte), régua da gravação com o ponto onde se está e onde ficou cada parte copiada. Os momentos que faltam não são marcados.
- Vidro preto no começo: "DISCO ACEITO. / GRAVACAO DAQUELA NOITE. / [D] AVANCA >>>" (a última pisca).
- Um toque a cada segundo de gravação que corre, mais agudo para a frente.
- Linhas do programa um pouco mais juntas, para a faixa caber no vidro.

## Item 6: o papel saiu dos painéis (`c40197f`)
- Saíram o canto ANOTADO dos quatro painéis, a "lista do que falta" (o mesmo papel, antes de saber a resposta, com o modo em que `E` fechava o painel) e a data anotada ao lado das gavetas, com o código e os testes que só serviam a eles.
- O caderno e os papéis da bolsa continuam.

## Verificação
- `cd bevy && ./test.sh`: verde (Bevy 99 passados e 3 ignorados; núcleo 749 passados e 39 ignorados; clippy limpo).
- Testes lentos afetados, `cargo test --release -p nucleo --lib -- --ignored robot_ orders_`: 13 passados. A suíte completa (`--tudo`) não foi rodada.
- A máquina do começo ao fim: os robôs fecham o ato por ela (240 sorteios); o A/D com painel aberto é coberto por `an_open_panel_keeps_its_keys`.
- Fotos em `artifacts/relato-maquina/antes` e `depois`, olhadas.

## Escolhas de gosto
- Textos da tela da máquina, sem acento, como os que ela já tinha.
- A régua mostra onde se copiou, nunca onde copiar.
- A tira do papel de instalação debaixo da tela ficou (não é o canto ANOTADO).
- Sem o papel, também saíram o aviso "Errar aqui faz barulho" e o que o painel pedia; agora `E` mexe no painel desde o começo, e `Esc` sai.
- A data da entrega saiu do lado das gavetas; fica no caderno (o item 3 a mostra no exame).
- Os painéis ficaram onde estavam, um pouco à esquerda do centro, para não mexer nas áreas de toque do mouse.

## Sem conferir
- Ninguém jogou numa janela nem ouviu o toque novo.

## Achado e junção
- A letra manuscrita não tem aspas: no caderno, a linha da ronda sai sem as aspas de "Não é gente." (já era assim; não mexi). O teste de sinais que sobrava servia ao papel e saiu.
- Pode conflitar com o item 3: tirei `has_read_whole` e `jots_from_back` de `world/exam.rs` e mexi em `exam_tests.rs` e `evidence_tests.rs`.
