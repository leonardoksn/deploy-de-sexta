# Nota para quem ligar as criaturas ao jogo

Os segundos são os do arquivo, medidos no GLB (30 quadros por segundo; o primeiro quadro está em 0,03 s). As criaturas olham para -Z, em metros, com os pés na origem.

## Glitch Man: `bevy/modelos/glitch.glb`

| Animação | Duração | O que acontece |
| --- | --- | --- |
| `parado` | 4,03 s, repete | Respira e balança. Hoje o jogo congela `parado` no primeiro quadro. |
| `andando` | 1,63 s, repete | Dois passos, 2 m por volta. |
| `erguendo` | 0,93 s, uma vez | O aviso. A garra sobe e fica aberta na frente do monitor aceso (de 0,33 a 0,70 s), e os monitores dos lados viram para quem está à frente. A última pose é a de segurar. |
| `golpeando` | 1,30 s, uma vez | Começa na última pose de `erguendo`. A garra chega em **0,13 s**, fica à frente até 0,70 s e volta. |
| `ferido` | 0,97 s, uma vez | Tranco para trás entre 0,13 s e 0,27 s. |
| `caindo` | 1,83 s, uma vez | Cai no lugar, dobrado sobre os joelhos, com as garras para trás. Fica na última pose. |

**Mudou depois do primeiro filme.** O aviso saiu de `golpeando`: a garra chega em 0,13 s, e não mais em 0,90 s. No `clip_of_act` de `leonardoksn/ato1-combate`, para o Glitch Man:

- `Raises`: `erguendo`, no segundo `(aviso - 0,13) * part`, até a última pose. Nos últimos 0,13 s do aviso, `golpeando` de 0 a 0,13 s.
- `Strikes`: `golpeando`, de 0,13 s até o fim.
- O Data Daemon pequeno não mudou: nele o aviso continua dentro de `golpeando`, com a garra chegando em 0,90 s. `LANDS` precisa ser um valor para cada corpo.

**Alcance do golpe**, da origem dele até a ponta da garra: 1,8 m à frente ao chegar, a 1,0 a 1,5 m do chão (o peito do jogador), quase no eixo do corpo. Depois ela recua para 1,5 m e desce a 0,5 m. A malha não anda sozinha.

**Tamanho:** 2,5 m de altura parado e com o braço erguido, 2,3 a 2,4 m andando. Em pé, tem 1,6 m de uma garra à outra. O vão das portas não foi conferido.

**Tela:** quatro materiais.

- `corpo`: a pele.
- `tela`: os vidros acesos, as fendas atrás do monitor e os pedaços de luz dos ombros e dos braços. Tudo isso apaga junto.
- `borda`: o contorno do monitor, no verso e no alto, e os blocos escuros das costas. **Não apaga com a tela**: é por ele que se acha o corpo caído. O jogo já tira a névoa desse material. Para um Glitch Man desligado, em pé, passar por entulho, esconda `borda` também; o corpo por baixo é inteiro.
- `tela_apagada`: os mesmos vidros, sem luz, um pouco atrás.

Para apagar, ponha `Visibility::Hidden` nas malhas cujo `GltfMaterialName` é `tela`; para acender, `Visibility::Inherited`. O `tela_apagada` pode ficar sempre visível. Nada pisca: troque uma vez, sem alternar. `find_player`, em `personagens.rs`, já tira a névoa de `tela`. Nas fotos, `DEPLOY_SEM_PARTE=tela` apaga.

**Ossos úteis:** `cabeca` (vira o monitor), `lado_d` e `lado_e` (os monitores dos lados), `mao_d` e `ponta_d` (a garra do golpe), `solto_0` a `solto_4` (blocos soltos).

**Limite conhecido:** ao cair, partes baixas ficam até 17 cm dentro do chão, também na pose final.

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
