# Lote 1, regras e conteúdo, com a junção do `visual`

Branch `leonardoksn/partida`. O `./test.sh --tudo` passou na junção: 664 testes e clippy limpo. Conferi por fotos e robôs; ninguém jogou ainda.

## O que mudou

| Item | Agora |
| --- | --- |
| 1 | Objetivos fora do pause. "Fazer", no celular, mostra só o passo atual. |
| 2 | Sem letreiro. Telas e telão só com pixels acesos; legíveis, só o servidor antigo e o notebook do rollback. |
| 3 e 22 | Grupo Koeche, Koeche Retail, Agenda e Acesso. Um teste proíbe a palavra antiga. |
| 5 | 12 papéis, 4 curativos, 1 fusível, 4 pilhas, 2 arremessáveis. |
| 7 e 8 | O que importa fica em cima de móveis, salvo a chave do jurídico. 16 móveis abrem. |
| 13 | Na fuga, a fenda pisca, o corpo some e sobra o manto. Na porta, a cena fica ao lado de quem joga, que antes a tapava. A tela velha começa parada nas 17:12 e volta a "sem resposta" (`lote1-final-b.jpg`). |
| 15 | Planta em branco. O objetivo é circulado quando visto de perto e com luz, ou quando um papel diz onde fica. |
| 17 e 25 | O monstro entra no depósito e na despensa. Sem baú. A impressora recusa enquanto ele persegue, procura ou revista. A bolsa na despensa leva a mochila de 4 para 6. |
| 18 | O corredor principal abre pela barra, do lado do RH. |
| 20 | O texto não vaza mais do crachá da TI. |
| 27 | Persiana fechada nas paredes e portas de vidro, para os dois lados (`lote1-salas-mapa-bolsa.jpg`). |

## Diferente do decidido

- **Papéis:** saíram 5 de enfeite, o post-it e a foto. Eram 19, e com 4 sobrariam 13.
- **Cartão de aniversário:** continua no armário emperrado do RH. Sem ele, a chave do jurídico, o depósito e o pé de cabra não levariam a nada.
- **Telão do auditório:** o teclado dele ficou sem pista. Ele já não fazia parte da missão.
- **Salvamentos antigos** são recusados, porque o formato mudou.
- **Música da sala segura:** removida com a sala.

## O robô do Bevy

A troca de semente escondia um defeito do próprio robô, e não uma noite mais difícil. Medi 288 noites por caso, em vez de 72:

| Caso | Vitórias em 288 |
| --- | --- |
| fase 1, como era | 72 |
| fase 1, sem a folga de 1,2 s | 71 |
| fase 1, sem corte nem pausa nas portas | 73 |
| junção | 66 |
| junção, com a folga de volta | 70 |
| **junção, com o robô consertado** | **201** |

- **A pausa das portas não pesa.** A queda de 20 para 13 em 72 era acaso.
- **A causa:** o robô segura a tecla para andar agachado, e a opção padrão é um toque para abaixar e outro para levantar. Ele andava de pé, e 202 das 222 derrotas eram por barulho.
- **O conserto** é só no robô, que agora dá o toque. A semente voltou a ser a 20.

## Robôs nas regras, vitórias em 48

| Robô | Fase 1 | Só este lado | Junção |
| --- | --- | --- | --- |
| sabe | 39 | 39 | 39 |
| faz o rollback | 36 | 38 | 38 |
| perdido | 37 | 38 | 34 |
| sabe, 3ª pessoa | 37 | 35 | 35 |
| perdido, 3ª pessoa | 34 | 31 | 30 |
| perdido, sem o monstro (1ª e 3ª) | 48 e 48 | 48 e 48 | 48 e 48 |
| correndo com luz (1ª e 3ª) | 4 e 2 | 3 e 1 | 3 e 1 |

- **Duração:** a noite vencida de quem sabe subiu de 550 para 666 s (mediana).
- **Fuga só correndo:** de 61% para 56%. Batendo portas, de 70% para 74%. Confronto com mãos ruins, 69% nos dois.
- Nenhum limite de teste baixou.

## Testes que mudaram de regra

- Os que exigiam ver através do vidro agora exigem o contrário.
- O do `visual` que contava SALA 1 e 3 como abertas agora pede plano próprio em toda sala.
- Na cena da porta, quem joga olha um pouco de lado, e o teste aceita esse desvio.

## No território do `visual`

`planos.rs`, `porta.rs`, `personagens.rs`, `entrada.rs`, `ritmo.rs`, `robo.rs` e a música da sala segura.

## Pendente

- O dono jogar, ouvir os sons e olhar o final B em movimento.
- O material de vidro ficou sem uso no desenho (`Finish::Glass`, `vidro.wesl`) e pode sair.
- A palavra antiga continua em registros históricos: `artifacts/mapa-fechado`, `artifacts/rust/ps2`, `artifacts/salvar` e os planos e desenhos de 26/12 em `docs/superpowers`.
