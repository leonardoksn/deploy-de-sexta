# Protótipo da escada e do segundo andar

O risco técnico caiu. Quem joga sobe e desce andando, o monstro vai atrás pelos dois lances, e o quadro custa o mesmo de antes. O que falta é conteúdo e algumas regras de combate na escada.

## O que existe

- A escada interna, 4 × 7 m, com porta em (16, −14), dois lances de 12 degraus e patamar. Embaixo ela abre ao lado dos armários, no lugar de um arquivo que era só cenário.
- Em cima: o corredor da diretoria inteiro (46 × 3 m), a copiadora e a sala dos móveis parados, vazias, com três portas que fecham uma volta.
- Nada de mobília, papéis, trancas ou objetivos novos. `mapa-aprovado.json` não mudou.

## Como funciona

As regras do jogo são todas em (x, z). Em vez de reescrevê-las com altura, o andar de cima fica no mesmo plano, 60 m a leste, e o bloco da escada existe nos dois lugares, igual. Quem passa do meio do patamar troca de cópia. O andar sai da posição. A altura só serve aos olhos, ao som e ao desenho. Tudo está em `rust/src/world/stairs.rs`.

| Assunto | Decisão |
| --- | --- |
| Caminho | a malha é uma só, com passagens no patamar; o A* mede a distância pela escada |
| Visão | entre os andares, só se os dois estão dentro da escada; paredes e laje barram |
| O que ele ouve | do outro andar, o som faz o caminho da escada e chega abafado |
| O que se ouve dele | os passos atravessam o teto, na posição real; o resto do outro andar fica mudo |
| Garra | ele não a ergue nos degraus; no saguão e no patamar, sim (regra da proposta) |
| Ronda | seis pontos em cima, a 6 m ou mais da porta, só depois que alguém subiu |
| Arremesso | o que cai nos degraus rola até o saguão de baixo |
| Câmera | cinco planos fixos escolhidos à mão; em terceira pessoa, o corte esconde a troca de cópia |
| Desenho e luz | só o andar de quem olha é desenhado e aceso |
| Salvamento | nenhum campo novo, então nada a classificar em `snapshot_tests.rs`; um teste salva no meio do lance e volta ao mesmo degrau |
| Planta de papel | continua só com o andar de baixo; não trava |

## Provas

- Suíte completa (`./test.sh --tudo`): 679 testes passaram, 80 do Bevy e 599 das regras. Nessa rodada o clippy parou em uma conversão inútil, dentro de um teste; corrigi, e depois disso o clippy e os 78 testes rápidos do Bevy passaram de novo.
- `stairs_tests.rs`: um robô sobe, dá a volta e desce sem salto de posição nem de altura; outro é perseguido escada acima e escada abaixo, e o monstro o vê de um lance ao outro.
- Fotos nesta pasta: `sobe.jpg`, `desce.jpg`, `em-cima.jpg`, `ele-sobe.jpg`, `ele-desce.jpg`, `escada-ele-no-patamar.png` e `primeira-pessoa.jpg`.

### Tempo de quadro

Mediana de 14 s em janela, rodadas alternadas, na cena `vilao` (andar de baixo). Os dados estão em `ritmo/`.

| Rodada | Antes | Depois |
| --- | --- | --- |
| 1 | 15,2 ms | 14,9 ms |
| 2 | 16,0 ms | 15,0 ms |

Sem janela, 28,0 e 27,5 ms antes; 28,2 e 30,3 ms depois. A segunda rodada de depois foi mais lenta e teve picos maiores (99% em 64 ms, contra 40). Não sei se é ruído: a máquina estava sem monitor e dividida com outros agentes.

Na cena nova `janela escada`, a mediana foi de 10,1 ms. Subindo, os segundos ficam entre 12 e 14 ms; no corredor vazio, em torno de 10. Quando o monstro se aproximou, houve quatro segundos entre 16 e 18 ms, com dois picos de cerca de 100 ms que não investiguei. O andar de cima mobiliado vai custar mais.

## O que foi difícil

- Tudo o que mede "ele até quem joga" supunha um plano só: golpe, mira, fala, chiado do celular, tensão, som e câmera. Foram umas quinze contas espalhadas.
- As câmeras fixas automáticas não servem para a escada. Um teste agora percorre os lances e cobra que quem joga apareça; ele achou três enquadramentos errados.
- As coisas arremessadas caíam dentro dos degraus. Só o teste lento pegou.

## O que está frágil

1. **Parar no meio do lance é seguro contra a garra.** É a regra aprovada, mas vira abrigo. Sugiro que ele golpeie nos degraus se alguém ficar ali mais de uns 3 s. O dono decide.
2. **Código novo que use `villain.at` e `player.at` direto erra na escada.** É preciso usar `him()`, `prey()` ou `gap_to_him()`, e nada obriga a isso.
3. **Um ponto antigo da ronda, (12, −14), fica a 4 m da porta de baixo.** A proposta pede 6. Não mexi, para não mudar as noites atuais.
4. **Os robôs que jogam a noite inteira não sabem trocar de andar.** Só o `Bot` dos testes sabe. Sem isso, a etapa de objetivos não tem prova automática.
5. **Em primeira pessoa, a troca reinicia a suavização da imagem por um quadro.** Só vi fotos paradas; falta alguém jogar e olhar.
6. **O monstro pode passar colado à lente** nos planos da escada. Assusta, mas tapa a tela por um instante.
7. **O confronto final na escada não foi testado**, embora a mira já conte a altura.
8. A escada está escura, e o som pelo teto só foi conferido na conta, não de ouvido.

## Quanto trabalho falta

Medido em relação a esta etapa:

| Etapa | Tamanho | Por quê |
| --- | --- | --- |
| Andar vazio inteiro | cerca de metade | zonas, paredes e portas são tabelas; o trabalho está nas câmeras das salas grandes, na ronda e nas lâmpadas |
| Mobília e trancas | de duas a três vezes | é a maior: 17 salas, esconderijos, disjuntores que hoje não cobrem o andar de cima, e o custo de quadro |
| Papéis e objetivos | de uma a duas vezes | a planta de papel com duas folhas, os robôs de noite inteira nos dois andares e o equilíbrio de novo |

Antes da mobília, eu ensinaria os robôs a trocar de andar e fecharia a regra da garra nos degraus.
