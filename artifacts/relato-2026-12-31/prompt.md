Projeto: Deploy de Sexta, jogo de terror 3D em Rust/Bevy.
Pasta: /home/leo/orca/workspaces/deploy-de-sexta/terceira-pessoa (branch terceira-pessoa).
Siga o AGENTS.md e responda em português. Os itens abaixo vêm de eu jogando.

## 1. Máquina velha: A e D não fazem nada (bug, causa já achada)
Com o disco certo e o pendrive postos, apertar A e D não move a gravação.
Causa: `steer`, em `bevy/src/terceira.rs`, transforma A/D em "virar e andar" e
zera `c.right` mesmo com o painel aberto; a máquina lê `c.right`
(`tick_machine_panel`, em `rust/src/world/machine.rs`).
Há uma correção SEM COMMIT e SEM TESTE RODADO em `bevy/src/terceira.rs`:
retorno antecipado quando `o.panel.is_some()`, mais o teste
`an_open_panel_keeps_its_keys`. Revise, teste e compile.

## 2. Máquina velha: falta retorno ao jogador
- A tela começa preta e não mostra que há algo para avançar.
- Achei que tinha posto o disco errado e não conseguia tirar. O disco era o
  certo (o errado é devolvido com um tranco), mas nada deixou isso claro.
- Não entendi o que fazer com a máquina.

## 3. Caixa de madeira no estoque de informática: a data não aparece
Ao examinar a caixa, a câmera aproxima e sai só a fala "Foi nisso que ela
veio.". A etiqueta é feita de riscos ilegíveis, e a data da entrega não aparece
na tela. Só fui vê-la depois, anotada junto das gavetas de backup. Na tampa, ao
lado, é igual: etiqueta ilegível e a fala "Um disco por mês.".
O que o exame descobre tem que ser visto ali, na hora.
Além disso, o pé de cabra que está na mão fica atravessado na frente da cena.
Esconda o que está na mão durante o exame de perto, em todos os pontos de exame,
não só nestes dois.
Imagens: `artifacts/relato-2026-12-31/caixa.png` e `tampa.png`.
Código: `Evidence::Crate` e `Evidence::LidSheet`, em
`rust/src/world/evidence.rs`.

## 4. Porta na parede do RH não se vê
A porta abre e o aviso aparece, mas não dá para ver que há uma porta ali: a
câmera fixa é a do corredor, e a porta está na parede do RH.

## 5. Câmera
- A troca de câmera entre corredor e sala enquanto ando é horrível: seguro W,
  a câmera muda, e tenho que continuar segurando W; se soltar e apertar de novo,
  vou para trás. Aconteceu do corredor do RH para a recepção.
- Não pode haver mais de um ângulo de câmera por sala.
- O jogador escolhe entre dois modos:
  a) câmera no ombro, controlada com o mouse;
  b) câmera fixa nas salas e acompanhando enquanto anda, como é hoje.

## 6. Dicas laterais dos painéis: remover
Ao abrir um enigma aparece ao lado um papel "anotado", com horários, salas,
alavancas e outras linhas do caderno. Não dá para ler (letra cursiva pequena
sobre fundo escuro) e tudo vem amontoado. Remova esse papel dos painéis de todos
os enigmas. O caderno na bolsa continua.
Imagem: `artifacts/relato-2026-12-31/dicas-laterais.png`
(É o canto "ANOTADO" descrito no `rust/README.md`; atualize o texto também.)

## 7. Pé de cabra
Não faz sentido usar pé de cabra numa porta ou gaveta sem nada de diferente. Só
sei que preciso dele porque o jogo manda. Todo lugar que pede pé de cabra tem que
se distinguir visualmente. Exemplos: uma porta do segundo andar que não indicava
nada, e gavetas também sem nada aparente.

## 8. Curativos
Devem empilhar na mochila, pelo menos 3.

## Entrega
- Mudança visual: tire fotos e olhe antes de dizer que ficou certo.
- Mudou regra ou tecla: atualize `rust/README.md` e, se couber, `README.md`.
- Rode `cd bevy && ./test.sh --tudo` no fim do lote.
- Não crie tag de release; eu jogo antes.
