# Dúvidas de gosto: criaturas digitais

| Dúvida | O que escolhi | Para desfazer só isso |
| --- | --- | --- |
| Quatro ou cinco patas no Corrupted Process? O pedido diz quatro, a imagem mostra cinco. | Cinco, como na imagem. | Reverter o commit "dá ao gabinete a quinta pata da imagem" (ou `FIFTH = False` em `processo.py`). |
| A tela acesa atravessa a névoa do jogo? Sem isso, a mais de uns 5 m ela some no escuro. | Sim, como a fenda do monstro. | Tirar o bloco de `SCREEN` em `find_player`, `bevy/src/personagens.rs`. |
| Que altura elas têm? A imagem não dá escala. | Glitch Man, Window Spirit e Data Daemon com cerca de 2,3 a 2,5 m; o gabinete com 1,4 m, e 1,8 m com os cabos. | O número que divide os pixels em `at()` (198 no Glitch Man, 585 no Data Daemon). |
| A terceira vista do Glitch Man é a frente ou as costas? | Costas: por isso há uma tela estreita atrás do monitor. | A linha `half_turn` em `glitch.py`. |
| As janelas do corpo do Window Spirit também acendem? | Acendem pouco; só a da cabeça é forte. | `power` em `window()`, em `janelas.py`. |
| Como cada uma ataca? A imagem não diz. | Glitch Man desce o braço; o gabinete empina e morde; as janelas soltas avançam; o Data Daemon gira a seta e fecha as garras. | As poses `golpeando` de cada arquivo. |
| A borda do Data Daemon pequeno parece neon de perto. Serve? | Violeta e contínua, um pouco acima do brilho mínimo que atravessa o escuro do jogo. | `RIM` em `digital.py`. Abaixo de 0,35 no azul, o corpo volta a sumir a 8 m. |
| O grande ganha o mesmo remédio? | Não mudei; só há fotos de teste. | Nada a desfazer. |
