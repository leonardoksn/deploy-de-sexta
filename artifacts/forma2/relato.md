# A segunda forma do monstro

## O que está pronto

- **A forma 2**, em `bevy/modelos/vilao_2.glb`: 2.632 triângulos com o casulo da troca, feita só em código. Custou zero. O desenho do dono não
  foi enviado a lugar nenhum; medi nele as proporções e os tons.
- **A forma 1 não mudou.** O corpo é igual ao de antes, ponto por ponto, e 28 das 31 animações também. Mudaram três, que
  a partida ainda não usa: `crescendo` (refeita), `arrombando` e `refazendo` (ajuste pequeno, eram da etapa 4).
- **As duas formas no jogo.** Saíram os mantos, os chifres e as dez animações das etapas 2, 3 e 4. O arquivo da forma 1
  caiu de 3,1 MB para 2,2 MB.
- **A troca, em 3 s:** o manto sai das costas, fecha-se sobre ele, incha e se rasga de cima a baixo; o corpo novo sai crescendo.
- **As 31 animações valem nas duas formas.** Na forma 2, nas animações em pé, a pata pisa no chão. Na porta ele se
  curva: 2,37 m no máximo, numa porta de 2,60 m. Com o braço erguido chega a 3,85 m, sob o teto de 4,2 m.

## Ver a troca

`DEPLOY_ETAPA=2 DEPLOY_POSE=crescendo bevy/target/release/deploy-de-sexta-bevy fotos pasta m-troca`

São 37 fotos, 12 por segundo. O que falta para a partida fazê-la sozinha está em `nota.md`.

## Fotos

Em `fotos/`: `as-duas-frente-perfil-costas.png` (lanterna e escuro; forma 1 em cima), `as-duas-corredor-porta-escala.png`,
`as-duas-ao-lado-do-jogador.png`, `troca-em-quadros.png` e `forma-2-folha.png`. As 37 fotos da troca, inteiras, ficam na
pasta `troca/`, só no disco: o comando acima as refaz.

**A folha ao lado do desenho do dono está só neste computador**, em `artifacts/forma2/forma2-ao-lado-da-imagem.png`, com a
cópia do desenho. Não as pus no git: no próximo envio iriam para o GitHub.

## Onde não ficou fiel ao desenho

- **Tom:** a pele e a saia estão mais escuras do que no desenho, de propósito (veja `duvidas-de-gosto.md`). A cabeça é
  onde mais se nota: no desenho ela é a parte clara.
- **Relevo:** no desenho o peito, os ombros e os joelhos têm mais volume pintado. Os meus são mais lisos.
- **Manto:** os rasgos do desenho são poucos e largos. Os meus são mais finos, e as pontas parecem fios.
- **Cascos:** claros no desenho; escureci-os porque, no escuro, pareciam soltos no chão.
- **Pose:** no desenho uma perna avança e o casco vira para fora. A minha está quase reta, com os cascos para a frente.
- **Mãos:** os dedos são menos curvos.
- **Segundo chifre do perfil:** no desenho, o chifre de trás é fino e quebrado, e não combina com a frente nem com as
  costas. Fiz os dois iguais.

## Os sete acertos pedidos depois do filme

| Pedido | O que mudou |
| --- | --- |
| 1 e 2. A troca parecia um corte | O manto fecha-se inteiro em 0,95 s, a troca é lá dentro em 1,2 s, e ele se rasga a partir de 1,3 s. O gerador recusa o arquivo se alguma parte dele sair mais de 2 cm do pano nesses quadros. Os chifres, a cor e as mãos não vão de um valor ao outro: a mudança fica escondida |
| 3. Braços congelados e depois em duas poses | Quase não param, e descem em 0,8 s na mesma marcha, uma pose nova a cada 1/12 s |
| 4. Fim do golpe sem recuperação | Era uma pose com o braço no alto. Agora ele se solta e se ergue arrastando a garra. Só na forma 2 |
| 5. Patas soltas no chão | Canelas mais claras e cascos mais escuros na forma 2. O corpo da forma 1 não muda, por ordem do dono: nela as patas ainda parecem soltas |
| 6. Fenda flutuando | Ela saltava do rosto; agora fica no fundo de um corte com beira, e o rosto tem um pouco de luz própria. No escuro total, de perfil, ainda se vê um ponto vermelho |
| 7. Parado e imóvel | Respira fundo e balança, num laço de 3,2 s, nas duas formas |

Da fidelidade: cintura mais fina, peito mais em quilha, saia mais justa em cima, mãos 10% menores. As pernas continuam retas.

Conferi filmando de novo com o mesmo programa do filme. `fotos/fim-do-golpe-antes-e-depois.png` mostra o item 4 (antes em cima);
`troca-em-quadros.png` e as duas folhas são novas. `forma-2-ao-lado-do-jogador.png` também é nova. As outras fotos, `as-duas-corredor-porta-escala.png`,
`as-duas-ao-lado-do-jogador.png` e as soltas, são de antes destes acertos. A lanterna ao lado do jogador continua a pegar só a barriga e as mãos: isso é da luz.

## Segunda rodada: o casulo e os gestos

| Pedido | O que mudou |
| --- | --- |
| Casulo parecia uma caixa | O pano agora é calculado sobre os dois corpos encolhidos: capuz baixo para a frente, ombro mais alto de um lado, costas curvas. Fechado, tem 2,0 m de altura e 1,3 m de largura. Os chifres marcam só de leve |
| O rasgo ia e voltava | Um só: abre no peito, cresce sem voltar, irregular, e ele sai por ali, com as mãos primeiro |
| Fechava em três poses | Fecha em oito |
| Restos sumiam em um ou dois quadros | O pano velho cai atrás dele em 0,6 s, fica no chão e some em 0,5 s |
| Braços parados no alto | Não param mais: do alto já começam a descer |
| Ponto vermelho de perfil | Fenda mais funda e rosto com um pouco mais de luz. Na forma 2, sumiu na foto de perfil no escuro. Na forma 1 continua: não mexi no corpo dela |
| Respiração leve demais | Peito, braços e manto se mexem mais, nas duas formas |

Achei também um defeito antigo: manchas escuras quadradas no casulo. Era luz calculada numa pose achatada; corrigido.

Os cinco gestos pedidos estão feitos, incluídos os dois "se sobrar". Nomes, tempos e alcances em `nota.md`; fotos em
`fotos/gesto-*.png`. O casulo tem agora 864 triângulos (tinha 384), e o arquivo da forma 2, 2,87 MB (tinha 2,41 MB).

Não está feito: a tira que derruba a luminária no teto de 6,4 m; a criatura e o portão nas mãos dele; nada foi ligado às regras.
Os gestos foram vistos em fotos, no escritório, e não no mercado nem em partida.

## Terceira rodada: o casulo de frente e os quatro gestos em pé

| Pedido | O que mudou |
| --- | --- |
| De frente, uma tampa de caixão | A largura vinha dos chifres da forma 1, de lado a lado. Agora ele gira e inclina a cabeça ao se encolher, e o pano tem um cume só, fora do meio, e escorre até o chão do outro lado. Não há mais ombros. A barra é irregular |
| Meio segundo parado | Empurrões de dentro correm pelo pano, em cada lado no seu tempo, e o cume balança. A costura não abre antes da hora |
| O pano velho sumia de frente | A metade esquerda desaba para o lado, o topo primeiro, e é vista por cerca de meio segundo |
| Cravando | A descida passou de 0,13 s para 0,3 s, com o corpo tombando antes dos braços. Com as garras presas, os ombros forçam para um lado e para o outro e a cabeça sobe devagar |
| Lâmpada | Olha para cima, abaixa-se um pouco, e o braço abre para o lado e sobe em arco, em 0,9 s. Agarra na ponta dos cascos |
| Portão | Três trancos com meio segundo entre eles; em cada parada a folha cede um pouco |
| Rasgando | Mãos separadas, uma mais alta, e dedos abertos |
| Os fins iguais | Cada um tem o seu (tabela em `nota.md`) |

A corrida no chão não mudou. Na forma 1 só mudou `crescendo`; o corpo e os golpes são os mesmos.

**A lâmpada continua a não chegar ao teto de 4,2 m.** Cheguei a esticá-lo até 4,37 m, mas as patas saíam do chão. Com uma pata
no piso, a garra vai a 4,03 m. O jogo deve pendurar a luminária a 4,0 m.

De frente, a parte de baixo do casulo e o pano já no chão ficam fora do facho da lanterna: quase não se veem. Os quatro gestos
foram vistos por mim em fotos, a 6 por segundo, no escritório; a troca, em filme, de frente e de três quartos.

## Testes

Na terceira rodada, com os arquivos finais: Bevy, 90 de 90. O teste longo do robô (24 minutos) passou à parte e começou com os
corpos de antes do último acerto do casulo; não o repeti. Clippy sem avisos. Não repeti os das regras: nada mudou em `rust/`.

Na segunda rodada, com os arquivos finais: Bevy, 90 de 91 na suíte completa. O que falhou procurava os gestos novos no arquivo
da forma 1; corrigi o teste, e ele passou sozinho depois. Clippy sem avisos. Não repeti os das regras: nada mudou em `rust/`.

Depois dos acertos: Bevy, 91 de 91; clippy sem avisos. Os corpos ganharam um último retoque (o pano que se mexe na troca) com
essa rodada em curso; por isso repeti com eles os 16 testes das formas e dos personagens, e passaram. Não repeti os 679 das
regras: nada mudou em `rust/`.

Antes deles:

- Rodei os comandos do `./test.sh --tudo`, com os dois pacotes ao mesmo tempo, e não o script em si. Bevy: 91 de 91.
  Regras: **677 de 679**. Clippy sem avisos.
- **As duas falhas já existem em `terceira-pessoa` (7c4df34).** Rodei cada uma com as regras de lá, sem nada meu, e deram
  os mesmos números. São de regra, e não mexi:
  - `escape_running_out_of_sight_works_without_any_hiding_place`: quem só corre escapa em 53,4% das vezes; o teste pede 55%.
  - `robot_never_stands_stuck_in_72_nights`: na noite 34, o robô não acaba em 20 minutos; estava indo para a saída.
- Os testes rodaram com o corpo já escurecido, que é o do último commit.

## O que não está feito ou provado

- **A partida ainda não chama a troca.** Isso é do agente do combate.
- **O tiro no rosto da forma 2 não acerta:** a caixa da regra tem 2,05 m, e a cabeça fica acima. Também é da regra.
- Na varredura, a garra da forma 2 vai 0,59 m mais longe do que a da forma 1, e a regra continua a mesma.
- No golpe da porta, a garra pode cruzar a verga em 5 cm por uma pose.
- Ao se arrastar, as canelas entram 10 cm no chão. Em algumas poses agachadas, a barra do manto e a perna se atravessam.
- Vi a forma 2 só em fotos. Não a vi numa partida, em movimento, nem medi se pesa mais.
