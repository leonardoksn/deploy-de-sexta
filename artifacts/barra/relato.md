# Pé de cabra nas duas mãos e fôlego (2027-01-02)

## Causa da barra duplicada
Eram dois desenhos: uma barra solta na palma (`vitrine.rs`) e a do boneco (`gestos.rs`). No fim do golpe a solta voltava na
hora, e a do boneco ficava enquanto o braço descia: duas cruzadas (ver `antes-golpe.png`, quarta linha). Andando, a solta
apontava para dentro da perna. A solta saiu; só existe a do boneco.

## Como foi conferido
- Filme quadro a quadro: `filmar.sh` (usa `DEPLOY_FILME=1`), `tira.sh`, `depois.mp4`, `depois-*.png`.
- Corte de malha: `bevy/modelos/gerador/medir_barra.py`, 0 quadros cortando em todos os passos, golpes, guarda e bloqueio.
  As misturas entre duas poses só foram vistas no filme.
- `./bevy/test.sh` verde. Fuga (11 testes lentos `escape_`): passam com 6 s e com 12 s; quem foge escapa 59% (era 58%).

## Fora
- Sem som de ofegar contínuo: há só a tomada de ar ao acabar o fôlego (`out_of_breath`) e a respiração de ferido.
- Em ação (crachá, chave, gaveta...), curativo, celular na tela e esconderijo, a barra some, como antes nas ações.
- Com a barra na mão, o celular da lanterna não aparece erguido: as duas mãos estão ocupadas.
- Ninguém jogou na janela.
