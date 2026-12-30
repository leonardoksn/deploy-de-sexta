# Nota para quem ligar as criaturas ao jogo

Os segundos são os do arquivo, medidos no GLB (30 quadros por segundo; o primeiro quadro está em 0,03 s). As criaturas olham para -Z, em metros, com os pés na origem.

## Glitch Man: `bevy/modelos/glitch.glb`

| Animação | Duração | O que acontece |
| --- | --- | --- |
| `parado` | 4,03 s, repete | Respira e balança. Hoje o jogo congela `parado` no primeiro quadro. |
| `andando` | 1,63 s, repete | Dois passos, 2 m por volta. |
| `golpeando` | 2,10 s, uma vez | Ergue o braço direito até 0,43 s e segura até 0,77 s. Desce, e a garra chega embaixo em 0,90 s. Fica no chão até 1,50 s e volta. |
| `ferido` | 0,97 s, uma vez | Tranco para trás entre 0,13 s e 0,27 s. |
| `caindo` | 1,83 s, uma vez | Cai de bruços e fica na última pose. |

**Não há `erguendo`.** O jogo usa `erguendo` durante o aviso e `golpeando` só na descida, com o segundo 0 logo antes do acerto. Se a animação pedida não existe no arquivo, o jogo mostra `parado`. Aqui as duas estão em `golpeando`: use de 0,03 a 0,77 s como aviso, e comece a descida em 0,77 s.

**Alcance do golpe**, da origem dele até a ponta da garra:

- No meio da descida (0,83 s): 1,5 m à frente, a 2,1 a 2,4 m do chão, acima da cabeça do jogador.
- Embaixo (0,90 s): 1,2 m à frente, de 0,2 a 0,6 m do chão, quase no eixo do corpo.
- Um alcance de regra de 1,2 a 1,5 m combina com o que se vê. A malha não anda sozinha: o avanço, se houver, é da regra.

**Tamanho:** 2,5 m de altura parado, 2,3 a 2,4 m andando, e até 3,3 m com o braço erguido. Em pé, tem 1,6 m de uma garra à outra. O vão das portas não foi conferido.

**Tela:** três materiais.

- `corpo`: a pele.
- `tela`: os vidros acesos.
- `tela_apagada`: os mesmos vidros, sem luz, um pouco atrás.

Para apagar, ponha `Visibility::Hidden` nas malhas cujo `GltfMaterialName` é `tela`; para acender, `Visibility::Inherited`. O `tela_apagada` pode ficar sempre visível. Nada pisca: troque uma vez, sem alternar. `find_player`, em `personagens.rs`, já tira a névoa de `tela`. Nas fotos, `DEPLOY_SEM_PARTE=tela` apaga.

**Ossos úteis:** `cabeca` (vira o monitor), `mao_d` e `ponta_d` (a garra do golpe), `solto_0` a `solto_4` (blocos soltos).

**Limite conhecido:** ao cair, pontas entram até 32 cm no chão em quadros de passagem.

## Data Daemon pequeno: `bevy/modelos/daemon_pequeno.glb`

Além das cinco animações, tem `apontando` (2,53 s, uma vez): ergue o rosto, e a seta sai do anel, cresce 1,9 vez e trava em 0,53 s. A garra direita vai junto. Fique na última pose para manter a trava.

**Mirar a seta:** gire o osso `cursor` em volta do eixo Y dele mesmo, por cima do giro de repouso:

```rust
cursor.rotation = repouso * Quat::from_rotation_y(angulo);
```

- `repouso` é o giro do osso no arquivo, e não a identidade.
- Com 0, a ponta está para cima, 24° para a direita dele (a esquerda de quem o vê de frente).
- Com -204°, aponta para baixo na lente. Em `apontando`, com o rosto erguido, isso é para a frente e para baixo. É o giro da pose.
- Ângulo positivo leva a ponta de cima para a direita dele.
- As animações também escrevem nesse osso: aplique o giro depois delas, a cada quadro.
- O corpo tem de virar para o jogador. O giro da seta só acerta o rumo dentro da lente.

**Golpe:** a garra chega em 0,83 a 0,90 s, a 0,65 m à frente, abaixo de 0,4 m do chão.

**Tela:** como no Glitch Man, com mais uma parte: a luz `clarao` (um nó com esse nome, com `PointLight`). Ao apagar, esconda também esse nó. A pele é o material `borda`.
