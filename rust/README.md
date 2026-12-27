# Deploy de Sexta em Rust

Port do jogo para Rust, com a raylib para janela, vídeo, teclado, mouse e placa de som. Partiu da versão Godot v0.4.1, mas o andar, a missão e o final já são outros, com gráficos no estilo do PlayStation 2, 30 quadros por segundo por padrão, menus que quase não usam o processador e um programa só, sem pasta de assets. A versão principal continua sendo a do Godot, na raiz do repositório; as diferenças estão no fim desta página.

## Versões

| O quê | Versão | Onde está fixada |
| --- | --- | --- |
| Rust | 1.101.0 | `rust-toolchain.toml` |
| Crates | nenhuma | `Cargo.toml` e `Cargo.lock` |
| raylib | 6.2, estática, Linux amd64 | SHA-256 `586bbc32f3596d439382b1c5dbc6c1c573eb7e1d00fe92be7d4deb116883720d` |

## Instalar

Testado só em Ubuntu 24.04 x86_64. Tudo fica em `~/.rustup`, `~/.cargo` e `~/.local`.

```sh
# Rust: baixe o instalador, leia e só então execute.
curl -fLo rustup-init.sh https://sh.rustup.rs
less rustup-init.sh
sh rustup-init.sh -y --profile minimal --default-toolchain 1.101.0 -c clippy -c rustfmt --no-modify-path

# raylib estática.
mkdir -p ~/.local/raylib/link && cd ~/.local/raylib
curl -fLO https://github.com/raysan5/raylib/releases/download/6.2/raylib-6.2_linux_amd64.tar.gz
echo "586bbc32f3596d439382b1c5dbc6c1c573eb7e1d00fe92be7d4deb116883720d  raylib-6.2_linux_amd64.tar.gz" | sha256sum -c
tar xzf raylib-6.2_linux_amd64.tar.gz
ln -s ../raylib-6.2_linux_amd64/lib/libraylib.a link/libraylib.a
# Dispensa o pacote libx11-dev: só falta o nome sem versão.
ln -s /usr/lib/x86_64-linux-gnu/libX11.so.6 link/libX11.so
```

O Rust chama o `cc` do sistema para ligar o programa (pacote `gcc` ou `clang`). `RAYLIB_LINK` troca a pasta dos dois links.

## Compilar, testar e rodar

Dentro de `rust/`:

```sh
. ./env.sh
cargo run --release   # joga
./test.sh             # testes rápidos e o clippy; sai com 0 se passarem
./test.sh --tudo      # também os lentos (partidas simuladas); rode antes de commitar
cargo test --locked escape_ -- --include-ignored --nocapture   # mede quantas fugas dão certo, antes e depois do novo equilíbrio
```

As opções ficam em `~/.config/deploy-de-sexta-rust/settings.cfg` (ou em `$XDG_CONFIG_HOME`, se for um caminho completo).

## Gráficos

Em **Opções**, no título ou na pausa, a troca vale na hora, sem fechar o jogo:

| Opção | Como é |
| --- | --- |
| Gráficos: automático (o padrão) | Alto quando há placa de vídeo, Leve quando o desenho é feito pelo processador. Se os quadros não se sustentarem, baixa a qualidade um degrau por vez; abaixo de 22 por segundo já na qualidade baixa, passa ao Leve. Um aviso conta o que mudou |
| Gráficos: Alto | sempre o visual novo: texturas de 512 pixels com relevo, móveis com mais polígonos, sombras suaves, reflexo no piso, poeira na luz e letras nítidas |
| Gráficos: Leve | sempre o visual antigo, de pixels grandes: 320x240 em 4:3, e mais pixels dos lados nas telas largas |
| Qualidade do Alto | baixa (640x480), média (960x720, o padrão) ou alta (1280x960), em 4:3; em 16:9, a média é 1280x720. Os textos ficam nítidos em todas |

O Alto mostra uma barra enquanto se prepara. Numa RX 6700 XT, a qualidade média passou de 1700 quadros por segundo sem limite, medida antes de a imagem preencher a tela inteira.

## Tela

O jogo abre na tela inteira e a imagem a preenche em qualquer proporção (4:3, 16:10, 16:9, 21:9), sem faixas e sem esticar: quanto mais larga a tela, mais se vê dos lados. O que se vê de cima a baixo é o mesmo em todas. Em **Opções**, "Tela" troca entre cheia e janela, e a janela pode ter o tamanho que você quiser.

Menus e mochila ficam no meio; bateria e munição, no canto de baixo à esquerda; o que está na mão (por 3,5 s, quando muda) e as mensagens, no de baixo à direita; avisos e objetivo, em cima. A conta toda está em `src/gfx/frame.rs`. Só há faixas em janelas mais largas que 4:1 ou mais altas que 1:2.

Quem já jogava volta a abrir na tela inteira uma vez, mesmo com uma opção antiga gravada: as versões anteriores gravavam "janela" também para quem nunca escolheu.

## Trocar os nomes

Os nomes da empresa, dos sistemas e das pessoas ficam em `src/names.cfg`. Para trocar sem compilar, copie esse arquivo como `nomes.cfg` para a pasta do programa e mude só as linhas que quiser. Os nomes mudam também nas falas. O arquivo pode estar em UTF-8, com ou sem BOM, ou em ANSI (Windows-1252).

## Pacote para Linux

```sh
./package.sh        # gera build/deploy-de-sexta-rust-linux.tar.gz
./test_package.sh   # extrai em outra pasta e joga no xvfb, com teclas e som falsos
```

O teste também abre a tela cheia em cinco proporções, muda o tamanho da janela, confere que a imagem enche tudo sem esticar e que o mouse acerta os menus, dá toques de tecla e de mouse de 5 ms, compara 1.800 imagens com e sem o descarte do que está atrás das paredes e troca os gráficos com o jogo aberto.

O sistema precisa ter:

| O quê | Quando |
| --- | --- |
| x86_64 e glibc 2.34 ou mais nova (Ubuntu 22.04, Debian 12, Fedora 35) | sempre |
| `libX11.so.6` (que traz libxcb, libXau e libXdmcp) e `libgcc_s.so.1` | ao abrir |
| `libGL.so.1` com OpenGL 3.3, `libXrandr.so.2`, `libXinerama.so.1`, `libXcursor.so.1`, `libXi.so.6` | carregadas ao criar a janela |
| `libpulse.so.0` ou `libasound.so.2` | para ter som; sem elas o jogo abre mudo |

A raylib pronta pediria a glibc 2.38 por causa de duas funções; `src/oldlibc.rs` pede as versões antigas delas. `package.sh` falha se outra função nova entrar.

## Windows

`./build_windows.sh` compila `build/deploy-de-sexta.exe` a partir do Linux. **Ele nunca foi aberto num Windows.** Pede, além do que está acima:

```sh
. ./env.sh
rustup target add x86_64-pc-windows-gnu
# O mingw-w64 do Ubuntu, sem sudo: baixa os pacotes e abre numa pasta.
mkdir -p ~/.local/mingw /tmp/mingw && cd /tmp/mingw
apt-get download gcc-mingw-w64-x86-64-win32 gcc-mingw-w64-x86-64-win32-runtime binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev
for pacote in *.deb; do dpkg -x "$pacote" ~/.local/mingw; done
# raylib para mingw.
cd ~/.local/raylib
curl -fLO https://github.com/raysan5/raylib/releases/download/6.2/raylib-6.2_win64_mingw-w64.zip
echo "48ba378d100fe7e13fc2c35d708764b855b815596f3b0a31746e37259283961f  raylib-6.2_win64_mingw-w64.zip" | sha256sum -c
unzip raylib-6.2_win64_mingw-w64.zip
mkdir -p link-windows && ln -s ../raylib-6.2_win64_mingw-w64/lib/libraylib.a link-windows/libraylib.a
```

As opções ficam em `%APPDATA%\deploy-de-sexta-rust\settings.cfg`.

## Fotos e medições

Sem monitor, com `xvfb` e Mesa:

```sh
mkdir -p build/shots
export LIBGL_ALWAYS_SOFTWARE=1
xvfb-run -a -s "-screen 0 960x720x24" target/release/deploy-de-sexta shots build/shots
xvfb-run -a -s "-screen 0 960x720x24" target/release/deploy-de-sexta bench
xvfb-run -a -s "-screen 0 960x720x24" target/release/deploy-de-sexta measure daniel 30 20
```

`shots` salva uma imagem de cada situação, ou só das que tiverem no nome um dos pedaços dados depois da pasta. `plan planta.png` desenha o andar construído, visto de cima. `bench` percorre as mesas, as salas do norte e o incêndio o mais rápido que der. `measure` joga sozinho uma cena (`titulo`, `pausa`, `parado`, `celular`, `mochila`, `daniel`, `confronto` ou `fogo`) no ritmo do jogo de verdade, com o limite de quadros e os segundos pedidos.

`--graficos <leve|baixa|media|alta>`, antes de qualquer um desses comandos ou sozinho, escolhe os gráficos. `--janela <largura>x<altura>`, também antes, abre uma janela desse tamanho em vez da tela inteira; vale para as fotos e medições. Sem placa de vídeo, o padrão é o Leve. `amostra <fotos|video|medir|andar|abrir|trocar|paredes>` desenha sempre os mesmos lugares, para comparar: `fotos <pasta>`, `video <arquivo>` (quadros crus, para `ffmpeg -f rawvideo -pix_fmt rgba -s 960x720 -r 30 -i <arquivo> video.mp4`), `medir <cena> <quadros> <segundos>`; `abrir` e `trocar` mostram o tempo e a memória; `paredes [pasta]` compara cada lugar do andar com e sem o descarte do que não se vê.

## Controles

| Tecla | Ação |
| --- | --- |
| WASD e mouse | andar e olhar |
| Shift, dos dois lados | correr |
| Ctrl, dos dois lados, ou C | agachar: um toque abaixa e outro levanta, ou segurando (em Opções) |
| G segurado, ou o botão direito do mouse, com a arma, em terceira pessoa (só no Bevy) | mirar: trava no Daniel se o vê, anda devagar, de lado e de ré; sem alvo, A e D viram o corpo |
| E | usar portas, esconderijos, computador, totem, ramais e disjuntores; abrir os painéis e ler os papéis; guardar na mochila o que está solto; na mochila, examinar o item escolhido; passar para a próxima fala; confirmar nos menus |
| Ctrl ou C + E | entrar embaixo de qualquer mesa |
| Espaço ou botão esquerdo do mouse | usar o que está na mão: borrifar o extintor (segurando), beber o café, arremessar a caneca ou o grampeador |
| R | arremessar a caneca ou o grampeador; na mochila, largar no chão |
| Espaço ou botão esquerdo do mouse, com a arma do final | atirar, fora do esconderijo; aí só R arremessa |
| Q | bater a porta aberta ao lado, sem precisar olhar para ela |
| F | lanterna |
| Tab | tirar o celular do bolso e guardar. Ele abre na tela inicial, com três ícones: Fazer, Mensagens e Lanterna. Setas escolhem, `E` ou Enter abrem, Esc volta (da tela inicial, guarda); o mouse aponta e clica. O jogo continua: anda-se devagar, sem correr e sem lanterna, e com ele na mão o `E` é da tela |
| M | abrir e guardar a planta de papel do andar, depois de achá-la caída no corredor principal, perto do depósito; `Z` troca de ala, `X` volta para a ala em que você está e Esc guarda. O jogo continua: anda-se devagar e sem correr |
| B | abrir e fechar a mochila (o inventário); o jogo continua. Setas ou mouse escolhem, E ou Enter examina, Espaço põe na mão, R larga |
| Setas, V, Z e X, examinando um item | girar em degraus de 5 graus (ou arrastando o mouse), virar ao contrário, aproximar e afastar (ou a roda do mouse); Esc volta |
| 1 a 4 | pôr na mão o que está naquele espaço, ou guardar |
| Esc | sai do painel aberto; pausa; fecha as opções |
| WASD ou setas, com um painel aberto | escolher no painel; `E` age. O jogo continua |
| Setas, WASD ou mouse | escolher nos menus e mover as barras das opções |

## Despistar o Daniel

| Jeito | O que faz | Limite |
| --- | --- | --- |
| Arremessar | São só seis coisas no andar, duas por ato. O Daniel vai ver o que caiu. A caneca se ouve a 15 m e quebra; o grampeador, a 11 m, e dá para pegar de novo | ele recolhe o grampeador que foi investigar, no chão ou num móvel; se acertar nele, ele sabe de onde veio |
| Bater a porta | Segura o Daniel por 3 s, se ele estiver do outro lado | a mesma porta só segura de novo depois de 30 s; quando ela abre, ele procura você como se tivesse acabado de perdê-lo de vista; faz barulho a 8 m |
| Disjuntor | São 8, um por setor. Apaga as luzes por 25 s, e ele enxerga metade da distância | não vale com a lanterna acesa; descansa 45 s, ou 20 s se o setor tiver fusível; faz barulho a 6 m |
| Embaixo das mesas | Qualquer mesa serve, agachado | a frente é aberta: a até 2,6 m, de frente e olhando para lá, ele vê você e vai tirá-lo dali |

## O andar

O mapa do jogador é uma planta de papel (`src/world/paper_map.rs` e `src/gfx/paper.rs`). As paredes saem de `WALLS` e `DOORS`: mudou o andar, mudou a planta. Ela começa só com o impresso; o Leo anota à mão o que descobre: X na porta que tentou e continua trancada, seta dupla na que atravessou, sombreado a lápis na sala em que entrou, dois riscos na que revistou e não tem mais nada, visto no objetivo feito, `?` onde procurar um papel pedido. Os quatro objetivos vêm circulados desde o começo, e o próximo passo leva marca-texto. O que ele descobriu antes de achá-la já aparece anotado. As letras vêm de `assets/fonts/papel/`, geradas por `tools/generate_paper_letters.py`.

A planta aprovada está em `docs/mapa-aprovado.json`, em metros, com o norte para cima: três atos separados por portas corta-fogo (desenho v5). Ao sul, as mesas, o RH, a TI, o jurídico, o depósito e o banheiro; no centro, a recepção, os servidores e o auditório; ao norte, cinco salas de vidro, a copa, a cozinha e a despensa. Testes comparam o andar construído com o desenho e conferem que se chega a pé a todos os lugares. Nenhuma mesa nem setor tem nome escrito no cenário. O mapa do celular mostra só as áreas já visitadas, com os nomes, onde você está e para onde olha, e rola quando o andar não cabe nele; no incêndio, também o trecho que fecha o caminho.

## A missão

1. Sabotar o que o Daniel usa: três das quatro, com o quadro geral obrigatoriamente entre elas. Cada uma é um painel em close, com o tempo correndo, e a resposta está em papéis pelo andar, sorteada a cada partida:
   - quadro geral (parede oeste da copa): subir as alavancas na ordem rasgada em três pedaços;
   - rede (servidores): ligar os cabos como no diagrama;
   - ponto e e-mail (relógio de ponto do RH): senha partida em dois papéis;
   - telão (auditório): senha num post-it.

   Errar faz o mesmo barulho de uma sabotagem. Os detalhes estão em [`docs/superpowers/specs/2026-12-26-puzzles-design.md`](../docs/superpowers/specs/2026-12-26-puzzles-design.md).
2. A caixa vermelha do corredor principal abre: pegar a pistola e derrubar o Daniel.
3. Pegar o crachá no bolso dele. O escritório começa a pegar fogo.
4. Correr até a escada, ao lado da Recepção, e usar o crachá. É o único final.

O fogo avança trecho por trecho e fecha um caminho, mas sempre deixa outro que dá tempo de percorrer. Nenhum número conta o tempo: o alarme bate cada vez mais depressa até ele chegar à saída, e nos últimos 10 s sobe de tom e a tela pisca com ele. O calor se vê no vermelho da imagem e se ouve na tosse. Ficar nele por 1,5 s é o fim, e a partida recomeça do zero. No trecho que fecha o caminho, passar de 1,2 m para dentro mata em 0,25 s: não dá para atravessar correndo. O elevador não funciona. Os números ficam em `FireTuning` (`src/rules/tuning.rs`), e `cargo test --locked fire_ -- --include-ignored --nocapture` mostra quanto tempo sobra.

## Alas e trancas

O andar abre aos poucos. Nenhuma luz diz que uma porta está trancada: ao tentar, a maçaneta trava, o Leo diz por quê uma vez e a planta ganha o X. O crachá do Leo está bloqueado: apagar o ponto imprime um crachá provisório, que abre o corta-fogo do corredor principal. Derrubar a rede solta as fechaduras eletrônicas da ala norte. Duas portas são barradas e abrem só por um lado (atalhos de volta). O depósito e a despensa pedem chave, e o pé de cabra, que fica no depósito, força os armários emperrados. Toda porta com tranca tem uma luz: vermelha trancada, verde destrancada. Do estágio 1 em diante o Daniel tranca os corta-fogo atrás de si (segurar `E` destranca). Detalhes e planta em [`docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md`](../docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md).

## O Daniel por estágios

Ele muda a cada sabotagem (o telão, que é a opcional, não conta) e nenhum costume some. Cada um dos dois primeiros estágios começa com uma fala dele e uma mensagem no celular.

| Depois de | Ele passa a |
| --- | --- |
| primeira | lembrar todo esconderijo onde achou o Leo, ou de onde o viu entrar ou sair, e revistar ao passar a 6 m (a lembrança expira em 3 minutos, contados da última vez que achou o Leo ali); conferir a porta que viu fechada e achou aberta, entrando na sala e fechando ao sair |
| segunda | ir ao disjuntor do setor que o jogador apagou, e religar se chegar a tempo; no segundo arremesso ouvido em menos de 60 s, ir ao lugar de onde ele saiu |

Nada disso vale numa perseguição nem no confronto. Voltar ao ponto de controle devolve o que ele sabia naquele momento.

Com ele a menos de 15 m, o celular chia, no bolso ou na mão, através das paredes; a 4 m é o mais alto. O chiado não diz a direção, o Daniel não o ouve e ele para quando o Daniel cai. Os números ficam em `StageTuning` (`src/rules/tuning.rs`), e as regras em `src/rules/estagios.rs`.

## A vida

O Leo tem vida, em quatro quartos, e nada na tela a conta: ferido, ele respira pesado e, no Bevy, a imagem perde parte da cor. Ela não volta sozinha.

| O quê | Como é |
| --- | --- |
| Agarrão | o Daniel agarra, o Leo o empurra e se solta em 1,5 s, com metade da vida a menos. O Daniel fica parado por mais 2,5 s e só pode agarrar de novo 5 s depois do agarrão. Sem vida, é a captura de sempre |
| No esconderijo | ser arrancado de lá conta como agarrão, e o Leo fica do lado de fora |
| Café | cada um devolve metade da vida |
| Máquinas de café | uma no balcão da recepção e uma na cozinha: segurar `E` por 8 s deixa um café no balcão. O Daniel ouve a 15 m, e a máquina só volta a funcionar depois de 4 minutos |
| Fogo | mata como antes, sem passar pela vida |

Os números ficam em `LifeTuning` (`src/rules/tuning.rs`). As medições de antes e de depois estão em [`artifacts/vida/relatorio.md`](../artifacts/vida/relatorio.md).

## A mochila

São quatro espaços. Lanterna, celular e o que é da missão ficam nos bolsos. Só funciona o que está na mão.

| Coisa | Para que serve | Limite |
| --- | --- | --- |
| Extintor | apaga um trecho do fogo, até o que fecha o caminho | 6 s de carga; 1,4 s por trecho, que volta a queimar depois de 12 s |
| Fusível | no disjuntor, religa as luzes do setor: você enxerga sem lanterna, e o Daniel enxerga você melhor | uma vez |
| Café | devolve metade da vida, deixa 18% mais rápido por 10 s; não sobra caneca | 1,4 s para beber; são quatro no andar |
| Chave | abre a sala 1; vai direto para o bolso | não se gasta |
| Pé de cabra | força armário ou gaveta emperrada | faz barulho; o Daniel ouve |
| Caneca e grampeador | arremessar | ver abaixo |

A mochila aberta é o inventário inteiro: os quatro espaços, o que há de examinável nos bolsos (chaves e crachás) e, numa segunda fileira, todo papel ou objeto de pista já lido, que se reabre quantas vezes quiser. À direita fica a ficha do escolhido. Examinar põe o item diante dos olhos, sobre o andar escurecido, que continua: ele gira em degraus, vira e chega perto, e a frase de baixo muda com o lado à vista. Alguns só mostram o que importa do outro lado: a chave do depósito tem uma fita colada, o recibo e o crachá esquecido têm um recado atrás, e o cartão de aniversário tem a frente impressa e o dia do bolo no verso. O que está escrito atrás só entra na anotação ao lado do painel depois de virado. Um papel lido pela primeira vez no andar abre nessa mesma tela. As regras estão em `src/world/exam.rs`; o desenho, feito na memória e mandado pelo mesmo rebaixamento dos painéis, em `src/gfx/turntable.rs` e `src/gfx/exam_screen.rs`.

O que é largado fica no chão, ao alcance, e o Daniel não recolhe. Atrás das portas com chave não há nada da missão, e por dentro elas abrem sem ela. Elas destrancam quando a arma sai da caixa, para o crachá nunca ficar preso com o Daniel lá dentro. Com a mochila aberta, os avisos e as mensagens continuam aparecendo.

## Salas seguras e salvamento

O depósito (sul) e a despensa (fundo), trancados à chave até ela ser achada, são salas seguras: o Daniel não entra, não vê nem ouve quem está dentro e desiste na porta, onde espera 4 segundos antes de ir embora. Em cada uma há uma impressora matricial, que salva a partida com `E`, e um baú de 8 lugares, o mesmo nas duas (`W`/`S` escolhe, `A`/`D` troca de lado, `E` passa a coisa, `B` fecha). Depois de pegar a arma não se salva mais.

O salvamento é o `save.cfg`, ao lado do `settings.cfg`. Um salvamento do andar antigo é recusado com um aviso no título. O título ganha **Continuar**, e ficar sem vida volta ao último salvamento da partida. Um campo novo no estado da partida precisa ser classificado em `src/world/snapshot_tests.rs` (salvo ou não) para o teste compilar.

## As falas

As falas vêm de `docs/roteiro.json`, por personagem e momento. As mensagens chegam no celular. Nem tudo o que está no arquivo é dito: `SPOKEN` (`src/world/script.rs`) escolhem as falas do jogo, e cada uma sai no máximo uma vez por partida. Quando as do Daniel acabam, fica só a voz dele, sem legenda, que ainda diz de onde ele vem. As da Portaria e as convocações aparecem na hora, mesmo com alguém falando; as outras esperam, e somem se o assunto já passou. As legendas trazem o nome de quem fala. As vozes são murmúrios gerados.

## Portas de vidro

As salas com parede de vidro têm porta de vidro. Fechada, ela é como a parede ao lado: o Daniel enxerga você através dela, e você a ele. Continua segurando corpos, tiros e parte do som, e bater a porta ainda o atrasa, mas não esconde. As outras portas são de madeira e tapam a visão.

## Os avisos

A tela só avisa o que não dá para perceber de outro jeito, em poucas palavras e por 2,5 s. O que o som, a imagem, o celular ou o texto da tecla E já contam não vira aviso.

## No escuro

Sem a lanterna só aparecem telas, placas, o celular e poucas lâmpadas. Portas, itens e avisos só respondem com luz: a da lanterna, a de uma lâmpada por perto ou a do fogo. O que brilha sozinho, como as telas, responde sempre. Armários, mesas e disjuntores também, a até 1 m: quem foge com a lanterna apagada consegue se esconder. A pilha dura 300 s; quando acaba, sobra a luz do celular, fraca e curta, que ainda serve para tudo.

## O confronto

| No confronto | Como é |
| --- | --- |
| Daniel | espera 2 s e vem de onde estiver, sempre sabendo onde você está, também nos esconderijos e na escada. Cada acerto o para por 0,45 s e o deixa mais rápido |
| Tiro | 4 tiros por carga, um a cada 0,7 s; paredes, vidros e portas param a bala. Não há mira na tela: em terceira pessoa o tiro vai no alvo travado ou, sem mirar, perdoa 12 graus |
| Vida dele | nada na tela mostra. Vê-se nele: sangra, fala, corre mais e, a certa altura, cai de joelhos por 2 s, a hora de recarregar |
| Recarga | 7 caixas de munição pelo andar, que não brilham: a tela diz a distância da mais próxima quando a arma está vazia. Basta passar por cima. Voltam depois de 15 s |
| Ser pego | vale a vida, como no resto da noite: o primeiro agarrão tira metade |

O sangue são no máximo 44 gotas e uma poça. Os números ficam em `ShowdownTuning` (`src/rules/tuning.rs`). `cargo test --locked showdown_ -- --include-ignored --nocapture` mostra quantas lutas os robôs vencem.

## Onde está cada coisa

| Pasta | Conteúdo |
| --- | --- |
| `src/rules/` | regras puras: sentidos, bateria, patrulha, diretor de tensão, missões, a cabeça do Daniel e o que ele aprende |
| `src/world/` | o andar, os móveis e os personagens gerados por código, a sombra calculada ao abrir, colisão, navegação, jogador, Daniel, robôs que jogam e a simulação sem janela |
| `src/audio/` | leitura das gravações e o misturador: eco, distância, paredes e lados |
| `src/gfx/` | ligação com a raylib, shaders, texturas pintadas por código, renderizador, fonte e interface |
| `src/high/` | os gráficos do Alto: qualidades, shaders, texturas, corpos e detalhes dos móveis |
| `src/game/` | menus e fluxo, opções em arquivo, a janela, as fotos e as medições |

## Como gasta pouco

- **Quadros:** 30 por segundo, ou 60 nas opções. Entre um e outro o programa dorme, e cada imagem espera o monitor (vsync) para não rasgar. A simulação dá sempre 60 passos por segundo, para o jogo ser o mesmo nos dois.
- **Menus e pausa:** a cena só é desenhada de novo quando algo muda na tela.
- **Desenho:** o andar é um conjunto de malhas prontas. Vai para a placa só o que está à vista, antes da neblina e fora do outro lado de uma parede comprida ou de uma porta fechada, do mais perto para o mais longe; a sombra da lanterna só considera o que ela alcança. No Leve, a imagem pequena é copiada direto para a janela.
- **Visual:** cada móvel é feito uma vez por tipo, em três níveis de detalhe (quatro no Alto), e desenhado onde aparecer; de longe vai o mais simples. As texturas são pintadas por código: no Leve, de 128x128 numa folha só; no Alto, de 512x512, enviadas para a placa uma a uma para não ocupar a memória. A sombra entre as peças é calculada ao abrir, por tipo de móvel e por postura do Daniel, com os processadores que houver: abrir leva cerca de meio segundo a mais que antes, sem placa de vídeo.
- **Daniel:** o que há na frente dos olhos dele é conferido 15 vezes por segundo; distância, ângulo, luz e captura contam em todos os passos. Na perseguição, a rota é refeita 4 vezes por segundo.
- **Sons:** as gravações são lidas de dentro do próprio programa enquanto tocam. Eco e abafamento são calculados na hora, só para o que está soando.
- **Memória:** as malhas saem da memória comum depois de irem para a placa, e as listas de cada quadro são reaproveitadas.

## Diferenças em relação ao Godot

- **Captura:** não há ponto de controle. Ser pego recomeça a partida do zero: missão, itens, portas, ajudas e o tempo da tela final.
- **Missão e final:** só se sai depois de derrubar o Daniel e fugir do incêndio.
- **Fuga:** correr não cansa. Na perseguição, o Daniel para 0,4 s antes de correr, corre a 3,8 m/s (o jogador, a 4,6), enxerga até 10 m e desiste 1,3 s depois de perder você de vista. Nos testes, quem reage, sai da vista e se esconde escapa em cerca de metade das vezes; correr em linha reta quase nunca salva, e ficar parado ou andar dá sempre captura. O café acelera 18% por 10 s.
- **Andar:** é outro, feito a partir de uma planta aprovada, com 26 áreas em 54 m por 73,5 m.
- **Celular e mochila:** só existem aqui.
- **Despistar:** arremesso, porta batida, disjuntores e qualquer mesa como esconderijo só existem aqui.
- **Escuro:** sem a lanterna quase tudo é preto e nada responde no escuro. Com ela, o Daniel vê você a 10,9 m em vez de 7,5 (10,5 m sem pilha); correndo com ela acesa, a 17,4 m, até a perseguição começar; a tela não diz a distância. A bateria dura 300 s (eram 170).
- **Som:** a caneca, o grampeador e os sons do confronto e do fogo são gerados por `sounds/generate.py`. Zumbem só as três lâmpadas mais próximas e estalam no máximo três ao mesmo tempo.
- **Perseguição:** o Daniel passa um pouco mais perto dos móveis e alcança todo lugar onde o jogador cabe. No Godot, o fundo do nicho entre os racks dos servidores às vezes escapa.
- **Visual:** no Alto, o jeito dos jogos do PlayStation 2; no Leve, o do primeiro PlayStation, com poucos polígonos e vértices que tremem. O do Godot é de blocos.
- **Luz:** as contas são as de um shader próprio, parecidas com as do Godot. No Leve, só a lanterna faz sombra; no Alto, também a lâmpada mais próxima.
- **Menus:** desenhados à mão, com três opções a mais: os quadros por segundo, os gráficos e a qualidade.
- **Título e captura:** a imagem de fundo fica parada. No Godot as lâmpadas piscam e os balões balançam ali. Animar só o título levaria o gasto dele, sem placa de vídeo, de menos de 1% para cerca de 30% de um núcleo.
