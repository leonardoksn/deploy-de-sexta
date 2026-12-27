# Tarefa `celular`: smartphone com interface gráfica de PS1 e mouse

Pasta deste relato: `artifacts/celular-ps1/`. A pasta `artifacts/celular/` já existia no repositório, de uma
tarefa antiga, e ficou como estava (ver "Tropeço" no fim).

## O que mudou

O aparelho continua do mesmo tamanho e no mesmo lugar, mas a tela deixou de ser texto de terminal.

- **Aparelho**: placa fina de cantos redondos em volta da tela, com a câmera frontal e a fenda do alto-falante
  no topo. É pintada junto com a tela, numa figura só.
- **Barra de estado**: hora, `SEM REDE`, bateria em quatro blocos sem número (vermelhos no fim da carga) e um
  envelope quando há mensagem por ler (pisca se era urgente, como antes).
- **Tela inicial**: relógio grande, "sexta-feira", o nome da empresa discreto (vem de `nomes.cfg`, não está
  escrito no código), papel de parede em cinco faixas com pontilhado e três ícones em bloco com moldura em
  relevo: Fazer, Mensagens (com o aviso vermelho e a contagem das novas) e Lanterna.
- **Aplicativos**: cada um abre numa janela com barra de título em relevo e o botão Voltar embaixo.
  - **Fazer**: os objetivos reais (`objective_entries`), uma caixinha por linha, cheia e verde no que está
    feito, e em amarelo o passo de agora e as portas trancadas.
  - **Mensagens**: as mensagens reais em cartões, com remetente, hora de chegada e a etiqueta `NOVA`; a mais
    nova primeiro, com a rolagem que já existia.
  - **Lanterna**: um botão que faz o mesmo que a tecla `F`.
- **Cursor de seleção**: moldura amarela que pisca em volta do item escolhido; o nome do ícone fica amarelo.
- **Pistas saiu do celular**: `PhonePage::Clues` não existe mais, e o aparelho não abre mais na pista do painel
  ao lado. Os dados de pistas lidas, `clue_text`, `clue_jotting` e `clue_card` (o papel ao lado do painel) estão
  intactos.

### Entrada

| | |
|---|---|
| Tab | tira e guarda, como antes |
| Setas (as quatro) | escolhem; nas listas, cima e baixo rolam |
| `E` ou Enter | abrem o escolhido |
| Esc | volta; da tela inicial, guarda o aparelho; só depois pausa |
| Mouse | cursor próprio (a mão dos painéis), o que está sob ele fica escolhido, o clique abre; nas listas há duas setas de rolar que só o mouse usa |

O mouse só vale enquanto o aparelho está diante dos olhos; guardado, volta a ser de quem joga. O clique no
aparelho não atira nem arremessa, nem no confronto.

O que já valia continua: anda-se devagar, sem correr, com o tempo de tirar e guardar e a luz da tela. O jogo
não pausa.

## Decisões de desenho (tomei e segui)

1. **Tela de 180 por 220 pontos, um ponto por pixel da imagem** (era 144 por 176 ampliada em 1,25). O tamanho
   do aparelho na tela é o mesmo. Assim a grade do celular é a mesma dos painéis e do resto da interface, sem
   pixel de tamanho quebrado, e "Mensagens" cabe embaixo do ícone. As letras ficaram do tamanho das do resto do
   jogo (antes eram um quarto maiores).
2. **A tela inteira é pintada em memória e passa pelo `coarse.rs`**, como os painéis: 15 bits de cor,
   pontilhado, nenhuma beirada macia. As letras são as do jogo, carimbadas ponto a ponto, e não mais as lisas
   da interface. Ficam guardadas quatro figuras (as duas do cursor que pisca e as de antes), então só se pinta
   quando algo muda.
3. **Com o aparelho diante dos olhos o `E` é da tela.** Antes o `E` usava o que estava à frente e guardava o
   celular (ou abria porta com a outra mão). Agora, para usar algo do andar, guarda-se o aparelho (Tab ou Esc).
   O aviso de `[E]` some enquanto ele está na mão, para não mentir.
4. **O Espaço e o clique não passam mais de página.** Não há mais páginas em roda; o clique agora aponta.
5. **O aparelho sempre sai do bolso na tela inicial**, já com o ícone de Mensagens escolhido se há mensagem
   por ler; senão, com o Fazer. Ver os objetivos custa um `E` a mais do que antes.
6. **Botão da lanterna**: com o aparelho na mão a lanterna continua apagada (regra que já valia). "Acender"
   faz o que a tecla faz: guarda o aparelho e a luz acende com a mão livre. Se ela estava acesa ao tirar o
   aparelho, o botão mostra "Acesa. Apagar?" e deixa-a apagada para quando ele for guardado.
7. **Sujeira**: manchas, linhas de varredura e beiradas mais escuras sobre o vidro, antes do rebaixamento.

## Fotos

Antes e depois lado a lado: `antes-e-depois.png`. Protótipo aprovado, para comparar: `prototipo.png`.

Em `depois/` (Bevy, 1280x720). Olhei em tamanho cheio as de tela inicial, mouse, Fazer, Mensagens, Lanterna e
mensagem chegando; as outras nove (`82-celular-0/1/2/4/5`, `c-fazer-vazia`, `c-fazer-2`, `89-notas` e a do
teclado) conferi numa folha a meio tamanho.

| Foto | O que mostra |
|---|---|
| `c-inicio` | tela inicial, Fazer escolhido |
| `c-inicio-teclado-na-lanterna` | seleção por teclado |
| `c-inicio-mouse-nas-mensagens` | cursor do mouse sobre um ícone, com o realce |
| `c-inicio-com-mensagem-nova` | aviso vermelho no ícone e envelope na barra |
| `c-fazer-vazia`, `c-fazer-0`, `-2`, `-4` | Fazer no começo da noite e com a noite andada, rolando |
| `c-fazer-mouse-na-seta` | mouse sobre a seta de rolar |
| `c-mensagens-vazia`, `c-mensagens`, `c-mensagens-1` | cartões, hora, etiqueta `NOVA`, rolagem |
| `c-lanterna-vazia`, `c-lanterna-acesa` | o botão nos dois estados |
| `c-chega-na-tela-inicial`, `c-chega-nas-mensagens` | mensagem chegando com ele na mão |
| `82-celular-0` a `-5` | o aparelho subindo do bolso: até a metade do caminho é uma placa escura, e a tela acende ao virar para o rosto |
| `89-notas`, `89-notas-e-mensagem` | cenas antigas que ainda usam o aparelho |

Cenas de foto que saíram, por mostrarem pistas no celular: `c-pagina-pistas-*`, `c-pista-no-celular-*`,
`93-pistas-no-celular`, `99-pistas-lidas-a/b`. `c-chega-nos-objetivos` virou `c-chega-na-tela-inicial`.

## Testes rápidos

- `rust/`: `./test.sh` (testes e clippy `-D warnings`): **502 passaram, 0 falharam**, 30 ignorados (os lentos).
- `bevy/`: `cargo test --release --workspace`: **62 + 512 passaram, 0 falharam**, 30 ignorados.
- `bevy/`: `cargo clippy --release --workspace --all-targets -- -D warnings`: limpo.

Testes novos: os três aplicativos e as setas em roda; `E` abre e Voltar devolve ao mesmo ícone; o `E` é da
tela; o botão da lanterna; o aparelho sai na tela inicial com a mensagem nova escolhida; o mouse escolhe e
clica em quatro formas de janela; o clique não atira; Esc volta uma tela e depois guarda; Enter e setas para
os lados; cada lugar da tela cabe nela. O teste das camadas agora cobre a tela inicial, a lanterna e o cursor.

Testes ajustados ou retirados: os que contavam três páginas com Pistas, o que conferia a página de pistas e os
dois que esperavam o aparelho abrir na pista do painel.

## Pendências e o que não foi verificado

- **A raylib não foi vista na tela.** Ela compila, passa nos testes e usa o mesmo código de pintura e de
  entrada, mas tirar fotos dela abre uma janela na área de trabalho, e não há `xvfb` instalado (nada baixado de
  fora). Na raylib a borda do aparelho continua sendo a malha 3D de antes: a figura pintada é cortada no vidro.
- **Não joguei com mouse de verdade.** O mouse foi conferido por teste (clique e realce em quatro formas de
  janela) e pela foto com o cursor, não numa partida com a mão no mouse.
- **Aviso com texto velho**: `rust/src/world/office.rs:431` ainda diz "O que você ler pelo andar fica guardado
  no celular." Passa a ser falso com esta entrega; deixei para o `inventario`, que decide onde os papéis moram.
  O mesmo no comentário de `puzzles.rs:69`.
- A suíte lenta e a junção ficaram com a coordenação, como combinado.

## Arquivos de território alheio tocados (o mínimo)

- `rust/src/world/player.rs`: três linhas em `prompt()`, para o aviso de `[E]` sumir com o aparelho na mão.
- `rust/src/world/speech.rs`: campo `read_at` (a hora em que cada mensagem chegou), para o cartão ter hora.
- `rust/src/game/session.rs`: dois campos em `Input` (`side`, `margin`), o Esc do celular em `advance`,
  `hand_on_phone` e `catches_pointer`. **O `inventario` deve mexer nos mesmos pontos** (Esc e ponteiro):
  conflito provável e pequeno na junção.
- `rust/src/gfx/interface.rs`: um campo em `Interface` e uma chamada no fim de `draw_hud` (o cursor).
- `rust/src/gfx/rl.rs` e `bevy/nucleo/src/gfx/rl.rs`: `Owner::Phone(u8)`.
- `rust/src/game/tools.rs`: as cenas de foto do celular; saíram as de pistas no celular.
- `rust/src/game/session_tests.rs`: uma asserção (o Espaço já não passa de página).
- `rust/README.md`: a linha da tecla Tab.
- `bevy/src/interface.rs`: a borda do aparelho em volta do vidro, e o tamanho da janela dito ao núcleo.
- `bevy/src/entrada.rs` e `rust/src/game/window.rs`: os dois campos novos de `Input`.

Não toquei em `pack.rs`, `papers.rs`, `sheets.rs` nem nos arquivos dos painéis: o cursor reaproveita
`paint_hand()` de `objects.rs` sem mudar nada lá.

Removido de `phone_pages.rs`, por ficar sem uso: `clue_entries` (a lista de pistas da página antiga) e
`turn_to_panel_clue`. Quem precisar da lista monta com `CLUES`, `puzzles.has_read` e `clue_text`.

## Tropeço

As primeiras fotos foram gravadas em `artifacts/celular/`, sem eu ver que a pasta já existia e tinha arquivos
no repositório; cinco fotos antigas foram sobrescritas. Restaurei-as com `git checkout`, movi as minhas para
`artifacts/celular-ps1/` e conferi que `artifacts/celular/` voltou ao estado do commit.
