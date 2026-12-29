# Áudios do jogo

Os sons trocados estão em `assets/sounds_novos/`, gerados por `python3 tools/audios_novos.py <pasta audios>` (corte, emenda dos loops e nível próximo do som anterior). Os arquivos originais dessa pasta não estão no repositório.

Para voltar um som ao antigo, mova o nome dele, em `rust/src/world/sounds.rs` (`sound_file`), da lista `assets/sounds_novos` para a lista `assets/sounds` ou `rust/sounds`. Os antigos também servem de referência de volume para os scripts.

**Antes de publicar:**

- Trocar tudo o que está como **nenhuma** (sem origem, extraído de jogo) ou **não verificável**: não há licença para distribuir.
- Os **CC BY** exigem crédito ao autor (está em `CREDITS.md`).
- As licenças foram lidas nas páginas do freesound em 26/12/2026.

Ninguém ouviu as escolhas: a última coluna diz no que cada uma se baseou. Todas pedem confirmação de ouvido.

## Trocados

| Som | No jogo | Arquivo de origem (em `audios/`) | Origem | Licença | Escolhido por |
| --- | --- | --- | --- | --- | --- |
| `ambient` | Fundo do andar (loop) | `ambiente/Ambience Scary 320568__doty21__scary-ambience.wav` | [doty21](https://freesound.org/s/320568/) | CC0 | nome e espectro |
| `chase_loop` | Música de perseguição (loop) | `musica/chase theme 5.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `phone_static` | Celular chiando com o vilão por perto (loop) | `ambiente/Tv Static 116395__funnyman374__tv-static.wav` | [DiArchangeli](https://freesound.org/s/116395/) (o nome do arquivo guarda o antigo) | CC0 | nome e espectro |
| `server_hum` | Sala dos servidores (loop) | `ambiente/Boiler Room Machinery 496221__subtletransmissions__machinery-whine.wav` | [subtletransmissions](https://freesound.org/s/496221/) | CC BY 3.0 | nome e espectro |
| `lamp_hum` | Zumbido das lâmpadas e da máquina de venda (loop) | `ambiente/VHS Hum 166178__jacobzeier__vhs-hum.wav` | [jacobzeier](https://freesound.org/s/166178/) | CC0 | nome e espectro |
| `sting_spotted` | Ele te viu | `musica/Jumpscare 380785__sapisvr__fuzzy-jumpscare.wav` | [sapisvr](https://freesound.org/s/380785/) | **não verificável** (som apagado do freesound) | nome e forma de onda |
| `sting_caught` | Captura | `musica/Death Music 108619__nikolino__goodsound.wav` | [nikolino](https://freesound.org/s/108619/) | CC BY 3.0 | nome e forma de onda |
| `save_room` | Música das salas seguras | `musica/Save Room 263479__orangefreesounds__dreamy-melodic-synth-loop.wav` | [orangefreesounds](https://freesound.org/s/263479/) | CC BY 3.0 | nome apenas |
| `victory` | Vitória | `musica/Save Room 263479__orangefreesounds__dreamy-melodic-synth-loop.wav` | [orangefreesounds](https://freesound.org/s/263479/) | CC BY 3.0 | nome apenas |
| `hurt_gasp` | Jogador agarrado (o instante do dano) | `sfx/gritos_e_vozes_de_efeito/Gasp Male 140585__thecluegeek__pain-gasp.wav` | [thecluegeek](https://freesound.org/s/140585/) | **não verificável** (som apagado do freesound) | nome, duração e espectro |
| `hurt_breath_1` | Jogador ferido: respiração 1 | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `hurt_breath_2` | Jogador ferido: respiração 2 | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `hurt_breath_3` | Jogador ferido: respiração 3 | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `fire_gasp` | Jogador entrando no fogo | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `lamp_flicker` | Lâmpada falhando | `sfx/objetos_e_interface/Light Failing 2 143915__scotchio__flickeringlight.wav` | [scotchio](https://freesound.org/s/143915/) | CC0 | nome e forma de onda |
| `step_player_1` | Passo do jogador 1 | `sfx/passos_e_movimento/IndoorMan_B_2.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `step_player_2` | Passo do jogador 2 | `sfx/passos_e_movimento/IndoorMan_B_3.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `step_player_3` | Passo do jogador 3 | `sfx/passos_e_movimento/Footstep01.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `step_manager_1` | Passo do vilão 1 | `sfx/passos_e_movimento/Simple_Slow_B_Indoor_1 low pass.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e espectro |
| `step_manager_2` | Passo do vilão 2 | `sfx/passos_e_movimento/Simple_Slow_B_Indoor_2 low pass.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e espectro |
| `step_manager_3` | Passo do vilão 3 | `sfx/passos_e_movimento/Footstep02.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e espectro |
| `door_open` | Porta abrindo | `sfx/portas_e_moveis/Door Open 431117__inspectorj__door-front-opening-a.wav` | [inspectorj](https://freesound.org/s/431117/) | CC BY 4.0 | nome e duração |
| `door_close` | Porta fechando | `sfx/portas_e_moveis/Door Close 431118__inspectorj__door-front-closing-a.wav` | [inspectorj](https://freesound.org/s/431118/) | CC BY 4.0 | nome e duração |
| `door_locked` | Porta trancada | `sfx/portas_e_moveis/Door Locked Jiggle 104531__skyumori__door-locked-03.wav` | [skyumori](https://freesound.org/s/104531/) | CC0 | nome e forma de onda |
| `door_held` | Porta batida e segurada | `sfx/portas_e_moveis/Door Slam 361167__funwithsound__door-slam (1).wav` | [funwithsound](https://freesound.org/s/361167/) | CC BY 4.0 | nome e duração |
| `locker` | Armário / esconderijo | `sfx/portas_e_moveis/Stall Close 455956__imagery2__light-metal-door-closing-and-locking.wav` | [imagery2](https://freesound.org/s/455956/) | CC0 | nome e forma de onda |
| `exit_open` | Saída destrancando | `sfx/portas_e_moveis/Unlock Lock 491111__brickhario__door-unlock-brickhario.wav` | [brickhario](https://freesound.org/s/491111/) | CC0 | nome e forma de onda |
| `key` | Chave na porta | `sfx/portas_e_moveis/Unlock Door (edit) 249935__hintringer__unlock-and-lock-a-door-with-keys.wav` | [hintringer](https://freesound.org/s/249935/) | CC0 | nome e duração |
| `flashlight` | Lanterna e teclas do celular | `sfx/objetos_e_interface/Flashlight toggle 366897__marissrar__flashlight-clicking.wav` | [marissrar](https://freesound.org/s/366897/) | CC0 | nome e duração |
| `pickup` | Pegar objeto | `sfx/objetos_e_interface/Pickup 51160__rutgermuller__picking-something-up-from-a-table.wav` | [rutgermuller](https://freesound.org/s/51160/) | CC0 | nome e duração |
| `switch_off` | Disjuntor, chave e leitor | `sfx/madeira_vidro_metal/Button Metal Press 254713__greekirish__projector-button-push.wav` | [greekirish](https://freesound.org/s/254713/) | CC0 | nome e duração |
| `meeting_off` | Reunião derrubada | `sfx/madeira_vidro_metal/Switch Statium Lights 131599__modulationstation__kill-switch-large-breaker-switch.wav` | [modulationstation](https://freesound.org/s/131599/) | CC0 | nome e duração |
| `mug_break` | Caneca quebrando | `sfx/madeira_vidro_metal/Glass Break 260434__roganderrick__glass-break-medium-jar.wav` | [roganderrick](https://freesound.org/s/260434/) | CC BY 3.0 | nome e duração |
| `stapler_drop` | Grampeador caindo | `sfx/madeira_vidro_metal/Metal Drop 322477__fartbiscuit1700__metal-being-dropped-on-concrete-surface.wav` | [fartbiscuit1700](https://freesound.org/s/322477/) | CC BY 3.0 | nome apenas |
| `gun_shot` | Tiro | `sfx/armas/Pistol Shot 9mm.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `gun_hit` | Tiro acertando | `sfx/sangue_e_violencia/Hit Wall 2 346059__martingunchev__punch-a-wall.wav` | [martingunchev](https://freesound.org/s/346059/) | CC0 | nome apenas |
| `body_fall` | Corpo caindo | `sfx/sangue_e_violencia/Fall 504617__neospica__body-falling.wav` | [neospica](https://freesound.org/s/504617/) | CC0 | nome e duração |

## A voz do jogador

Antes havia um só som, `breath` (uma respiração de **cavalo**), para o ferido e para o fogo. Agora:

- No agarrão toca `hurt_gasp`; a primeira respiração de ferido espera 1,2 s.
- Ferido (meia vida ou menos), `hurt_breath_1`, `2` e `3` se revezam a cada 2,4 s, junto do coração, a -8 dB.
- Ao pisar no fogo toca `fire_gasp`.

As quatro respirações saem da mesma gravação, um pouco mais grave e mais rápida (tabela `JOGADOR` em `tools/audios_novos.py`).

Se o `hurt_gasp` tiver de sair antes de publicar, dá para fazer o grito com um trecho do próprio `Bunny Breath` (CC0): troque a linha dele em `JOGADOR` por `(RESPIRA, 10.9, 11.65, 0.9, 1.1, 5000, 0.01, 0.25, "body_fall")`.

## Ações que levam tempo (2026-12-27)

Gerados por `python3 tools/audios_acoes.py <pasta audios>`: o som que toca enquanto a ação dura (`_work`, `brew`, `spray_loop`) e o do fim (`_done`). Largar a ação corta o primeiro na hora e o segundo não toca. As licenças foram lidas nas páginas do freesound em 27/12/2026. **Ninguém ouviu**: os trechos foram escolhidos por nome, forma de onda e espectro.

| Som | No jogo | Arquivos de origem (em `audios/`) | Origem | Licença |
| --- | --- | --- | --- | --- |
| `brew` | Cafeteira passando o café (dura a ação) | `ambiente/Boiler Room Machinery 496221__subtletransmissions__machinery-whine.wav`<br>`sfx/agua/Splash 421184__inspectorj__water-pouring-a.wav`<br>`sfx/portas_e_moveis/drawer close 260218__laura222__drawer.wav`<br>`sfx/madeira_vidro_metal/Button Metal Press 254713__greekirish__projector-button-push.wav`<br>calculado no script | [subtletransmissions](https://freesound.org/s/496221/)<br>[InspectorJ](https://freesound.org/s/421184/)<br>[laura222](https://freesound.org/s/260218/)<br>[greekirish](https://freesound.org/s/254713/)<br>projeto | CC BY 3.0<br>CC BY 4.0<br>CC0<br>CC0<br>do projeto |
| `brew_done` | Cafeteira terminando: engasgo, vapor e três bipes | `sfx/madeira_vidro_metal/Button Metal Press 254713__greekirish__projector-button-push.wav`<br>calculado no script | [greekirish](https://freesound.org/s/254713/)<br>projeto | CC0<br>do projeto |
| `card_work` | Crachá no leitor | calculado no script | projeto | do projeto |
| `card_done` | Leitor aceitando e trinco | `sfx/portas_e_moveis/Unlocked 397314__designdean__double-door-lock.wav`<br>calculado no script | [designdean](https://freesound.org/s/397314/)<br>projeto | CC0<br>do projeto |
| `key_work` | Chave na fechadura | `sfx/portas_e_moveis/Key Unlock 119918__ftpalad__keys-unlocking-door.wav`<br>`sfx/objetos_e_interface/Lock jiggle 421641__julius-galla__pick-a-lock-actions.wav` | [ftpalad](https://freesound.org/s/119918/)<br>[julius_galla](https://freesound.org/s/421641/) | CC0<br>CC BY 4.0 |
| `lock_done` | Clique da fechadura | `sfx/portas_e_moveis/Unlocked 397314__designdean__double-door-lock.wav`<br>`sfx/madeira_vidro_metal/Switch Statium Lights 131599__modulationstation__kill-switch-large-breaker-switch.wav` | [designdean](https://freesound.org/s/397314/)<br>[modulationstation](https://freesound.org/s/131599/) | CC0<br>CC0 |
| `bar_work` | Erguendo a barra da porta corta-fogo | `sfx/portas_e_moveis/Metal Locker Distant 359135__theminkman__metal-object-movement.wav`<br>`sfx/portas_e_moveis/Faucet Turn 165107__abolla__squeaky-iron-door.wav` | [theminkman](https://freesound.org/s/359135/)<br>[abolla](https://freesound.org/s/165107/) | CC0<br>CC0 |
| `bar_done` | Barra solta | `sfx/portas_e_moveis/Gate Locked 516009__wesleyextreme-gamer__gate-locked.wav`<br>`sfx/armas/Crowbar Open 345675__vitawrap__crowbar-hit.wav` | [WesleyExtreme_Gamer](https://freesound.org/s/516009/)<br>[vitawrap](https://freesound.org/s/345675/) | CC0<br>CC BY 4.0 |
| `lever_work` | Alavanca do disjuntor descendo | `sfx/portas_e_moveis/Faucet Turn 165107__abolla__squeaky-iron-door.wav`<br>`sfx/portas_e_moveis/Metal Locker Distant 359135__theminkman__metal-object-movement.wav` | [abolla](https://freesound.org/s/165107/)<br>[theminkman](https://freesound.org/s/359135/) | CC0<br>CC0 |
| `lever_done` | Estalo da alavanca | `sfx/madeira_vidro_metal/Switch Statium Lights 131599__modulationstation__kill-switch-large-breaker-switch.wav`<br>calculado no script | [modulationstation](https://freesound.org/s/131599/)<br>projeto | CC0<br>do projeto |
| `fuse_work` | Fusível entrando | `sfx/objetos_e_interface/Vhs insert 320845__mrauralization__vhs-cassette-insert.wav` | [MrAuralization](https://freesound.org/s/320845/) | CC BY 4.0 |
| `fuse_done` | Fusível encaixado e corrente voltando | `sfx/madeira_vidro_metal/Button Metal Press 254713__greekirish__projector-button-push.wav`<br>calculado no script | [greekirish](https://freesound.org/s/254713/)<br>projeto | CC0<br>do projeto |
| `drawer_work` | Gaveta correndo | `sfx/portas_e_moveis/drawer open 260218__laura222__drawer.wav` | [laura222](https://freesound.org/s/260218/) | CC0 |
| `drawer_done` | Gaveta no fim do curso | `sfx/portas_e_moveis/drawer open 260218__laura222__drawer.wav` | [laura222](https://freesound.org/s/260218/) | CC0 |
| `pry_work` | Pé de cabra: três trancos | `sfx/armas/Crowbar pry 438345__craigsmith__g26-26-crowbar-prying-squeaky-wood (1).wav`<br>`sfx/portas_e_moveis/Metal Locker Distant 359135__theminkman__metal-object-movement.wav` | [craigsmith](https://freesound.org/s/438345/)<br>[theminkman](https://freesound.org/s/359135/) | CC0<br>CC0 |
| `pry_done` | Porta do armário cedendo | `sfx/armas/Crowbar Open 345675__vitawrap__crowbar-hit.wav`<br>`sfx/portas_e_moveis/Metal Locker Distant 359135__theminkman__metal-object-movement.wav` | [vitawrap](https://freesound.org/s/345675/)<br>[theminkman](https://freesound.org/s/359135/) | CC BY 4.0<br>CC0 |
| `search_work` | Revistando o corpo | `sfx/passos_e_movimento/Change Clothes 263039__tee-hee-tummy-tums__zipper.wav`<br>calculado no script | [Tee_Hee_Tummy_Tums](https://freesound.org/s/263039/)<br>projeto | CC0<br>do projeto |
| `print_work` | Impressora puxando o papel (salvar) | `sfx/objetos_e_interface/Projector 60453__nemodaedalus__8mmprojector-start-run-stop-18fps.wav`<br>`sfx/madeira_vidro_metal/Button Metal Press 254713__greekirish__projector-button-push.wav`<br>calculado no script | [NemoDaedalus](https://freesound.org/s/60453/)<br>[greekirish](https://freesound.org/s/254713/)<br>projeto | CC BY 4.0<br>CC0<br>do projeto |
| `print_done` | Folha pronta (salvar) | `sfx/objetos_e_interface/Turn page 63318__flag2__page-turn-please-turn-over-pto-paper-turn-over.wav`<br>calculado no script | [flag2](https://freesound.org/s/63318/)<br>projeto | CC BY 4.0<br>do projeto |
| `spray_loop` | Extintor (enquanto se segura) | calculado no script | projeto | do projeto |
| `alarm_beat` | Uma batida do alarme de incêndio (as duas notas do antigo `reader_alarm`) | calculado no script | projeto | do projeto |
| `coffee_breath` | Fôlego curto: o café está acabando | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 |
| `coffee_end` | Suspiro: o café acabou | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 |
| `cough_1`, `cough_2`, `cough_3` | Tosse no calor do fogo | calculado no script | projeto | do projeto |

Não há tosse na pasta de áudios, por isso ela é sintetizada: **é a que mais precisa de ouvido**. O `reader_alarm` saiu das versões em Rust e Bevy.

`key` e `spray` saíram das versões em Rust e Bevy, no lugar deles tocam `key_work` com `lock_done` e `spray_loop`. Os arquivos ficaram.

## Falas que dizem um nome

Em `rust/sounds/voices/`, geradas por `rust/sounds/generate_voices.py` (local, sem serviço pago). Ao trocar um nome, mude o texto no script e grave só a fala.

| Arquivo | Diz | No jogo |
| --- | --- | --- |
| `player_hidden_0.wav` | o nome do jogador | toca |
| `villain_arrives_2.wav` | o nome do jogador | toca |
| `villain_roams_5.wav` | o nome do jogador | toca |
| `villain_spots_0.wav` | o nome do jogador | toca |
| `villain_notes_0.wav` | o nome do jogador | toca |

As falas do jogador com gravação são as dos momentos `start`, `dark`, `afraid`, `hidden`, `escaped`, `understands`, `lacks`, `exit` e `rollback`. As outras (o que ele diz ao ler, diante das portas e nas salas revistadas) são murmuradas, com a legenda.

Os prefixos `player_` e `villain_` são nomes internos das vozes do jogador e do vilão. Para regravar uma, de `rust/` (usa o Maya1 de `~/.cache/maya1`, docker e a placa de vídeo):

```sh
uv run -p 3.12 --with numpy --with onnxruntime sounds/generate_voices.py player_afraid_1
```

## Mantidos

Todos gerados pelos scripts do repositório.

| Som | No jogo | Motivo |
| --- | --- | --- |
| `elevator` | Elevador (sem uso: a porta não abre) | não há som de elevador no material |
| `heartbeat` | Coração | não há batimento no material |
| `phone_notify` | Mensagem no celular | não há toque de notificação |
| `phone_vibrate` | Celular vibrando | não há vibração |
| `phone_call` | Ligação (sem uso hoje no código) | o material só tem discagem |
| `reader_denied` | Leitor recusando | não há bipe |
| `rollback_done` | Painel religado | os bipes de vitória do material destoam |
| `typing` | Digitação do rollback, no notebook e no servidor antigo | só há som de lápis |
| `panel_key` | Tecla do ponto e do telão | não há tecla de borracha |
| `panel_lever` | Alavanca do quadro geral | não há alavanca |
| `panel_plug`, `panel_unplug` | Cabo de rede que entra e que sai | não há conector |
| `panel_right`, `panel_wrong` | Painel que aceita e que recusa | não há bipe |
| `fire` | Fogo (sem uso: não há mais fogo) | não há fogo |
| `network_back` | A rede volta e os racks aceleram | os racks do material têm um zumbido só |
| `power_back` | A energia volta no quadro geral | precisa do contator e das lâmpadas juntos |
| `racks_fall` | Os racks param: rollback confirmado, e o fim do monstro | é o avesso do `network_back` |
| `gulp` | Gole de café | não há gole |
| `murmur_0a`, `0b`, `0c` | Resmungos do vilão | pedido: manter em português |
| `murmur_1a`, `1b`, `1c` | Resmungos do jogador | pedido: manter em português |

O jogo não tem música de esconderijo; `musica/Hiding Theme 9695__suonho__suonho-scaryscape-01.wav` não foi usado, porque pediria um som novo no código.
