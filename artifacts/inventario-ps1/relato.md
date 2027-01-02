# Inventário e celular com aspecto de PS1 (2027-01-02)

Relato do dono, seção 11 de `docs/superpowers/specs/2026-12-31-fim-do-ato1-design.md`.

## O que mudou

- **Inventário:** quatro seções (armas, itens de uso, itens-chave, documentos), barra de título com a mochila
  tomada, ficha com a figura grande, quantidade e "na mão", e a faixa de baixo com o que está na mão. A mochila
  continua uma só, com as mesmas vagas e teclas 1 a 6. Figurinha nova do pé de cabra (a antiga era um risco).
- **Celular:** carcaça de plástico chanfrada com textura, parafusos e alto-falante; fundo em degraus pontilhados
  no lugar das faixas, manchas e linhas; cursor igual ao do inventário; selo "NOVA" sem cobrir a hora.
- Botões do celular, tamanho do aparelho e regras: iguais.

## Arquivos

- `antes-e-depois.png`, `inventario-e-celular.mp4`.

## Como foi conferido

- `bevy/test.sh` (regras, Bevy e clippy). A suíte `--tudo` não rodou: é de quem integra.
- Fotos sem janela: inventário, celular no escritório e no mercado (mapa), animação de tirar o aparelho.
- O vídeo é montado de fotos seguidas, com a navegação por teclado; ninguém jogou, e controle e mouse só foram
  cobertos pelos testes.

## Ficou de fora

- O modelo 3D do celular na mão (`bevy/modelos/gerador/objetos.py`, que entra no `jogador.glb`): não mexi, para
  não regravar o binário do personagem enquanto outra sessão trabalha nele.
- A figurinha do revólver continua escura e fina.
- Com aviso e mensagem longos juntos, a faixa de baixo cobre os documentos até eles sumirem.
