# Dúvidas de gosto: o combate do ato 1

Só as que trazem `git revert` têm um commit só delas. O recado de separar as escolhas chegou com o resto já escrito: nas outras, digo o que mudar.

| Dúvida | O que escolhi | Para desfazer só isso |
| --- | --- | --- |
| A recepção deve estar acesa antes de se apagar? | Sim: com a energia, as luzes de lá ficam firmes até a saída trancar. Antes só duas funcionavam, uma com defeito, e quase não havia o que se apagar. | `git revert 5af8b0a` |
| Quanto o monstro corre no começo? | 3,8 m/s, como no roteiro. O jogo de hoje usa 4,2. Fica mais fácil no começo e só chega a 4,2 no primeiro pendrive. | `chase_speed` em `GROWTH`, em `rust/src/rules/tuning.rs` |
| Quando a forma 2 entra? | No corte da cena do caminho, com o texto lido e as portas já soltas. Eram 8 s fixos depois do pendrive; agora espera as portas. | `take_second_form` em `rust/src/world/scenes.rs` |
| Como soa a forma 2? | Casco de dois estalos secos no lugar do passo; o mesmo guincho com quase uma oitava a menos, mais longo. Ninguém ouviu. | `his_steps` e `his_screech` em `rust/src/world/crescer.rs` |
| Como é o som de arrombar? | Um baque de corpo na madeira e a folha que cai, feitos pelo gerador do jogo. | `door_rammed` e `door_falls` em `rust/sounds/generate.py` |
| A caixa vermelha de arma do corredor fica? | Fica, fechada, porque está na planta aprovada. A arma agora está na Vigilância. | A linha "caixa da arma" em `rust/src/world/furniture/rooms.rs` |
| O Data Daemon anda enquanto aponta? | Não: para, e só anda até onde viu quem joga pela última vez. Assim quem corre o deixa para trás. | `tick_daemon` em `rust/src/world/daemons.rs` |
| Entre os móveis, o Glitch Man parado e de tela apagada some no escuro? | Sim. O dono já decidiu: quase invisível, de propósito. | A luz da sala, ou `Still` em `is_lit`, em `rust/src/world/cloths.rs` |
| Como o Glitch Man avisa o golpe? | A tela clareia de uma vez e fica assim até o fim do golpe, com um chiado que sobe. Não muda de imagem. | `SCREEN_GAIN` e `FLOOD` em `bevy/src/personagens.rs`; `S_SCREEN_RISES` no som |
| Quanto o vermelho do dano espera no golpe dele? | 0,2 s, para a garra se ver. | `RED_WAITS` em `rust/src/world/strike.rs` |
| Quanto tempo a seta do Data Daemon leva para travar? | 1,5 s, decisão do coordenador. | `git revert 91a2c1f` |
| Fugindo, a câmera deve ficar no plano da sala? | Sim, até perder quem joga por 0,4 s. Nos trechos abertos ela continua indo para trás dele quando o monstro chega perto. | `git revert bc47749` |
| A escada vista de um ponto só, do alto do patamar? | Sim. A parede entre os lances aparece no meio do quadro. | `git revert b86f58d` |
| No corte, ele de três quartos? | Sim: de frente, o casulo parecia uma tampa. | `THREE_QUARTERS` em `rust/src/world/scenes.rs` |
| A luz do corte mais forte, no peito e na cabeça? | Sim. Mostra a forma 2, e clareia também o teto. | `git revert 2c42c14` |
| Para que lado o Glitch Man cai? | 1,6 m para o lado, para quem joga não o tapar. | `FALLS_ASIDE` em `rust/src/world/cloths.rs` |
| Mirar tira o revólver da mochila sozinho? | Sim, e o que estava na mão volta para a vaga. Ninguém procura a arma com o monstro em cima. | `wants_to_aim` em `rust/src/world/player.rs` |
| Os cartuchos ocupam vaga? | Só antes de se achar o revólver. Depois vão com ele. | `Office::fits` em `rust/src/world/pack.rs` |
| O Glitch Man abre portas? | Sim, devagar e com barulho. O pequeno, nunca. | `opens_in` em `cloth_tunings`, em `tuning.rs` (0 = nunca) |
| Em que mão vai o que se carrega com a lanterna acesa? | Na esquerda, porque a direita segura a luz. | `in_left` em `bevy/src/vitrine.rs` |
| A visita por barulho dura até 1 min 30 s? | Só se ele acha alguém. Se olha e não vê ninguém, já vai embora. | `found_nobody` em `rust/src/rules/ondas.rs` |
| Pego e de volta ao ponto de controle, ele está no andar? | Não: volta em trégua, e nem um momento marcado o traz nos primeiros 20 s. | `hold_seconds` em `WaveTuning` |
| Uma porta que quem joga fechou aparece aberta? | Sim, uma por trégua, longe e fora da vista, sem som. | `tick_opened_door` em `rust/src/world/visitas.rs` |
| No corte do primeiro pendrive ele aparece mesmo se não estava no andar? | Sim: sem ele não haveria corte. | `stand_by_the_machine` em `rust/src/world/visitas.rs` |
| Mirando com a lanterna acesa, a arma quase some atrás da mão. Pode? | Por ora, sim. Antes o punho estourava em branco. | `AIM_CLEAR` em `bevy/src/luzes.rs` |
| A sombra dele nas salas 22 e 23 é maior do que ele? | Sim, 1,7 vez: uma sombra cresce com a distância. Na 22 ela cai na parede clara da porta, e não em frente ao vidro, onde não se lia. | `CAST_SCALE` e `CAST` em `rust/src/world/vislumbre.rs` |
| Qual revólver? | O do serviço de modelos, pedido pelo dono. | `gun`, em `rust/src/world/arms.rs`: `revolver_atlas` volta a `revolver` |
