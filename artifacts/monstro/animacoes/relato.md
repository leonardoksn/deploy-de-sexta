# As animações e o acabamento do demônio

Tudo por código, Blender e textura: custo zero nesta rodada (o monstro continua em US$ 1,94). As folhas têm quatro quadros
de cada animação, tirados no jogo; as `antes-depois-*` comparam com a entrega anterior.

## Para ligar ao golpe

Os nomes são os que `clip_of` já pede no branch `leonardoksn/golpe`: juntando os dois, as quatro primeiras entram sozinhas.

| Animação | Quem pede | Dura | O que mostra |
| --- | --- | --- | --- |
| `erguendo` | `Raise` | 0,8 s | mão acima da cabeça já na primeira pose, manto aberto |
| `golpeando` | `Strike` | 0,9 s | o corpo avança 0,9 m e a garra chega a **2,25 m** na segunda pose; depois crava no piso |
| `presa` | `Stuck` | 1,0 s | dois puxões, solta em 0,6 s e volta ao lugar em 0,9 s |
| `levantando` | `Rise` | 1,9 s | do chão, de costas, até de pé |
| `erguendo_porta`, `golpeando_porta` | as mesmas, no vão de uma porta | 0,8 e 0,9 s | agachado, a garra a 2,52 m (a verga fica a 2,60); estocada até 2,28 m |
| `ferido` | `Hurt` | 1,0 s | o tranco vem na primeira pose |
| `ajoelhando` | `Kneel` | 2,0 s | um joelho e a mão no chão, e a cabeça volta a subir |
| `caindo` | `Fallen` | pelo passo | senta, cai de costas |
| `agarrando` | `Reach` | 4,0 s | abre o armário e enfia a cabeça |
| `abaixando` | `Stoop` | 4,0 s | olha embaixo da mesa para os dois lados |
| `encarando` | parado, desconfiado ou começando a perseguir | 1,5 s | o rosto vira, espera, e só então o corpo |
| `estreito`, `estreito_correndo` | andar e correr numa porta | pelo passo | braços e manto fechados |
| `arrastando` | **ninguém ainda** | pelo passo | de bruços, um braço de cada vez |
| `derrota` | **ninguém ainda** | 2,5 s | continua do golpe: ergue-se, chega perto e se curva sobre quem caiu |

- **`agarrando` mudou de sentido.** Era o braço erguido. No branch do golpe, `Reach` só acontece ao revistar armário.
- **`derrota`:** em `tick_downed` a regra pede `Strike`, e ele fica com a garra no piso. Falta uma postura para ela, e a
  noite acaba em 0,9 s: só aparece o começo, ele se erguendo. Curvar-se pede uns 2 s.
- **`arrastando`** também precisa de uma postura; o passo dela é o mesmo `stride`.
- **O avanço é só do desenho.** A regra não move o corpo. O jogo encurta o avanço se houver parede, porta fechada ou
  jogador na frente. Depois de um acerto ele volta 0,9 m em meio segundo, deslizando os pés: melhor a regra mover `at`.

## O acabamento

| Defeito | Agora |
| --- | --- |
| Peito que clareava | mais escuro, com fios que escorrem do pescoço ao umbigo |
| Forro limpo | manchas quase pretas; o vermelho do aviso continua |
| Pano da cintura liso | nove tiras rasgadas do manto sobre um fundo quase preto |
| Manto duro, pé que atravessava na corrida | dobra a meia altura (12 ossos, eram 7); na corrida nenhuma canela o atravessa mais |
| Mão erguida escura | garras cor de osso e luz própria fraca nas mãos |
| Trocas secas | 0,3 s de passagem, inclusive o manto na porta, que começa a fechar antes dela. Aviso, golpe e tiro entram de uma vez |
| Pés em cunha | três garras em cada pé |

São 2.540 triângulos (eram 2.386), com as mesmas texturas de 256 px. O arquivo foi de 0,8 para 1,6 MB, pelas animações.

**Luz azul do celular:** não se desenha. No escuro, os únicos pontos azuis das fotos são dois grãos de poeira. Nas regras ela
ainda existe, e é do agente `golpe`.

## O que ficou ruim

- **A 8 m o corpo lê menos que antes.** Escurecer o peito e sujar o forro custou isso. Chifres, fenda e garras seguram.
- **O manto ainda atravessa a perna** no golpe, na garra presa, ao se abaixar, ao se arrastar e, em poucos quadros, no andar.
- **Na porta o aviso é mais fraco:** pouco vermelho, porque não há largura para abrir o manto.
- **A pose do aviso quase não muda** entre a segunda pose e o golpe: lê-se cedo, mas fica estática.
- **De caído para rastejar** ele passa de costas a bruços em 0,3 s, sem rolar.
- **Os fios do peito** são regulares demais e de perto parecem listras.
- As mãos brilham um pouco no escuro, de perto.
- São poses escritas à mão: o peso do corpo é menos convincente que o do andar.

## Conferência

`./test.sh` passou: 76 + 555 testes, clippy sem aviso. Testes novos cobram que o arquivo tenha toda animação pedida, que a troca de
pose seja gradual menos no golpe e no tiro, e que o avanço não atravesse nada. **Não vi as animações em movimento nem
joguei:** olhei quadros parados. Não rodei `--tudo` nem testei junto com o branch do golpe.

Para refazer uma foto: `DEPLOY_POSE=erguendo:0.2 deploy-de-sexta-bevy fotos pasta m-golpe`.
