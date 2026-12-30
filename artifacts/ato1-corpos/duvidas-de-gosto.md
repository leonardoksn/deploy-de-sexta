# Dúvidas de gosto: corpos do ato 1

O recado de separar cada escolha num commit chegou depois de tudo gravado. Estas estão juntas em dois commits: a criatura
em `0195211` e as etapas em `1022133`. Por isso digo também o que mudar para desfazer só uma.

| Dúvida | O que escolhi | Para desfazer só isso |
| --- | --- | --- |
| A etapa 2 deve se notar de longe? | Discreta: manto rasgado, solto do pulso, braços à mostra. | Refazer `manto_2` em `gerador/demonio.py` |
| Como os chifres chegam ao teto, a 4,2 m? | Outro par, de 1,5 m, para cima, e o corpo 12% maior. | Tamanho: `GROWN = 1.0` em `bevy/src/etapas.rs`. Chifres: a linha `chifres_4` da tabela |
| Os chifres da etapa 3 crescem para onde? | Para a frente, saindo das pontas que já existiam. | A linha `chifres_3` da tabela |
| O corpo se curva só no corredor ou sempre? | Sempre, da etapa 3 em diante; na 4 ele anda ereto e só se curva na porta. | As linhas `parado_3` e `andando_3` da tabela |
| Que uniforme a criatura veste? | Camisa clara e avental verde, sujos, com crachá em branco. | As cores estão em `gerador/criatura.py` |
| O pano morto se parece com o pano que ainda levanta? | Quase igual, só mais raso e sem os dedos. | A pose `empty` em `gerador/criatura.py` |
