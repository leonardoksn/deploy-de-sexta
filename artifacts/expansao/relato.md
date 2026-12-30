# Expansão: dois andares inteiros, e o jogo sem o enigma das máquinas

Branch `leonardoksn/expansao`, a partir de `d7251f3`. O `leonardoksn/lote2` ficou como o dono jogou. Nada foi publicado.

O jogo continua vencível do começo ao fim com o andar de cima aberto e vazio, e tem um final só: a saída pela escada.

## 1. A estrutura

- **Andar de cima inteiro**, igual à planta aprovada: diretoria, corredor do conselho, miolo e fundos, com paredes, portas, colisão, luz no mesmo tom e câmera parada em cada sala fechada. Um teste compara os dois andares com `rust/docs/mapa-aprovado-dois-andares.json`.
- **Duas escadas internas:** a que já havia e a de serviço, espelhada.
- **O monstro troca de andar:** ronda, persegue, procura, ouve e se refaz em cima e embaixo. Pela laje nada se vê, e o som passa abafado (9 dB mais baixo).
- **Na escada ele pode golpear** quem se demora: 3 s parado no mesmo lance.
- **A porta corta-fogo do meio de cima** abre com a rede, junto com a do norte. Até lá ela segura também o monstro: sem isso, ele dava a volta por cima nas grades de baixo.
- **Papel da planta:** ganhou a folha "andar de cima". Ambulatório, Estoque e Copiadora ficam sem nome nela, porque não cabe.

## 2. Sem o enigma

- **Saiu:** as máquinas marcadas e as três que não existiam antes (Sala 5, copa e auditório), os cabos, o papel de instalação, a foto da entrega, as falas, os sete sons, a câmera que chegava perto das máquinas e o final com rollback.
- **Ficou como antes:** os cinco racks acesos dos servidores, a máquina velha com a tela parada e o rack apagado da TI. O leitor da escada depende só da energia.
- **Papéis:** 12 viraram 10. No inventário cabem numa linha, e a segunda linha de vagas aparece sempre vazia.
- **Guardado, sem uso na partida:** a falha do corpo (`Strike::is_failing`, de tempos em tempos, e `falters`, uma vez só), a cena em que ele se desfaz (`undoing.rs`), os quatro sulcos e o fiapo (`marks.rs`) e a ronda que se inclina para um lugar (`drawn_to`). As falhas e a ronda têm teste.
- **O corte curto de câmera para o monstro não existe neste branch.** Procurei e não achei nada dele no código; deve ser do trabalho dos cabos, que foi cancelado. Não havia o que guardar.
- **Salvamento:** a versão passou a 7. Os anteriores são recusados com a frase de sempre.
- **O começo continua igual:** o título e a primeira fala ainda dizem que se veio fazer um rollback. É a razão de estar ali, e não o enigma.

## 3. Robôs, 48 noites cada

Mesmas sementes e mesmos limites.

| Robô | antes (`d7251f3`) | com os dois andares | sem o enigma |
| --- | --- | --- | --- |
| sabe o caminho | 42 | 43 | 43 |
| perdido | 35 | 35 | 36 |
| perdido, sem o monstro | 48 | 48 | 48 |
| corre de lanterna acesa | 0 | 0 | 0 |
| passeia por todo o andar de cima | – | 36 | 35 |
| fazia o rollback | 40 | 38 | saiu |
| fazia o rollback pelos sinais | 39 | 40 | saiu |

A noite vencida de quem sabe o caminho tem mediana de 624 s (de 496 a 856). As diferenças de uma ou duas noites são do tamanho do acaso.

## 4. Desempenho

Só se desenha o andar de quem olha. Sem janela, 8 s por medida, duas vezes cada, alternando os dois programas:

| Cena | antes | com os dois andares |
| --- | --- | --- |
| com o monstro, mediana | 20,1 e 20,1 ms | 17,4 e 17,3 ms |
| com o monstro, 99% | 25,6 e 25,4 ms | 23,3 e 22,7 ms |
| parado, mediana | 17,6 e 17,6 ms | 17,8 e 18,0 ms |
| parado, 99% | 20,3 e 20,1 ms | 20,7 e 19,9 ms |

O andar novo não pesou no quadro. Os tempos sem janela não são os do jogo aberto: só servem para comparar. A cena com o monstro ficou mais rápida, mas não investiguei por quê; não conto como ganho.

Memória no jogo aberto: de cerca de 950–985 MB para 980–1040 MB. As coisas no mundo foram de 2864 para 4085.

As duas medidas são da estrutura, antes de tirar o enigma.

## 5. Fotos

Olhei uma a uma as de cada sala nova, dos corredores e das duas escadas; aqui estão reunidas em folhas.

- `salas-diretoria.jpg`, `salas-miolo.jpg`, `salas-fundos.jpg`
- `escada-interna.jpg`, `escada-servico.jpg`, `escada-servico-ele.jpg`
- `folha-de-cima.png`: a planta de papel
- `sem-enigma-salas.jpg`, `sem-enigma-fim-e-falhas.jpg`

## 6. Para o dono ver jogando

- Na descida, o monstro passa bem na frente da câmera parada da escada.
- O andar de cima está vazio e escuro. Falta dizer se o tom agrada sem nada nele.
- O som abafado pela laje foi medido, e não ouvido.

## 7. O que falta, da fase de conteúdo

- As portas de cima que pedirão crachá ou chave estão livres, menos a do meio. A da escada de serviço também: a planta aprovada diz "chave de serviço".
- A porta do meio ainda não tem o visor de vidro da planta. Ele é da cena da primeira aparição.
- Enigma, papéis e itens de cima.

## 8. Verificação

`./test.sh --tudo` passou nas duas etapas: 84 + 659 testes com a estrutura, 83 + 645 sem o enigma. O clippy está limpo. O executável está em `bevy/target/release/deploy-de-sexta-bevy`.
