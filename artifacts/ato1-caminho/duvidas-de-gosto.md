# Dúvidas de gosto: ato 1, o caminho

O pedido era um commit separado por escolha. As três partes já estavam escritas juntas quando ele chegou, então estas escolhas **não** saem com um `git revert`: cada uma diz onde se muda.

| Dúvida | O que escolhi | Commit | Onde se muda |
| --- | --- | --- | --- |
| Quem fecha a porta da barra: um `E`, ou o personagem sozinho? | Sozinho, ao passar dela (1,8 s sem controle). Assim não é preciso avisar tecla nenhuma, e ninguém desce sem fechar. | `d46b827` | `tick_barred_door`, em `world/descent.rs` |
| Ritmo das pancadas | A primeira a 2,7 s; depois 2,0, 2,8, 4,0, 5,6, 7,6 e 10 s, cada uma mais fraca | `d46b827` | `BLOW_GAPS` |
| Pressa na escada | Não se corre, e o passo cai a 70% | `d46b827` | `STAIR_PACE` |
| Câmeras da descida | Uma parada por trecho, que só gira | `d46b827` | `descent_shot` |
| O pano do mercado | Levanta aos trancos em 3,6 s e fica 2,2 s de pé. Forma lisa, com algo pequeno demais no lugar da cabeça | `d46b827` | `Mesh::cloth`, `CLOTH_*` |
| Cartaz do uniforme | Só desenho, sem letreiro: um teste proíbe texto no cenário | `d46b827` | `uniform_poster` |
| O corte para o monstro | Ele é virado para a lente e a cena tem luz própria, para o corpo se ver inteiro | `d46b827` | `shot_of_him`, em `world/scenes.rs` |
| Recepção que apaga | 1,4 s depois da trava, uma fileira a cada 0,9 s; não volta a acender | `d46b827` | `BEFORE_ROWS`, `ROW_SECONDS` |
| Linha da tela de título | "Sexta, 21:47. O Koeche Retail parou." | `d46b827` | `gfx/screens.rs` |
| Segunda fala do jogo | "O sistema parou. Eu conserto e vou embora." Ficou murmurada: a gravação antiga falava em rollback e saiu | `d46b827` | `roteiro.json` |
| Tempo do segundo enigma | Quem procura leva uns 30 s, e o roteiro sugere de 1 a 2 min. O robô sabe o que procura; gente deve levar mais | `aaa321f` | `MachineTuning`, em `tuning.rs` |
