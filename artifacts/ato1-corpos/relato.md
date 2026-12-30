# Corpos do ato 1

As duas partes estão prontas, no branch `leonardoksn/ato1-corpos`. **Gasto: US$ 0,30**, tudo na criatura menor (uma imagem,
0,08 pelo preço de tabela, e um modelo 3D, 0,22). As etapas do monstro não custaram nada.

O agente do combate já trouxe a criatura para o branch dele. As etapas ele ainda não tem: falta a regra mudar `BodyStage`.

## O que fiz

- **A criatura menor** (`criatura.glb`): um pano preto, um braço e uma máscara fechada, com 1,67 m. Dez animações: as sete
  pedidas, o aviso do golpe à parte, acordar de manequim e mexer-se caída. O uniforme de loja é uma parte que se esconde.
- **As etapas 2, 3 e 4 do monstro** (`vilao.glb`): um modelo só, com seis partes que aparecem ou somem, e quinze animações novas.
- **A escolha por etapa** (`bevy/src/etapas.rs`, arquivo novo), já ligada ao desenho. Como usar está em [nota.md](nota.md).

## Fotos, no escuro do jogo

| | De frente | De lado |
| --- | --- | --- |
| Criatura | [foto](criatura/01-parada-frente.png) | [foto](criatura/02-parada-lado.png) |
| Criatura de uniforme | [foto](criatura/03-uniforme-frente.png) | [foto](criatura/04-uniforme-lado.png) |
| Etapa 1 | [foto](etapas/1-frente.png) | [foto](etapas/1-lado.png) |
| Etapa 2 | [foto](etapas/2-frente.png) | [foto](etapas/2-lado.png) |
| Etapa 3 | [foto](etapas/3-frente.png) | [foto](etapas/3-lado.png) |
| Etapa 4 | [foto](etapas/4-frente.png) | [foto](etapas/4-lado.png) |

O corte de três segundos: [fechado](etapas/corte-1.png), [abrindo](etapas/corte-2.png), [aberto](etapas/corte-3.png). As
outras animações estão nas pastas `criatura/` e `etapas/`.

## O que medi

- As 26 animações que o monstro já tinha estão iguais, byte a byte, no arquivo final.
- Na etapa 4 a ponta dos chifres fica entre 4,1 e 4,2 m andando; o teto está a 4,2 m. No corte, passa dele em 2 cm.
- Na porta (2,60 m de altura), a etapa 4 passa com 2,53 m no ponto mais alto, e ao arrombar, com 2,50 m.
- O arquivo do monstro foi a 3,1 MB, e a malha, a 3.944 triângulos somando todas as partes, inclusive as escondidas.
- Suíte completa, com as partidas simuladas: 645 testes das regras e 87 do Bevy, todos passaram; clippy sem avisos. Rodei os
  comandos do `./test.sh --tudo` com os dois pacotes ao mesmo tempo, e não o script em si.

## O que não ficou bom

- **A etapa 2 é a que menos se distingue.** No escuro, o que muda é o manto mais estreito e os braços soltos.
- **O manto da etapa 4 é mais largo que a porta:** 1,74 m no corpo de tamanho normal, quase 2 m na etapa 4, contra 1,20 m.
  As pontas do pano e dos chifres atravessam o batente.
- O manto corta a perna em vários quadros das animações novas, mais de joelhos e na corrida curvada da porta. Partes do
  corpo entram no chão: até 16 cm ao refazer-se, 15 de joelhos e 11 na corrida. De joelhos, a barra do manto entra 29 cm.
- A segunda fenda não tem a borda escura da primeira. De perto parece colada; a mais de 2 m não se nota.

## O que não fiz

- As etapas 5 e 6. Ficou lugar para elas, mas os quatro braços pedem ossos novos.
- A regra que muda a etapa, o som, e a poeira ou o risco dos chifres no teto.
- O segundo acerto da garra dupla: a animação existe, a regra não o conta.

## O que não está provado

- **Não vi nada em movimento.** Julguei quadros parados, no Blender e no jogo.
- Não testei a troca de etapa no meio de uma partida, só cada etapa separada, nas fotos.
- Não medi o custo por quadro das partes novas.

## Mexi fora dos modelos

- `bevy/src/personagens.rs`: a animação e o tamanho passam por `etapas.rs`, e as variáveis das fotos. O `ato1-combate` também
  mudou este arquivo, então a junção pode pedir atenção em `direct` e em `find_player`.
- `bevy/src/main.rs`: duas linhas. `rust/src/game/tools.rs`: duas cenas de foto.

As escolhas de aparência que cabem ao dono estão em [duvidas-de-gosto.md](duvidas-de-gosto.md).

O executável está em `bevy/target/release/deploy-de-sexta-bevy`, com o atalho `modelos` ao lado.
