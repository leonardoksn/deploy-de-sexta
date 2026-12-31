# Exame de perto (item 3 do relato de 31/12)

Branch `leonardoksn/relato-exame`, a partir de `d74a190`. Sem push nem tag.

## O que mudou

- `7a9baa1`: o que o exame descobre está escrito na cena.
  - Caixa: "ENTREGA / MÊS ANO / LIGAR EM ATÉ 6 MESES" (mês do sorteio).
  - Tampa: "DISCOS DE BACKUP / UM POR MÊS / SALA DE BACKUPS".
  - Conferidos os 27 pontos. Também estavam sem dado legível: interfone ("RAMAIS"), claviculário (papel novo com
    a sala da segunda cópia, do sorteio), caderno da ronda (22:12, 22:15, 22:18) e bilhete do plantão (22:31).
  - O relógio parado ficou mais de frente. O papel da porta da sala já estava legível.
- `381aeea`: no exame, a arma e o pé de cabra saem de cena e voltam ao sair (`Office::is_examining`). O celular, a
  planta e a lanterna já sumiam. `rust/README.md` atualizado.

## Testes

`cd bevy && ./test.sh`: verde (99 + 755 testes, 0 falhas, clippy limpo). Dois testes novos em
`evidence_tests.rs`. Os testes lentos não rodaram: só mudaram o olho e o alvo da câmera (a caixa que `E` pega é a
mesma) e o desenho.

## Fotos

`artifacts/relato-exame/antes/` e `depois/` (`exame-<ponto>-perto.png`). O roteiro das fotos agora põe o pé de
cabra na mão antes de cada exame.

## Escolhas de gosto

- Letras grandes e câmera mais perto, em vez de abrir uma folha 2D por cima da cena.
- Os textos das etiquetas são novos; o caderno e as falas não mudaram.
- A textura do papel tem manchas e tarjas que passam por baixo de parte das letras (caixa, claviculário). Lê-se.

## Sem conferir

- Ninguém jogou: as fotos são sem janela e com a lanterna acesa. Sem lanterna, o caderno da ronda, que já é o
  mais escuro, pode ficar difícil de ler.
- O quadro geral ("esse está quente") não foi mexido: não há dado escrito a ler.
