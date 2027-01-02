# Segundo andar: proposta para pensar junto

**Qual andar assumi:** o de cima, aonde se chega pelas duas escadas (o jogo o chama de "2º andar" na mensagem da tarefa 0001). O mercado, que é o ato 2, ficou de fora. Nada dele foi mudado.

## Hoje

![planta de hoje](planta-hoje.png)

| | 2º andar | térreo |
| --- | --- | --- |
| Móveis | 43 | 429 |
| Móveis por 100 m² | 1,6 | 14,2 |
| Esconderijos | 0 | 19 |

Conto como móvel cada peça solta; porta, lâmpada, leitor, papel e os detalhes das cenas de exame (como os da Casa de máquinas) ficam de fora.

- **8 dos 17 cômodos não têm um móvel:** Copiadora, Móveis parados, Conselho, Mostruário, Treinamento, Ambulatório, Espera e Casa de máquinas. Os 6 corredores também estão nus.
- **Móveis por sala:** Data center 8; Vigilância 6; Arquivo morto, Estoque e Almoxarifado 5; Financeiro e Diretoria 4; Backups e Manutenção 3; as outras 0.
- **Peças iguais:** dos 43, 9 são a mesma estante, 7 o mesmo servidor, 6 o mesmo arquivo de aço, 3 o mesmo computador lado a lado e 3 a mesma TV.
- Há poucos pisos e paredes, e as portas de madeira são iguais: de dentro, uma sala vazia não se distingue da outra.

Fotos (duas por cômodo, clareadas para dar para ver): [1](salas-hoje-1.jpg) · [2](salas-hoje-2.jpg) · [3](salas-hoje-3.jpg) · [corredores](salas-hoje-4-corredores.jpg)

## Ideia

Cada sala responde "quem trabalhava aqui e o que fazia na sexta às 21:47, quando o sistema parou?".

![planta da proposta](planta-proposta.png)

Marcas: **(há)** já existe no repositório; **(código)** modelar em código.

| Sala | Função e história | Sinal da sexta | Móveis e objetos |
| --- | --- | --- | --- |
| Financeiro | Fechava a folha | Calendário com a sexta circulada, marmita aberta | mesas, cadeiras, arquivos (há); cofre, calculadoras (código) |
| Conselho | Aprovou a mudança do sistema | TV parada no slide "migração 100% segura" | mesa longa, 10 cadeiras, TV (há) |
| Diretoria | Quem mandou subir e foi embora | Fone fora do gancho, mala esquecida | sofá, telefone, mesa (há); mala (código) |
| Copiadora | Imprimia o plano de volta | 200 cópias que ninguém pegou, papel preso | copiadora, guilhotina (código); caixas e papel (há) |
| Móveis parados | Sobra de mudanças | Um canto limpo com cobertor: alguém dormia ali | cadeiras empilhadas, mesas viradas (há); lençol (código) |
| Mostruário | Loja de mentira para mostrar o sistema ao cliente | Telas ainda em "demonstração" | gôndolas e caixas do mercado, totem (há): liga ao ato 2 |
| Treinamento | Ensinava o sistema a quem chegava | Quadro: "deploy nunca na sexta", riscado | 12 mesas, computadores (há); quadro e texto (código) |
| Ambulatório | Atendeu alguém nessa noite | Ficha das 22:10 sem saída | macas, biombo (código); armário (há) |
| Espera | Recebia visitas | Crachá de visitante, relógio parado | sofás, bebedouro (há); revistas, relógio (código) |
| Estoque de TI | Troca de máquinas (a foto fica) | Etiquetas "descartar" | estantes, computadores, caixotes (há) |
| Data center antigo | A máquina e a luta: centro livre | Cabos velhos, post-its de onze anos | só detalhe nas bordas (código) |
| Backups | Os discos (ficam) | Caderno: o último backup que deu certo | bancada, fitas (há); caderno (código) |
| Arquivo morto | Labirinto de papel | Uma fileira derrubada | mais estantes, caixas (há) |
| Vigilância | Posto do vigilante | Rádio ligado, café, escala do turno | sofá, cadeira (há); rádio (código) |
| Casa de máquinas | Ar e bombas | Registro de manutenção adiada | máquina de frio do mercado (há); bombas, dutos (código) |
| Almoxarifado | Recebia compras | Servidor novo ainda na caixa, pedido de meses atrás | estantes, caixas (há) |
| Manutenção | Consertava o que caía (ordem de serviço fica) | Ferramentas largadas no meio | bancada (há); painel de ferramentas, escada (código) |
| Corredores | Circulação | Mural, quadro de avisos, carrinho largado | carrinho, placas (há); mural (código) |

**Asset externo:** nenhum é preciso. Tudo é código ou reaproveitamento, o que mantém o visual. Se algum objeto ficar ruim em caixas (maca, copiadora), procuro um modelo CC0 ou CC BY só para ele.

## Impacto

- **Planta:** paredes, portas, nomes e escadas não mudam. Mudam só móveis e objetos.
- **Mapa aprovado:** continua valendo; os testes comparam salas, paredes e portas, não os móveis.
- **Pistas:** cartão, escala, ordem de serviço, foto, caixa, discos, gavetas, arma e munição ficam onde estão. Os sinais novos são cenário, sem enigma novo. É preciso cuidar para não parecerem pista nem tapar as que existem.
- **Perseguição:** é o maior efeito. Com móveis e 11 esconderijos, fugir lá em cima fica mais fácil. A ronda dele, os pontos dos inimigos menores e as portas têm de ficar livres, e a suíte completa (`--tudo`) tem de medir o equilíbrio.
- **Desempenho:** peça repetida custa pouco; cada modelo novo custa um pouco. Medir com `DEPLOY_ANDAR=1`.

## Esforço em partes

1. **Diretoria e serviços** (Financeiro, Conselho, Diretoria, Copiadora, Móveis parados): médio, quase só reaproveito. Serve de amostra para o dono jogar.
2. **Salas grandes** (Mostruário, Treinamento, Espera, Ambulatório): médio.
3. **Fundos** (Arquivo, Vigilância, Casa de máquinas, Almoxarifado, Manutenção, Estoque, Backups, Data center): médio a grande, porque há pistas e gavetas no meio.
4. **Corredores, variação de piso e parede:** pequeno.
5. **Esconderijos e equilíbrio:** médio; vai por último, com os móveis no lugar.

## Perguntas para você

1. O andar de cima deve continuar sendo respiro, com espaço para correr, ou virar um lugar apertado e perigoso como o térreo?
2. A história da sexta por sala (reunião que aprovou, diretor que saiu, alguém atendido no ambulatório) combina com o que você imagina, ou há outra coisa que aconteceu ali?
3. Começo pela parte 1 como amostra, para você jogar antes de eu fazer o resto?
