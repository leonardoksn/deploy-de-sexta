# Dúvidas de gosto: ato 2, o mercado

Estas escolhas foram feitas antes do recado, dentro dos commits 50e8f54 e 163cf24. Por isso não se desfazem com um `git revert` só delas. Digo onde se muda cada uma.

1. **Quanta luz.** Escolhi salas com 1,0 e corredores com 0,8, acima do escritório (0,35 a 0,8), porque nas primeiras fotos, com 0,75 e 0,55, a área de venda me pareceu escura demais. Ainda é escuro: o brilho médio das fotos é parecido com o do escritório. Muda em `rust/src/world/market_build.rs`, em `market_lamps`.
2. **Altura do teto.** Era 4,2 m em tudo. Agora a área de venda e o depósito têm 6,4 m, com a chapa do galpão à vista. Foi trabalho pequeno. Commit só disto: `7bf7010`; `git revert 7bf7010` volta ao teto baixo. Como a câmera olha de cima, a diferença se vê pouco: compare em `teto-antes-depois.jpg`.
3. **Até onde se vê na área de venda.** Deixei a névoa do escritório: o fundo do salão some no escuro. Muda em `bevy/src/camera.rs`.
4. **Móveis que a planta não tem.** Pus 49, para as salas não ficarem nuas. Estão todos em `EXTRA_FITTINGS`, em `rust/src/world/market.rs`.
5. **Câmera por corredor de gôndola.** Cada corredor tem o seu corte seco. São 36 planos na área de venda; se cansar, junta-se corredores em `bevy/src/planos_mercado.rs`, em `pieces`.
6. **Cor de cada sala.** Gerência com lambri e carpete, RH esverdeado, comercial ocre, monitoramento azul escuro, lojas cada uma com a sua. Vieram no commit 8883e8a, que o pedido mandou fazer; as cores mudam em `rust/src/world/market.rs`, nas constantes de acabamento.
