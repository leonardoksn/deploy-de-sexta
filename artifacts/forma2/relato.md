# A segunda forma do monstro

## O que está pronto

- **A forma 2**, em `bevy/modelos/vilao_2.glb`: 2.168 triângulos, feita só em código. Custou zero. O desenho do dono não
  foi enviado a lugar nenhum; medi nele as proporções e os tons.
- **A forma 1 não mudou.** O corpo é igual ao de antes, ponto por ponto, e 28 das 31 animações também. Mudaram três, que
  a partida ainda não usa: `crescendo` (refeita), `arrombando` e `refazendo` (ajuste pequeno, eram da etapa 4).
- **As duas formas no jogo.** Saíram os mantos, os chifres e as dez animações das etapas 2, 3 e 4. O arquivo da forma 1
  caiu de 3,1 MB para 2,2 MB.
- **A troca, em 3 s:** ele para, se encolhe e se cobre; em 1,2 s o corpo novo toma o lugar; ele cresce e o manto se abre.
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
- **Saia:** a cintura é reta e larga demais dos lados; no desenho ela acompanha o quadril.
- **Pose:** no desenho uma perna avança e o casco vira para fora. A minha está quase reta, com os cascos para a frente.
- **Mãos:** um pouco maiores, e os dedos menos curvos.
- **Segundo chifre do perfil:** no desenho, o chifre de trás é fino e quebrado, e não combina com a frente nem com as
  costas. Fiz os dois iguais.

## Testes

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
- Na varredura, a garra da forma 2 vai 0,64 m mais longe do que a da forma 1, e a regra continua a mesma.
- No golpe da porta, a garra pode cruzar a verga em 5 cm por uma pose.
- Ao se arrastar, as canelas entram 10 cm no chão. Em algumas poses agachadas, a barra do manto e a perna se atravessam.
- Vi a forma 2 só em fotos. Não a vi numa partida, em movimento, nem medi se pesa mais.
