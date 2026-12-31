# O que automatizar para o agente não reconstruir do zero

Análise de 2026-12-31, na `terceira-pessoa` (`58ac233`). Nada foi alterado no código.
"Medido" quer dizer que rodei ou contei; "suposição" está marcado.

## Onde o custo está (medido)

- **Fotos são o gargalo de tempo.** `fotos <pasta>` completo não terminou em 15 minutos:
  cortei com 672 imagens gravadas (cerca de 1,3 s por foto). Com filtro de nome leva 10 s.
- **Fotos iguais não saem iguais.** Rodei `fotos <pasta> curativo` duas vezes com o mesmo
  binário: as 5 imagens diferem byte a byte, em 0,5% a 1,5% dos pixels (quase tudo abaixo
  de 8/255; uma chegou a 113/255 em algum ponto). A segunda rodada dividiu a placa com
  outra execução; não sei se isso piora o ruído.
- **Os arquivos que mais colidem entre worktrees.** Em 113 junções dos últimos 300 commits,
  estes foram mexidos dos dois lados: `game/tools.rs` 44, `rust/README.md` 32,
  `world/mod.rs` 29, `world/office.rs` 27, `nucleo/vitrine.rs` 22, `snapshot_tests.rs` 21.
- **`tools.rs` cresce por acréscimo.** 3.436 linhas, 78 dos 300 commits, média de +33
  linhas por commit. O custo não é editar: é achar o padrão e juntar depois.
- **Receitas repetidas.** Um som novo mexe em 6 lugares à mão (ver ideia A). Um item
  aparece em 18 arquivos (`Thing::Bandage`). Nenhuma receita está escrita.
- **As opções das fotos só existem em comentários.** Há umas 17 variáveis `DEPLOY_*`
  (`OLHO`, `GIRO`, `POSE`, `ETAPA`, `FOTOS`, `PARTE`, `PRINTS`, `SEM_PARTE`...);
  `rust/README.md` cita uma, `AGENTS.md` nenhuma.

## As seis ideias

| # | Ideia | Veredito | Ganho | Esforço |
| --- | --- | --- | --- | --- |
| 1 | Quebrar `tools.rs` por tema | **Fazer**, por outro motivo | alto | médio |
| 2 | Listar cenas e rodar só as pedidas | **Mudar**: só listar | médio | pequeno |
| 3 | Comparar fotos antes e depois | **Mudar**: com tolerância, depois de D | alto | médio |
| 4 | Mapa do código pelos `//!` | **Não fazer** arquivo; uma linha no guia | pequeno | mínimo |
| 5 | Montar cena pelo texto do F12 | **Mudar**: usar o save, não o texto | médio | médio |
| 6 | Tabela do README a partir do `tuning.rs` | **Não fazer** | pequeno | grande |

**1. Quebrar `tools.rs`.** Confirmado: 3.436 linhas, quase tudo um só `impl Shots` com
umas 60 funções de cena e uma lista fixa em `shots()` (linha 3272). O motivo forte não é
leitura (o agente acha a cena com grep), e sim colisão: é o arquivo mais mexido dos dois
lados nas junções (44 de 113). Um arquivo por tema e uma tabela `nome do grupo → função`
no lugar da lista resolvem isso e já entregam a ideia 2. Cada arquivo novo precisa ser
ligado em `bevy/nucleo/src/game/mod.rs`. Suposição: as cenas não dependem do estado que a
anterior deixou; `DEPLOY_FOTOS=4,9` filtra pela ordem, então a ordem tem de ser mantida.

**2. Rodar só as pedidas.** A sessão Sonnet acertou o mecanismo: o filtro age em
`Shots::save` (linha 18), e todas as cenas são simuladas. Mas o ganho é pequeno: com um
filtro que não casa com nada, a passada inteira leva 9,7 s. O que falta é **listar**: hoje
o agente abre `tools.rs` para descobrir nomes. Um modo `fotos --lista` que faz a mesma
passada sem desenhar e imprime os nomes custa poucas linhas. Pular a simulação só vale
se vier de graça com a tabela da ideia 1.

**3. Comparar fotos.** Como proposta (devolver "as que mudaram") não funciona hoje: toda
foto muda um pouco a cada execução, e duas rodadas completas passam de 30 minutos. Vale
com três ajustes: tolerância (por exemplo, contar pixels acima de um limite), comparação
só dos grupos afetados, e um conjunto de referência guardado em disco por commit da
integração (672 fotos ocupam uns 80 MB). O ganho real é outro: achar a cena que mudou sem
querer, sem o agente olhar imagem por imagem. Depende de D para o limite ser confiável.

**4. Mapa do código.** Medido: 271 de 293 arquivos têm `//!` na primeira linha (a
contagem da sessão Sonnet, 258 de 280, não incluía `bevy/nucleo/src`). O mapa já existe
com um comando: `grep -m1 -H '^//!' -r rust/src bevy/src bevy/nucleo/src`. Sai com 34 KB
(perto de 9 mil tokens), então o certo é pedir por pasta. Um arquivo gerado envelhece;
basta pôr o comando no `AGENTS.md`.

**5. Cena a partir do F12.** Não existe caminho de volta do texto: `state_report`
(`bevy/nucleo/src/game/print.rs:36`) escreve umas 20 linhas para gente ler, com perdas
(porta e objeto "mais próximos", por exemplo). O caminho de volta que existe é o do save:
`Snapshot::format` e `parse` (`rust/src/rules/save.rs:245` e `252`) e `Office::restore`
(`rust/src/world/snapshot.rs:105`). Proposta: o F12 grava também o save ao lado do PNG, e
`fotos` e o jogo aceitam abrir esse arquivo. Serve para reproduzir o que o dono relata.
Suposição: o save não guarda tudo (há campos marcados "never saved" em
`snapshot_tests.rs`), então posição do vilão e câmera podem precisar de linhas a mais.
Já existe o sentido contrário: `DEPLOY_PRINTS=<pasta>` grava o texto de estado de cada
foto (`bevy/src/fotos.rs:222`).

**6. Tabela de números.** A premissa não se sustenta: o `rust/README.md` não tem uma
tabela de números. São 410 linhas de prosa com números espalhados ("corre a 3,8 m/s",
"enxerga até 10 m"), e a seção "Números do vilão e da luz" tem 3 itens. Dos 73 commits
que mexeram no README, 46 não tocaram no `tuning.rs`: ele muda por regra e tecla, não por
número. Gerar prosa não dá; um teste que procure números no texto seria frágil. Não fazer.

## Ideias novas

**A. Tabela única de sons (fazer; ganho alto, esforço médio).** Medido no commit
`ab7eddd`: um som novo pede constante numerada à mão (`S_STRIKE: usize = 116`), o tamanho
do vetor (`[SoundSpec; 119]`), a linha `spec(...)`, o nome numa lista de teste, uma
afirmação encadeada em `mixer_tests.rs`, mais `generate.py` e `docs/audios.md`. São 119
sons; `sounds.rs` mudou em 24 dos 300 commits e `mixer_tests.rs` em 21. Uma macro que
recebe a lista e gera constantes, vetor e contagem elimina quatro dos seis passos e os
erros de numeração entre worktrees.

**B. Receitas escritas (fazer; ganho alto, esforço pequeno).** Um `docs/receitas.md` com
a lista de arquivos de cada tarefa repetida: som, fala (`roteiro.json` e `SPOKEN` em
`world/script.rs:128`), item, cena de foto, campo de estado (`snapshot_tests.rs`), módulo
novo. Hoje o agente redescobre isso lendo um commit antigo.

**C. Ajuda das fotos (fazer; ganho médio, esforço pequeno).** Uma seção no
`rust/README.md`, ou `fotos --ajuda`, com as variáveis `DEPLOY_*`. Junto com `--lista`.

**D. Fotos reproduzíveis (fazer antes da 3; esforço desconhecido).** Descobrir de onde
vem a diferença entre execuções iguais. Suposição: ruído ou pontilhado ligado ao relógio,
ou a espera por material em `fotos.rs` (laço de até 400 quadros). Não investiguei a causa.

**E. Teste de módulo órfão (fazer; ganho pequeno, esforço pequeno).** O `AGENTS.md`
avisa que arquivo novo em `gfx`, `game` ou `high` sem ligação no núcleo não compila nem
testa. Não achei teste que acuse isso; minha busca foi por nome de função, não exaustiva.

## A sugestão do GPT

**Árvore `game/src/{core,player,...}` com um plugin por módulo: não adotar.** A conclusão
da sessão Sonnet se sustenta. `bevy/nucleo/Cargo.toml` depende só de `png` e `libc`: as
regras rodam sem Bevy, e é isso que deixa `./test.sh` e as partidas simuladas sem placa.
`bevy/src` tem 33 arquivos e 5 plugins; fatiar as regras em plugins as levaria para o ECS.
A dor real de organização é outra e está na ideia 1.

**BRP: não priorizar.** Também se sustenta, com um reparo: o estado não está "fora do
ECS", está num recurso (`Match`, `bevy/src/partida.rs:15`) que embrulha a `Session`. O
BRP só lê tipo com `Reflect`, e a `Session` vem do núcleo, que não pode depender do Bevy.
Ele mostraria as entidades de desenho, não as regras. Além disso o agente trabalha sem
janela, e o recurso `bevy_remote` não está ligado no `Cargo.toml`. O equivalente barato já
existe (`state_report`) e melhora com a ideia 5.

**Rust Analyzer e Cargo:** Cargo já é o fluxo. Rust Analyzer não avaliei.

## Ordem recomendada

1. **B e C** (receitas e ajuda das fotos, com `--lista`): horas de trabalho, efeito em
   toda tarefa seguinte.
2. **A** (tabela de sons): acaba com a receita mais repetida e mais sujeita a erro.
3. **1** (quebrar `tools.rs` com tabela de grupos): fazer com os worktrees juntos na
   integração, porque mexe no arquivo que todos tocam.
4. **D e depois 3** (fotos reproduzíveis, comparação com tolerância).
5. **5** (save ao lado do F12), quando reproduzir relatos do dono virar rotina.
6. **E** quando sobrar tempo. **4** vira uma linha no `AGENTS.md`. **6** fica de fora.
