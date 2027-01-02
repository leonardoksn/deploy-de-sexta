# Sessões anteriores

Registro do que cada sessão antiga de agente produziu em cada worktree filho da integração `terceira-pessoa`, feito em 2026-12-31. Serve para uma sessão nova, sem o contexto das antigas, retomar o trabalho: leia a seção do seu filho antes de mexer em qualquer coisa. As fontes são os relatos dos workers na caixa do coordenador (as 200 mensagens mais recentes) e o git de cada filho; onde não há relato, a seção diz "sem relato na caixa" e traz só o git.

Como ler os números: "à frente" são os commits do filho que não estão em `terceira-pessoa`; "atrás" são os commits de `terceira-pessoa` que o filho não tem. À frente 0 quer dizer que tudo já está na integração. Na data deste registro, `terceira-pessoa` está em `b1d4ee6`, 231 commits à frente da `main`. Nenhum worker relatou push.

Todos os caminhos `artifacts/...` são relativos ao worktree do filho, em `~/orca/workspaces/deploy-de-sexta/<pasta>/`, salvo quando o texto diz outra coisa.

## Índice

| Filho | Branch | Já integrado? | Pendência |
| --- | --- | --- | --- |
| `agarrao-par` | `leonardoksn/agarrao-par` | sim | Sem relato na caixa; nada à frente. |
| `akita` | `leonardoksn/akita` | sim | Ninguém ouviu a fala regravada. |
| `armarios` | `leonardoksn/armarios` | sim | O robô ainda não fecha a folha aberta no passo do crachá; queda de 66 para 62 vitórias sem causa investigada. |
| `ato1-combate` | `leonardoksn/ato1-combate` | sim | O vislumbre e a faixa molhada vieram depois pelo `lote2` (`654b31a`); ninguém jogou nem ouviu os sons. |
| `ato2-mercado` | `leonardoksn/ato2-mercado` | sim | Confirmar a porta x 18 z 57 sem leitor; ninguém jogou com teclado e mouse; medição de quadros sem valer. |
| `celular` | `leonardoksn/celular` | sim | Ninguém jogou com mouse de verdade. |
| `criaturas-digitais` | `leonardoksn/arma` | sim | O branch `leonardoksn/pe-de-cabra-ligado` (`8957303`) ficou fora; retoques do Glitch Man só conferidos em fotos. |
| `desempenho` | `leonardoksn/desempenho` | parcial | 12 commits à frente; a série de medição parou em 2 de 14 noites. |
| `docs` | `leonardoksn/docs` | sim | Sem relato na caixa; nada à frente. |
| `escada` | `leonardoksn/escada` | sim | Decisão do dono sobre a garra nos degraus. |
| `filme` | `leonardoksn/filme` | não | 25 commits à frente (modo filme); quatro defeitos de imagem listados no relato. |
| `filme-glitch` | `leonardoksn/filme-glitch` | não | 31 commits à frente; só os testes rápidos rodaram. |
| `gestos` | `leonardoksn/gestos` | sim | Ninguém viu o gesto ao vivo. |
| `golpe` | `leonardoksn/golpe` | sim | Ninguém jogou nem ouviu os sons. |
| `inventario` | `leonardoksn/inventario` | sim | Ninguém jogou à mão. |
| `limpeza` | `leonardoksn/limpeza` | sim | Sem relato na caixa; nada à frente. |
| `lore` | `leonardoksn/lore` | não | 36 commits só de documentos fora da integração; o ato 3 está em aberto com o dono. |
| `lote2` | `leonardoksn/ato1-caminho` | sim | Ninguém jogou. |
| `mapa-impl` | `mapa-impl` | sim | Sem relato na caixa; nada à frente. |
| `monstro` | `leonardoksn/arma-atlas` | sim | O dono escolhe entre o revólver de código e o do serviço; os conceitos de demônio e de criaturas ficaram em branches fora da integração. |
| `partida` | `leonardoksn/partida` | sim | Ninguém jogou, ouviu os sons nem viu o final B em movimento. |
| `search` | `leonardoksn/search` | sim | Sem relato na caixa; nada à frente. |
| `so-bevy` | `leonardoksn/so-bevy` | sim | Ninguém abriu a janela de verdade. |
| `testes-rapidos` | `leonardoksn/testes-rapidos` | sim | Sem relato na caixa; nada à frente. |
| `visual` | `leonardoksn/visual` | sim | Ninguém jogou nem ouviu os sons; repetir a medida de ritmo com a máquina livre. |

## agarrao-par

- **Pedido e entrega:** sem relato na caixa. Pelo git, a ponta é `5d415e2` (2026-12-26), "agarrão em par com seis variações, pela frente e por trás", sobre `c932eee` e `ca5f3c6` (mapa v2).
- **Estado:** à frente 0, atrás 466, 0 arquivos sujos. A ponta é a mesma do filho `mapa-impl`.
- **Aviso:** relatos posteriores (`golpe`) dizem que o monstro passou a golpear em vez de agarrar. Este worktree é anterior a isso.

## akita

- **Pedido:** trocar o vilão e renomear modelos e identificadores por papel.
- **Entrega:** o worker parou no meio ("Blocked"): o dono disse no terminal que não queria mais o Akita como vilão. Depois entregou o Plantonista como vilão, os modelos com nome por papel e os nomes em `names.cfg`, em 3 commits. Etapa 2: renomeação por papel em `ab216a8` (com o teste `roles_tests`) e a fala `player_afraid_3.wav` regravada em `2586c61`. Relato: `artifacts/akita/relato.md`; plano: `artifacts/akita/plano-renomear.md`.
- **Testes relatados:** `./test.sh --tudo` com 570 sobre `ab216a8`; `./test.sh` com 537 sobre `2586c61`; clippy limpo.
- **Estado:** à frente 0, atrás 240, 0 sujos.
- **Sem conferir:** ninguém ouviu o áudio regravado.
- **Aviso:** o nome da pasta não descreve mais o vilão. Relatos posteriores (`monstro`, `lore`) trocaram o vilão de novo, por um demônio de manto.

## armarios

- **Pedido:** fazer armários e gavetas do cenário abrirem e fecharem, em três rodadas.
- **Entrega:**
  - Rodada 1: 87 armários e gavetas abrem com E sem lanterna (71 gavetas de mesa, 6 arquivos, 10 armários baixos); avisos de abrir, fechar e pegar saíram da tela via `shown_prompt()`.
  - Rodada 2, `34fb981`: a mão vai ao puxador, a câmera corta para um plano próximo do armário aberto, e papel por ler ganha de gaveta, armário e planta. Sem essa prioridade o robô em terceira pessoa vencia 0 de 48; com ela, 40 de 48.
  - Rodada 3, `2ef52fc`: conserto de `near_target` para as noites paradas (sementes 4 e 15): 0 paradas em 72.
  - Relato: `artifacts/armarios/relato.md`; fotos do corte: `artifacts/armarios/plano`.
- **Estado:** à frente 0, atrás 259, 0 sujos.
- **Sem conferir:** nas 72 noites as vitórias foram de 66 para 62 (pegos de 4 para 10), sem causa investigada. O robô ainda não fecha uma folha aberta no passo do crachá (`robot.rs`, não tocado). O corte de câmera só foi visto em fotos. Na rodada 2 o resto da suíte lenta não rodou.

## ato1-combate

- **Pedido:** o combate do ato 1 (task `task_fe318062b41c`): armas, criaturas menores, monstro que cresce, câmera.
- **Entrega**, no branch `leonardoksn/ato1-combate`, com relato em `artifacts/ato1-combate/relato.md` e fotos em `artifacts/ato1-combate/fotos`:
  - Armas na mão: pé de cabra novo (`fc5e229`) e revólver ligado na mão, no armário, no chão, na mochila e no exame (`eb72e3b`, `cbd2106`). Seis câmaras, achado com quatro balas, 16 tiros ao todo. A arma ocupa uma vaga na mochila.
  - Criaturas: Glitch Man nos 6 pontos (`6b2dd89`, acertos em `ef22c33` e `eac1bd5`), Data Daemon pequeno que aponta (`8df7de3`). O Glitch Man abre porta destrancada, devagar e com barulho (`cb3ee55`); o pequeno não abre.
  - Monstro: forma 2 no corte da cena 9 (`5330bd4`), cena 9 acertada (`61024cd`, `2c42c14`, `60528f4`, `f6539e1`), ritmo em ondas (`433d8e1`), vislumbre (`24c291e`, corrigido em `fdfadf5`) e sombra nas salas 22 e 23 (`7517be5`).
  - Câmera: rumo que não vira no corte (`07d659e`), plano que fica durante a fuga (`bc47749`), escada com 2 planos em vez de 5 (`b86f58d`), câmera encurralada (`7a97287`), nenhuma ameaça troca a câmera (`f250aae`), tecla V para a câmera de ombro (`3fabe7b`).
  - Dois testes de fuga da máquina nunca terminavam e foram retirados em `75c80b7`, com o motivo.
- **Testes relatados:** suíte completa verde em `7517be5`: regras 732, partidas simuladas 38, perdido contra quem sabe 1, Bevy 101, clippy limpo. A ponta `2fb4ae2` só acrescenta relato e fotos.
- **Estado:** à frente 0, atrás 5, 0 sujos. Entrou na integração pela junção `2892ab1`.
- **Pendente ou sem conferir:**
  - O caminho precisa chamar `Office::begin_glimpse(sala)` ao pegar a chave da escada, com `Z_ROOM_2`, `3`, `4` ou `5`. Sem isso o vislumbre não aparece no jogo.
  - A faixa molhada no lugar novo não foi feita: é cenário.
  - A fuga na saída da máquina ficou sem medida direta.
  - Com as ondas ficou bem mais fácil para o robô: de 23 para 46 vitórias em 48 para quem sabe o caminho, de 19 para 43 para o perdido. Nada foi ajustado por isso.
  - Com os dois pequenos já apontando a 3 m, a fuga dá 54% a 55%, perto do piso de 55%. O atraso de 1 s não ajudou e ficou guardado no branch local `guarda-atraso-e-passos` (`8d4c7cc`, fora da integração).
  - Mirando com a lanterna acesa, a arma fica escura atrás da mão; na câmera de ombro o corpo tapa a arma na mão esquerda.
  - Ninguém jogou: o worker viu só fotos e não ouviu os sons.
- **Avisos:** executável do dono em `bevy/target/dono/deploy-de-sexta-bevy`, das 03:01, feito do `7517be5`. Para voltar ao revólver de código é uma linha, em `gun`, no `arms.rs`.

## ato2-mercado

- **Pedido:** montar o mercado do ato 2 pela planta aprovada, em etapas, e depois pôr leitor à vista nas portas que falam em leitor.
- **Entrega**, no branch `leonardoksn/ato2-mercado`, com relato em `artifacts/ato2-mercado/relato.md`:
  - Mercado vazio e andável, com portas, móveis, luz e câmeras fixas. Entra-se com `bevy/target/release/deploy-de-sexta-bevy mercado`.
  - Etapa 2 (partes A, B e C) em `1f2ca84`: o robô fecha o ato 2 em 382 s e em 240 de 240 sementes.
  - Leitores em `31f5228` (relato em `3ffd0e9`): `Plan::reader` no monitoramento (x 13 z 42,5) e na sala do rack (x 13 z 50), com os sons de porta de leitor e um teste de que toda porta que fala em leitor, crachá ou cartão tem leitor desenhado. Fotos: `artifacts/ato2-mercado/leitores.jpg`.
- **Testes relatados:** suíte completa verde no fim: núcleo 678 rápidos e 32 lentos, Bevy 92, clippy limpo.
- **Estado:** à frente 0, atrás 111, 0 sujos.
- **Pendente ou sem conferir:**
  - O pedido era leitor em três portas; a x 18 z 57 ficou sem, porque o worker achou que ela é presa por corrente e abre com o pé de cabra. Espera a confirmação do coordenador.
  - No corredor, a câmera fixa mostra o leitor do monitoramento pequeno e de perfil.
  - A medição de quadros não vale: a máquina estava com carga 87.
  - Ninguém jogou com teclado e mouse; falta ligar o fim do ato 1.
  - Dúvidas de gosto em `artifacts/ato2-mercado/duvidas-de-gosto.md`; essas escolhas não ficaram em commits separados.

## celular

- **Pedido:** refazer a tela do celular.
- **Entrega:** smartphone com interface gráfica de PS1 (tela inicial com três ícones, janelas em relevo, cursor amarelo, mouse, Esc volta, Pistas removida), em `72320bc` e `360728c`. Relato e fotos em `artifacts/celular-ps1/relato.md`.
- **Estado:** à frente 0, atrás 286, 0 sujos.
- **Sem conferir:** ninguém jogou com mouse de verdade. O worker apontou um aviso em `office.rs:431` que ainda dizia que os papéis ficam no celular; o relato não diz se alguém o trocou.
- **Aviso:** o trabalho valia também para a versão em raylib, que depois saiu do projeto (ver `so-bevy`). Relatos posteriores (`lote2`) consertaram a projeção do celular em `7142272`.

## criaturas-digitais

O worktree está na branch `leonardoksn/arma`. A mesma sessão trabalhou antes na branch `leonardoksn/criaturas-digitais`, que existe em `a9ef0fd` e também já está na integração.

- **Pedido:** modelar as criaturas digitais, depois o revólver, depois o pé de cabra.
- **Entrega:**
  - Quatro criaturas e o Data Daemon pequeno, branch `leonardoksn/criaturas-digitais`, ponta `a9ef0fd`. Acertos do Glitch Man em `7b13c34` (nota em `d17f6ba`) e retoques em `b98f62d` (nota em `3705969`). Relato: `artifacts/criaturas-digitais/relato.md`. Como ligar: `artifacts/criaturas-digitais/nota-para-o-jogo.md`. Fotos: `artifacts/criaturas-digitais/fotos/`.
  - Revólver 38 de seis câmaras, em código: modelo em `2bc64e0`, nota e fotos em `72befb8`. Nota: `artifacts/arma/nota.md`; fotos em `artifacts/arma/fotos`.
  - Pé de cabra em código (72 cm, 388 triângulos): modelo em `83d8697`, nota e fotos em `f8d5312`. Nota: `artifacts/arma/pe-de-cabra.md`; fotos em `artifacts/arma/fotos-pe`.
  - Ligação do pé de cabra ao jogo, à parte, em `8957303`, no branch local `leonardoksn/pe-de-cabra-ligado`.
- **Testes relatados:** suíte completa com 793 testes nas criaturas; `./test.sh` nos modelos das armas (90 do Bevy, 670 e 671 das regras).
- **Estado:** à frente 0, atrás 107, 0 sujos. O branch `leonardoksn/pe-de-cabra-ligado` está 1 commit à frente da integração.
- **Pendente ou sem conferir:**
  - O combate decide se esconde o material "borda" no Glitch Man desligado; sem isso o contorno aparece com a tela apagada.
  - Os retoques do Glitch Man só foram conferidos em fotos.
  - O worker não testou o pé de cabra depois de juntado ao combate.
- **Aviso:** o combate ligou o pé de cabra por conta própria (`fc5e229`, ver `ato1-combate`). Antes de aplicar o `8957303`, confira se ele ainda acrescenta algo. Juntar os branches dava um conflito pequeno em `bevy/modelos/gerador/construir.sh`.

## desempenho

- **Pedido:** medir o desempenho do jogo e reduzir travadas e memória, em várias tarefas.
- **Entrega**, com relato em `artifacts/desempenho/relato.md`:
  - Medições com o jogo aberto: CPU e placa bem, memória pesada (RAM total perto de 2 GB, memória de vídeo perto de 985 MB).
  - Robô vencendo a noite com medida: 59,9 fps com a máquina livre.
  - Travadas, sombras e interface em `58cd245` (8 commits): quadros acima de 33 ms de 21 para 2, pior quadro de 183 para 38 ms. Está na integração.
  - Conserto da faixa que piscava no corredor em `d893b12` e teste em `c6b1b4c`. O worker diz que o conserto já está na `main`; na integração há um commit com o mesmo título, `973a854`.
  - Código para medir, na ponta `0d49a79`: blocos de comando devolvidos se pedido, cópia do wgpu-hal 30.0.2 dentro do projeto, escolha das threads do Bevy, aquecimento da placa na abertura.
  - Scripts para repetir: `artifacts/desempenho/robo.sh` e `resumo.py`.
- **Estado:** à frente 12, atrás 236, 0 sujos. O `git cherry` não reconhece nenhum dos 11 commits não-merge como equivalente a algo da integração.
- **Pendente:**
  - A série de medição parou com 2 de 14 noites. O worker ficou esperando um "pode medir"; o terminal se perdeu numa reinicialização do Orca e o dispatch `ctx_7a032875f500` ficou como abandonado.
  - `MemoryHints::MemoryUsage` ficou de fora: poupa uns 220 MB, mas a única noite limpa precisa ser repetida.
  - O FPS com o dono jogando nunca foi gravado: o MangoHud não escreveu o CSV.
  - O andar inteiro carregado, a atribuição dos blocos de comando e os 5 pontos da pesquisa não começaram.
- **Aviso:** o branch parte de um ponto antigo (2026-12-27) e está 236 commits atrás. Decida com o coordenador o que ainda vale antes de juntar.

## docs

- **Pedido e entrega:** sem relato na caixa. Pelo git, a ponta é `a1cca09` (2026-12-27), "atualiza o README e cria AGENTS.md e CLAUDE.md", sobre `9eaa6bd`, "apaga as versões em Godot e em Blood".
- **Estado:** à frente 0, atrás 286, 0 sujos.

## escada

- **Pedido:** protótipo da escada e do segundo andar (etapa 1 da expansão).
- **Entrega:** o jogador e o monstro sobem e descem pela escada interna até um trecho vazio do andar de cima, com câmeras fixas próprias, som e visão que só passam pela escada, e só o andar de quem olha desenhado. Três commits, ponta `5a9b346`. Relato: `artifacts/escada/relato.md`.
- **Testes relatados:** 679 testes, incluindo os lentos; clippy limpo.
- **Estado:** à frente 0, atrás 197, 0 sujos.
- **Pendente:** o dono decidir a garra nos degraus (parar no meio do lance era seguro). Ensinar os robôs de noite inteira a trocar de andar ficou como pendência do protótipo.
- **Aviso:** a expansão posterior (ver `lote2`) fez o andar de cima inteiro, com as duas escadas. O worker parou uma vez por erro de rede e retomou.

## filme

- **Pedido:** filmar o jogo sem janela, em mp4, para o dono ver (task `task_c76f25f208a0`).
- **Entrega:** modo filme no branch `leonardoksn/filme` e vídeos em `artifacts/filme/`, com caminhos e comandos em `artifacts/filme/relato.md`:
  - `robo/` (o robô jogando, com som; o quinto é `robo/5-embaixo-da-mesa.mp4`), `criatura/`, `encontro/`;
  - `formas/` (a troca e as duas formas lado a lado, sem som);
  - `gestos/` (os gestos da forma 2);
  - `enigma/` (o disco, a máquina, a cena 9 e a descida);
  - `glitch/` (o Glitch Man em cenas curtas);
  - `cena9/` (a cena 9 dentro do jogo, com som; `cena-9.mp4` refilmada no `f6539e1`).
  - As versões anteriores ficam em subpastas `antes*`.
- **Testes relatados:** suíte completa no ramo `filme`: 97 do Bevy e 700 das regras, 0 falhas, clippy limpo.
- **Estado:** à frente 25, atrás 121, 0 sujos. Nada do modo filme está na integração. Fora de `artifacts/`, o branch difere da integração em 90 arquivos.
- **Sobrou no jogo, segundo o relato final:**
  - o rosto da forma 2 não se vê no corte da cena 9;
  - o primeiro Data Daemon surge de um quadro para o outro;
  - a cabeça dela fica cortada ao entrar na sala;
  - quem joga some no último meio segundo do `glitch/1-acorda.mp4`.
- **Sem conferir:** o worker julgou tudo por quadros parados e por medidas do som, sem ver em movimento nem ouvir.
- **Aviso:** as etapas 1 a 4 do monstro, em `monstro/`, foram filmadas antes de a decisão mudar e não valem como entrega.

## filme-glitch

- **Pedido e entrega:** sem dispatch próprio na caixa. É o segundo ramo do mesmo worker do `filme`: junta o combate ao modo filme para filmar o Glitch Man e a cena 9 dentro do jogo. Ponta `17ab765`, "junta a cena 9 acertada e os filmes dos gestos". Os vídeos ficam no worktree `filme`.
- **Testes relatados:** só os rápidos: 103 do Bevy e 710 das regras, 0 falhas, clippy limpo. As partidas simuladas não rodaram.
- **Estado:** à frente 31, atrás 50, 0 sujos.
- **Aviso:** o worker relatou um erro só do ramo dele: uma junção tirou "encarando" da lista de animações que tocam uma vez só. Disse que já estava certo no `1-acorda` e na cena 9.

## gestos

- **Pedido:** o alcance da mão do jogador na terceira pessoa.
- **Entrega:** em `4e02073`, pose calculada em código (cinemática inversa de dois ossos): pegar do chão, da mesa, do alto, dos lados e de trás; abrir e fechar porta andando, correndo e trancada. `Office::reach_for(ponto)` ficou pronto para os armários. Relato: `artifacts/gestos/relato.md`.
- **Estado:** à frente 0, atrás 286, 0 sujos.
- **Sem conferir:** a suíte lenta dos robôs em terceira pessoa não rodou com o atraso novo (0,26 a 0,42 s até a mão fechar no item). O gesto só foi visto em fotos. A regra de barulho da porta não distinguia correr de andar, e não foi mexida.

## golpe

- **Pedido:** trocar o agarrão pelo golpe e, depois, ligar o corpo novo do demônio.
- **Entrega:**
  - `0ad943f` e `06e442c`: o monstro avisa e golpeia em vez de agarrar, é mudo e não tranca portas.
  - `4072444`: garra com passo à frente, estocada na porta, curativos no lugar do café, posturas ligadas às animações do demônio e derrota de 2,9 s sem controle.
  - Relato: `artifacts/golpe/relato.md`.
- **Testes relatados:** `./test.sh --tudo` com 672 testes, clippy limpo. Fuga medida: foge 61%, só corre 61%, recua 70% (na borda do limite).
- **Estado:** à frente 0, atrás 215, 0 sujos.
- **Sem conferir:** ninguém jogou nem ouviu os sons. Na tela da derrota o rosto saía do quadro de muito perto, e o peito estourava com a lanterna.

## inventario

- **Pedido:** inventário e tela de exame, depois consertos da 0.12.0.
- **Entrega:**
  - Inventário de três fileiras (mochila, bolsos, papéis e pistas) com ficha e exame que gira, em `954bfa3`.
  - Junção com a integração em `5abf567`.
  - Consertos em `7ccb83d`: a figura que piscava (61 de 182 quadros saíam sem ela; agora 0), giro com o mouse, sons de giro removidos, botões do celular.
  - `39fa12e`: exame só com o item na tela e conserto do arrasto que não girava (o clique sumia entre quadros; 693 de 945 arrastos falhavam, agora 0).
  - Relato: `artifacts/inventario/relato.md`; fotos em `artifacts/inventario/exame-limpo` e `artifacts/inventario/juncao`.
- **Estado:** à frente 0, atrás 235, 0 sujos.
- **Sem conferir:** ninguém jogou à mão. Decisões que o worker pediu para o dono confirmar: E na mochila examina e Espaço põe na mão; a fileira "Nos bolsos". A tela do baú manteve a lista de teclas.

## limpeza

- **Pedido e entrega:** sem relato na caixa. Pelo git: `8d88a09` apaga o rascunho superado de interações, `135b2df` relata a limpeza do código parado e `f0fa0d1` (2026-12-30) anota as decisões sobre portas e rascunho. Há um relato em arquivo: `artifacts/limpeza/relato.md`.
- **Estado:** à frente 0, atrás 124, 0 sujos. Os workers do caminho e do combate dizem ter juntado o `f0fa0d1`.

## lore

- **Pedido:** a história do jogo: propostas, roteiro e respostas do dono, em várias tarefas. Só papel; nenhum arquivo do jogo mudou.
- **Entrega**, tudo em `artifacts/lore/` no branch `leonardoksn/lore`:
  - `roteiro.md` é o documento que vale. Substitui `tres-atos.md` e `enigma-cifra.md` e prevalece sobre `proposta.md` e `expansao.md` onde divergirem.
  - Atos 1 e 2 liberados para implementar em `e0b59ab`: três pendrives como chave, enigma do disco de backup, 8 criaturas menores no ato 1, monstro que cresce, um final só; no ato 2, três ordens pelo celular, cinco sequências de portas, 14 criaturas e a guardiã.
  - Depois: duas formas do monstro (`b5c2218`), as criaturas de computador nas cenas (`403ceef`), aprovações de 30/12 (`e12d3dc`), o pequeno que aponta (`b2b16ce`), os passos no segundo pedaço, aprovados pelo dono (`a71070b`).
  - Ato 1 como investigação: proposta em `de7a669` (`investigacao.md`, marcada como aprovada) e levada ao roteiro em `94500dd`, na seção "A investigação", que prevalece sobre as cenas.
  - Apoio em `artifacts/lore/roteiro/`: `mercado.png`, `trancas.png`, `mercado.py`, `roteiro.py`, `tela.png`, `celular.png`.
  - Documentos mais antigos: `proposta.md`, `expansao.md`, `origem.md`, `conceitos.md`, `enigma-rollback.md`.
- **Estado:** à frente 36, atrás 231, 0 sujos. Os 36 commits mexem só em `artifacts/lore`, e essa pasta não existe na integração.
- **Pendente:**
  - O ato 3 ficou com este agente e com o dono, em paralelo. Quem escreveu o programa continua em aberto: não ponha nome, rosto nem motivo no jogo.
  - Todo número marcado com (p) é proposta: nada foi medido no jogo.
  - Na investigação, as coordenadas dos pontos são (p), e os tempos e a fração em cena não foram medidos.
- **Avisos:**
  - De outro worktree, leia com `git show leonardoksn/lore:artifacts/lore/roteiro.md`.
  - O worker leu o código neste worktree, que está atrás da integração: confira os valores atuais antes de usá-los.
  - `rascunho-criaturas.md` (`c66d0ae`) foi escrito antes da reescrita das cenas; a seção do pano e os itens 5 a 7 do roteiro daquela época estão superados.

## lote2

**Encerrado em 2026-12-31. A investigação do ato 1 está inteira e na integração (junção `8abd050`).**

- **Estado:** branch `leonardoksn/ato1-caminho`, ponta `d6a2e58`, toda dentro de `terceira-pessoa`; worktree limpo, sem push. A sessão antiga foi encerrada.
- **Histórico da pasta:** a mesma sessão trabalhou em três branches aqui.
  - `leonardoksn/lote2` (ponta `d7251f3`, na integração): lote 2 (monstro, defesas, garra e celular consertados), o retorno do lote 2 e o enigma do rollback trocado. Relato: `artifacts/lote2/relato.md`. O efeito dos cabos foi cancelado pelo dono antes de qualquer arquivo mudar.
  - `leonardoksn/expansao` (ponta `d20eeab`, na integração): o andar de cima inteiro, com as duas escadas e o monstro trocando de andar. Relato: `artifacts/expansao/relato.md`.
  - `leonardoksn/ato1-caminho`: o caminho do ato 1 e a investigação.
- **Entregue na investigação** (relato em `artifacts/ato1-caminho/relato.md`, dúvidas em `artifacts/ato1-caminho/duvidas-de-gosto.md`):
  - `257e5cb`: seis cenas de exame (26 pontos) e a chegada às 22:40. `79355ba`: peitoril nas janelas e luz na porta do estoque.
  - `fb91629`: caderno na bolsa; a planta não aponta mais o destino.
  - Os quatro enigmas refeitos para se deduzir: rede (`f299e42`), energia (`3eb6b57`), crachá (`b12c7de`), disco (`84d769d`).
  - `5078be3`: junção com o combate. `654b31a`: vislumbre com a chave, faixa molhada e as quatro linhas do caderno.
  - `48fbf67`: quem empaca 4 min relê uma linha do caderno.
  - `b8d8861`: prazo em todos os laços do robô (`rust/src/world/robot.rs`); havia laço sem fim em "andar até lá". `bd9b184`: o robô fecha o ato pela investigação.
- **Verificação relatada:** suíte completa em `bd9b184`: Bevy 101, núcleo 792, nenhuma falha, clippy limpo. Em 48 noites: quem sabe, com o monstro, 46; perdido com o monstro, 47; perdido sem ele, 48. Depois da junção na integração, rodaram só os testes rápidos (753 do núcleo, verdes).
- **Pendente, à espera do dono:**
  - **Equilíbrio do combate, decidido pelo dono em 2026-12-31:** a Casa de máquinas fica trancada e sem esconderijo novo por perto. O andar de cima não tem nenhum esconderijo; ela é o prêmio de quem a abre com o pé de cabra.
  - **História, decidido pelo dono em 2026-12-31:** a fala "Aceitou o crachá. E fechou de novo." foi apagada do roteiro; a etapa Saída ficou sem linha própria de quem empaca.
  - Textos escritos pelo worker, para a história conferir: listados no relato.
  - Ninguém jogou: o robô não diz se quem não programa entende os enigmas. Ninguém ouviu os sons novos.
- **Avisos:**
  - Executável para o dono: `bevy/target/dono-investigacao/deploy-de-sexta-bevy`, no worktree `lote2`.
  - A semente do robô do Bevy passou de 20 para 8 (com as ondas, a 20 é derrota).
  - Testar em jogo novo: num salvo o relógio também muda.

## mapa-impl

- **Pedido e entrega:** sem relato na caixa. A lista de workers mostra dois dispatches concluídos neste filho (`ctx_7feb489271b9` e `ctx_a2ead5700e41`), mas as mensagens deles não estão entre as 200 lidas. Pelo git, a ponta é `5d415e2`, a mesma do `agarrao-par`; os commits `ca5f3c6` e `c932eee` seguem o desenho v2 do mapa.
- **Estado:** branch `mapa-impl` (sem o prefixo `leonardoksn/`), à frente 0, atrás 466, 0 sujos.

## monstro

O worktree está na branch `leonardoksn/arma-atlas`. Três terminais trabalharam aqui, em vários branches.

- **Pedido:** o corpo do vilão, do primeiro conceito ao demônio atual; depois as criaturas, a forma 2 e o revólver pelo serviço de modelos.
- **Entrega, em ordem:**
  - Fase 0 (corpo suspenso por cabos), seis corpos para o dono escolher e o monstro de lâminas: etapas superadas. Relatos: `artifacts/monstro/relato.md`, `artifacts/monstro/corpos/corpos.md`, `artifacts/monstro/laminas/relato.md`.
  - O demônio de 2,30 m, com chifres claros, máscara de fenda vermelha e manto rasgado. Relato: `artifacts/monstro/demonio/relato.md`. Gasto relatado: US$ 1,94 no total do monstro até ali.
  - Animações e acabamento do demônio, sem custo. Relato: `artifacts/monstro/animacoes/relato.md`.
  - `leonardoksn/ato1-corpos` (ponta `859ce7e`, na integração): a criatura menor (`criatura.glb`, US$ 0,30) e as etapas 2 a 4 num modelo só, com o recurso `BodyStage` em `bevy/src/etapas.rs`. Relato e nota em `artifacts/ato1-corpos/`.
  - `leonardoksn/demonio-conceitos` (ponta `67a66eb`) e `leonardoksn/criaturas-conceitos` (ponta `530abd5`): só imagens de conceito para o dono escolher. Gasto relatado: US$ 0,48 + 0,48 + 0,16 nos demônios e US$ 0,48 nas criaturas.
  - `leonardoksn/forma2` (ponta `8ed98ab`, na integração): a forma 2 (`bevy/modelos/vilao_2.glb`, 3,08 m), a troca de 3 s, sete acertos (`e6ee3de`, `339daff`), casulo e cinco gestos (`8926e12`), acertos do casulo e dos gestos (`4c0dccf`). Sem custo.
  - `leonardoksn/arma-atlas` (ponta `291e52e`, na integração): o revólver pelo serviço de modelos, US$ 0,30. Nota: `artifacts/arma-atlas/nota.md`; fotos em `artifacts/arma-atlas/fotos/`.
- **Estado:** à frente 0, atrás 104, 0 sujos. Fora da integração: `leonardoksn/demonio-conceitos` (3 commits) e `leonardoksn/criaturas-conceitos` (5 commits).
- **Pendente ou sem conferir:**
  - O dono escolhe entre o revólver de código e o do serviço (`lado-a-lado-estudio.jpg` e `comparacao-tudo.jpg`). O worker recomenda o do serviço. O combate relatou depois o revólver "do Atlas" na mão e no exame.
  - Nenhuma regra chama os gestos da forma 2. Os tempos estão na tabela de `artifacts/forma2/nota.md`.
  - A tira do manto, para a luminária no teto de 6,4 m, não foi feita: espera o dono.
  - O manto da etapa 4 é mais largo que a porta, e o segundo acerto da garra dupla existe na animação mas a regra não o conta.
  - O worker não viu a arma em movimento, não mediu o custo por quadro e não rodou `--tudo` no revólver.
- **Avisos:**
  - A imagem do dono e a folha ao lado dela não estão no git, de propósito: `artifacts/forma2/demonio-dono.png` e `forma2-ao-lado-da-imagem.png`, só neste worktree.
  - `artifacts/forma2/nota.md` e `relato.md` não aparecem neste worktree na branch atual; estão no git da integração.
  - As folhas de conceito (`artifacts/demonio-conceitos/`, `artifacts/criaturas-conceitos/`) só existem nos dois branches de conceitos, que não estão em nenhum worktree.
  - O branch `foto-arma-atlas` é só o remendo das fotos: o worker pediu para não juntar.
  - Para trocar o revólver: `malha.revolver(onde, balas, aberto)` por `malha.revolver_atlas(onde, balas, aberto)`, levando junto `rust/src/gfx/turntable.rs`.

## partida

- **Pedido:** a estrutura da partida, as junções da fase 1 e o lote 1 dos acertos do dono (regras e conteúdo).
- **Entrega:**
  - Partida nova: começo na escada, trancas, religar, segunda via, três trancos, primeira aparição, rollback opcional, finais A e B e derrota.
  - Junção da fase 1 em `639523f` (golpe e monstro) e segunda junção em `0508461`.
  - Lote 1 junto com o visual em `8079458`. O robô do Bevy caía porque segurava a tecla de agachar e a opção padrão espera um toque; consertado, vence 201 de 288.
  - Relatos: `artifacts/partida/relato.md` e `artifacts/partida/lote1.md`; fotos em `artifacts/partida/fotos`.
- **Testes relatados:** `./test.sh --tudo` com 664 testes, clippy limpo.
- **Estado:** à frente 0, atrás 190, 0 sujos.
- **Sem conferir:** falta o dono jogar, ouvir os sons e ver o final B em movimento. O relato lista o que ficou diferente do decidido, como o cartão de aniversário ainda no armário emperrado do RH e a recusa de salvamentos antigos.
- **Aviso:** relatos posteriores mudaram a partida: um final só, sem as três máquinas e sem rollback (ver `lote2` e `lore`).

## search

- **Pedido e entrega:** sem relato na caixa. Pelo git, a ponta é `c4b70a8` (2026-12-27), uma junção de `origin/main` em `terceira-pessoa`, sobre `7d89e21`, "sobe a versão para 0.12.0".
- **Estado:** à frente 0, atrás 265, 0 sujos.

## so-bevy

- **Pedido:** deixar um jogo só, no Bevy.
- **Entrega:** o programa em raylib saiu em 4 commits, ponta `5fd4c89`. Nenhum arquivo foi movido: `rust/src` ficou como a biblioteca que `bevy/nucleo` compila. Testa-se com `cd bevy && ./test.sh` e `./test.sh --tudo`. Relato: `artifacts/so-bevy/relato.md`.
- **Testes relatados:** suíte completa com 663 testes (589 no núcleo, 74 no Bevy); 29 de 29 fotos idênticas byte a byte; `cargo check` para Windows passa.
- **Estado:** à frente 0, atrás 231, 0 sujos.
- **Sem conferir:** ninguém abriu a janela de verdade. Há um segundo dispatch neste filho (`ctx_add081276eed`) em estado `stopped`, sem mensagem na caixa.

## testes-rapidos

- **Pedido e entrega:** sem relato na caixa. Pelo git, a ponta é `98d553f` (2026-12-26), "separa os testes lentos da rodada rápida".
- **Estado:** à frente 0, atrás 476, 0 sujos. É o filho mais atrás da integração.

## visual

- **Pedido:** lote 1 dos acertos do dono, parte de apresentação.
- **Entrega:** itens 16, 19, 4, 7, 9 e 20 e os dois defeitos do demônio, ponta `c0cd5e5`. A luz vazava porque o celular atravessava a parede. Relato: `artifacts/visual/lote1.md`.
- **Testes relatados:** `./test.sh --tudo` com 669 testes.
- **Estado:** à frente 0, atrás 195, 0 sujos.
- **Sem conferir:** falta o dono jogar e ouvir os sons (o worker diz que o ronco é o mais fraco) e repetir o `DEPLOY_RITMO` com a máquina livre. O worker trocou a semente do teste do robô do Bevy de 20 para 18; o `partida` depois achou a causa real e voltou à 20.

## Filhos que não existem mais como worktree

A lista de workers cita dispatches em pastas que não estão mais em `~/orca/workspaces/deploy-de-sexta/`: `acabamento`, `acertos`, `acoes`, `animacoes`, `audios-novos`, a dos estágios do protagonista, `luz`, `mapa-fechado`, `mapa-papel`, `paineis`, `pistas`, `progresso`, `puzzles`, `rapidos`, `salvar`, `som-ferido`, `sons` e `trancas`. Os relatos deles estão no fim da caixa e não foram resumidos aqui. Quatro dispatches aparecem como abandonados ou falhos (`mapa-fechado`, `puzzles`, `trancas`, `sons`). O worktree `docs` guarda pastas de `artifacts/` com vários desses nomes.

## Lacunas deste registro

- A caixa foi lida com o limite de 200 mensagens e devolveu exatamente 200: pode haver mensagens mais antigas fora dele. A lista de workers tem 103 dispatches.
- Não há relato na caixa de nenhuma suíte completa rodada na integração depois da junção `2892ab1`.
- Os relatos em arquivo citados aqui não foram lidos por inteiro; só os caminhos foram conferidos.

## Lote do relato de jogo de 2026-12-31

O dono jogou a 0.13.0 e escreveu `artifacts/relato-2026-12-31/prompt.md` (8 itens, com imagens). Cada parte foi feita por uma sessão nova, já encerrada, numa branch `leonardoksn/relato-*` criada da integração. Tudo está em `terceira-pessoa` (junção final `58ac233`); a suíte completa passou ali (96 no Bevy, 796 no núcleo). Nada foi à `main`: o dono joga antes.

| Itens | Worktree | Branch | Relato |
| --- | --- | --- | --- |
| 1, A e D na máquina velha | integração | `b8a5506` | — |
| 2 e 6, máquina velha e papel dos painéis | `lote2` | `leonardoksn/relato-maquina` | `artifacts/relato-maquina/relato.md` |
| 3, exame de perto | `visual` | `leonardoksn/relato-exame` | `artifacts/relato-exame/relato.md` |
| 4 e 5, câmera | `ato1-combate` | `leonardoksn/relato-camera` | `artifacts/relato-camera/relato.md` |
| 7 e 8, pé de cabra e curativos | `armarios` | `leonardoksn/relato-itens` | `artifacts/relato-itens/relato.md` |

Pendente ou sem conferir:
- Ninguém jogou nenhuma das quatro partes nem ouviu o som novo da máquina.
- As fotos das marcas do pé de cabra são de antes da câmera nova: rever a corrente dos armários do mercado (pequena e escura na câmera fixa) e o armário dos servidores, que foi para a parede norte e some atrás dos racks de alguns pontos.
- Câmera: mirar, ação demorada, armário e esconderijo ainda reenquadram dentro da sala; o mercado segue com vários planos por sala grande; a câmera de ombro não tem foto nova.
- A porta do RH aparece com guarnição clara, mas a cena é escura.
- O caderno perde as aspas da linha da ronda (defeito antigo, ninguém mexeu).
- Exame: sem foto sem lanterna; o caderno da ronda pode ficar difícil de ler no escuro.

## Lote de automação para agentes (2026-12-31)

Análise em `artifacts/automacao/analise.md`; o dono pediu todos os lotes. Cada parte foi de uma sessão nova, já encerrada, num filho com branch `leonardoksn/auto-*`. Tudo está em `terceira-pessoa`; `./bevy/test.sh --tudo` passou (96 no Bevy, 799 no núcleo). As 2069 fotos (escritório e mercado) batem antes e depois da quebra do `tools.rs`.

| Filho | O que entrou | O que ficou de fora |
| --- | --- | --- |
| `auto-sons` | `table!` em `world/sounds.rs` | `generate.py` e `docs/audios.md` seguem manuais |
| `auto-fotos` | cenas em `game/shots_*.rs`, `fotos --lista` e `--ajuda`, `docs/receitas.md`, teste de módulo órfão | `--lista` ainda solta mensagens no stderr |
| `auto-comparar` | fotos reproduzíveis e `tools/comparar_fotos.py` | resíduo em `90-painel-cabos-*` e `92-papel-install` sem causa; não acusa mudança de até 60 px ou 16/255 |
| `auto-f12` | F12 grava `.save`; `print <arquivo>` e `fotos --print` | F12 pela tecla numa janela e despausar o print não testados; painéis, mochila e ações no meio se perdem |

A branch `filme`, não juntada, mexe no `tools.rs` antigo: juntá-la pede portar as cenas para `shots_*.rs`.

## Lote do fim do ato 1 (2026-12-31 e 2027-01-01)

Desenho em `docs/superpowers/specs/2026-12-31-fim-do-ato1-design.md`. Sessões novas, já encerradas, em filhos `leonardoksn/ato1-*`. Tudo em `terceira-pessoa` (junção `2f59736`); `./bevy/test.sh --tudo` passou (806 no núcleo, 96 no Bevy). Não está na `v0.13.1-rust` nem na `main`.

| Filho | O que entrou |
| --- | --- |
| `ato1-golpe` | golpe do pé de cabra de 1,1 s, com parada, tremor e sons; tiras em `artifacts/golpe-novo/` |
| `ato1-municao` | cartuchos na mochila em pilha de até 24 |
| `ato1-susto` | susto e caçada ao pegar o crachá no RH |
| `ato1-chefe` | armadilha, chefe, fuga, Glitch Man (6 golpes ou 3 tiros, 16); relatório em `ato1-chefe/artifacts/relatorio-fim-do-ato1.md` |

Pendente:
- A janelinha do mercado mostra o demônio de pé, contra o pedido de o jogador achar que o matou (`world/descent.rs`): esperando o dono.
- A armadilha não tem efeito visual do lacre.
- Ninguém jogou nem ouviu; o robô não morreu no chefe nenhuma vez nos 240 sorteios.

## Controle Xbox (2027-01-01)

Sessão `controle` (`leonardoksn/controle`, `30cb282`), perdida num reinício do Orca depois de commitar, sem relato. Junta em `71bd906`; mapa dos botões no `rust/README.md`, código em `bevy/src/controle.rs` e `rust/src/gfx/prompts.rs`.

Pendente: nunca testado com controle de verdade (o jogo não enxergou os dois "Xbox" virtuais que apareceram em `/dev/input`, que caíram antes de se ver por quê).

## Combate refeito (2027-01-01)

Sessão nova `combate` (`leonardoksn/combate`, `243979c`), encerrada; junta em `4366aa2`. Decisões do dono na seção 7 do desenho do fim do ato 1; relato e tiras em `artifacts/combate/`.

Pendente: ninguém jogou; a sala do chefe é escura; o robô vence sem perder vida (pode estar fácil); nada testado com controle físico.

## Sala de treino (2027-01-01)

Sessão nova `treino` (`leonardoksn/treino`, `fc5eabf`), encerrada; junta em `75042fb`. `cargo run --release -- treino`; teclas e alvos no `rust/README.md`, regras em `world/training.rs`.

De fora: ninguém jogou com teclado ou controle; o boneco usa o corpo do Glitch Man; no chefe não se arranca cabo.

## Revide e defeitos do golpe (2027-01-02)

Sessão `revide` (`4819400`), perdida num reinício do Orca antes do commit; o coordenador commitou, juntou em `42c92b3` e limpou três avisos do `clippy`. `./bevy/test.sh --tudo` passou os testes (828 e 110); depois da limpeza, `./bevy/test.sh` passou. Relato, tiras e vídeos em `revide/artifacts/revide/`.

Pendente: ninguém jogou; quem bate e recua ainda vence o chefe sem perder vida; poses seguem escritas em código (movimento capturado CC0 conversado, não feito).

## Bloqueio com o pé de cabra (2027-01-02)

Sessão `bloqueio` (`f6d686a`), juntada à integração. Mira com o pé de cabra na mão corta pela metade os golpes de frente (até 75° de cada lado), com pose, som, faísca e treino; vida em oitavos, compatível com save antigo. Com a barra na mão a mira não puxa mais a arma (troca pela vaga). `./bevy/test.sh --tudo`: 111 e 836. Imagens em `artifacts/bloqueio/`.

Pendente: ninguém testou na mão (teclado, controle, som); de costas para a câmera a barra quase some; bater e recuar segue melhor que bloquear.

## Prévia com captura de movimento (2027-01-02)

Sessão `previa-golpes`: trechos da base CMU (124_07, 02_07, 79_01) no personagem, sem mudar o jogo. Não ficou melhor que os golpes atuais; não levar como está. Relato e vídeos em `previa-golpes/artifacts/previa-golpes/`.

## Fim do combo e golpe estilo PS1 (2027-01-02)

Sessão `sem-combo` (`ef62799`): um golpe por aperto (0,52 s, acerta aos 0,18 s), três variações secas sorteadas sem repetir, nenhuma interrompe o inimigo. Ela rodou `--tudo` (946 testes; um aviso de clippy corrigido depois); na integração, `./bevy/test.sh` passou. Vídeos em `artifacts/sem-combo/`.

Pendente: ficou bem mais difícil (quem só aperta vence o chefe 0 de 12 noites, antes 12 de 12). Se for demais, o ajuste é no descanso entre as garras. Ninguém jogou.

## Andares, arma e mira (2027-01-02)

- `andares` (`ea4b5ff`, `69c6302`): máquina de comida virada; proposta do 2º andar em `artifacts/andares/proposta.md`, sem mudar o andar. Espera três respostas do dono.
- `arma-mira` (`f69b26a`): sem trava com a câmera de ombro, recarga só com R (X no controle), rastro curto, som de tiro CC0 (alternativas em `artifacts/arma-mira/sons/`). Ninguém ouviu nem jogou; `--tudo` fica para o fim do lote.

## Inventário e celular (2027-01-02)

`inventario-2` (`04a873f`): quatro seções (armas, itens de uso, itens-chave, documentos) e celular em estilo PS1, sem mudar regras. Imagens em `artifacts/inventario-ps1/`. Pendente: mudança no celular é discreta; figurinha do revólver escura; aviso longo cobre os documentos; modelo 3D do celular na mão não mudou; ninguém jogou.

## Barra nas duas mãos e fôlego (2027-01-02)

`personagem` (`6b35227`): a barra duplicada era a solta da palma somada à do boneco; ficou a do boneco, sempre nas duas mãos. Sem ar e parado ele ofega; corrida de 12 s. Relato em `personagem/artifacts/barra/relato.md`. Suíte completa do lote (arma, inventário e personagem) passou na integração. Pendente: sem som de ofegar; com a barra na mão o celular da lanterna não aparece; ninguém jogou.

## Falhas do lote: móveis e grampeador (2027-01-02)

`falhas-lote` (`b9b6c198`, `a3420b9e`): com 12 s de fôlego voltava o rodar a mesa; agora ele se debruça sobre o móvel e a garra chega 0,5 m mais longe (voltas sem golpe a tempo: 17 para 3 de 198). O grampeador saiu do jogo, por decisão do dono; save antigo carrega sem ele. `./bevy/test.sh --tudo` na integração: 115 e 834, clippy e formatação.

Pendente: ele não tem pose de se debruçar (a garra pode parecer curta sobre a mesa); sem fotos; ninguém jogou.
