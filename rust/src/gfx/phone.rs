//! A tela do celular: um smartphone com a interface gráfica de um videogame de 1998. Papel de parede em faixas,
//! ícones em bloco, janelas com moldura em relevo e um cursor amarelo que pisca.
//!
//! Tudo é pintado em memória, ponto a ponto, numa figura só, com a borda do aparelho em volta; ela vai à placa pelo
//! rebaixamento de `coarse.rs`, como os painéis. O que se toca e onde está em `world/handset.rs`.

use super::coarse::figure;
use super::interface::{Interface, ink};
use super::objects::{FINGERTIP, HAND_SIZE, paint_hand};
use super::relief::clouds;
use super::rl::{self, Image, Owner, Rect, RenderTexture, Texture};
use crate::prelude::*;

const WIDTH: i32 = PHONE_SCREEN.0 as i32;
const HEIGHT: i32 = PHONE_SCREEN.1 as i32;
const EDGE: i32 = PHONE_BEZEL as i32;
/// The screen comes on when it is already turned to the face.
const LIT_FROM: f32 = 0.5;
pub const PHONE_STATUS: i32 = 13;
/// Onde começa e onde acaba o miolo de um aplicativo.
const BODY_TOP: i32 = 38;
const BODY_BOTTOM: i32 = 194;
/// Figuras da tela que ficam guardadas: as duas do cursor que pisca, e as de antes.
const KEPT: usize = 4;

// As cores, em `0xrrggbb`.
const PALE: u32 = 0xeef0e6;
const SOFT: u32 = 0xc9cdc0;
const DIM: u32 = 0x7c97a0;
const CYAN: u32 = 0x7fc4d8;
const GOLD: u32 = 0xf2c14e;
const GOLD_DARK: u32 = 0x8a6a1c;
const RED: u32 = 0xd8674c;
const GREEN: u32 = 0xb9d36a;
const BLACK: u32 = 0x000000;
const BAR: u32 = 0x0a1319;
const BLUE: u32 = 0x2c4f7c;
const BUTTON: u32 = 0x23303a;
const LIGHT: u32 = 0xaab4b0;
const SHADE: u32 = 0x05070a;
const BANDS: [u32; 5] = [0x27505f, 0x1f4150, 0x18323f, 0x11242e, 0x0b171e];

/// As figuras dos ícones, em 24 por 24: `(x, y, largura, altura, cor)`.
type Blocks = &'static [(i32, i32, i32, i32, u32)];
const LIST: Blocks = &[
    (3, 1, 18, 22, BLACK),
    (4, 2, 16, 20, PALE),
    (6, 5, 3, 3, 0x3b7a4a),
    (11, 5, 7, 3, 0x555555),
    (6, 10, 3, 3, 0x3b7a4a),
    (11, 10, 7, 3, 0x555555),
    (6, 15, 3, 3, 0xbbbbbb),
    (11, 15, 7, 3, 0x555555),
];
const LETTER: Blocks = &[
    (1, 4, 22, 16, BLACK),
    (2, 5, 20, 14, PALE),
    (3, 6, 2, 1, BLACK),
    (5, 7, 2, 1, BLACK),
    (7, 8, 2, 1, BLACK),
    (9, 9, 2, 1, BLACK),
    (11, 10, 2, 1, BLACK),
    (13, 9, 2, 1, BLACK),
    (15, 8, 2, 1, BLACK),
    (17, 7, 2, 1, BLACK),
    (19, 6, 2, 1, BLACK),
];
const TORCH: Blocks = &[
    (7, 1, 10, 5, BLACK),
    (8, 2, 8, 3, GOLD),
    (8, 6, 8, 2, BLACK),
    (9, 6, 6, 1, 0xd6d9d2),
    (9, 7, 6, 15, BLACK),
    (10, 7, 4, 14, 0xd6d9d2),
    (13, 8, 1, 13, 0x9aa09a),
    (11, 10, 2, 4, BLACK),
];
/// Uma folha com as salas e o lugar de quem olha.
const ROOMS: Blocks = &[
    (1, 3, 22, 18, BLACK),
    (2, 4, 20, 16, PALE),
    (8, 4, 1, 9, 0x555555),
    (2, 12, 5, 1, 0x555555),
    (8, 9, 9, 1, 0x555555),
    (15, 9, 1, 11, 0x555555),
    (10, 14, 3, 3, RED),
];
const ICONS: [(Blocks, u32); 4] = [(LIST, 0x3b7a4a), (LETTER, BLUE), (TORCH, GOLD_DARK), (ROOMS, 0x5a4a6c)];

/// As letras do jogo, para carimbar ponto a ponto.
struct Pen {
    font: Font,
    width: usize,
    ink: Vec<bool>,
}

impl Pen {
    fn read(font: &Font) -> Option<Pen> {
        let picture = Image::from_png(include_bytes!("../../../assets/fonts/deploy_pixel.png"))?;
        let ink = picture.pixels().iter().map(|p| p[3] > 127).collect();
        Some(Pen { font: font.clone(), width: picture.width(), ink })
    }

    fn width_of(&self, text: &str) -> i32 {
        self.font.layout(text, 0.0, false).width as i32
    }

    fn height_of(&self, text: &str, limit: i32) -> i32 {
        if text.is_empty() { 0 } else { self.font.layout(text, limit as f32, false).height as i32 }
    }
}

/// Uma figura em que se pinta. As medidas são as da tela: a borda do aparelho fica em volta dela.
struct Canvas<'a> {
    pen: &'a Pen,
    width: i32,
    height: i32,
    pixels: Vec<[u8; 4]>,
    /// Onde cada texto caiu, para quem confere se um não cobre o outro.
    told: Vec<(Rect, String)>,
}

fn parts(code: u32) -> [u8; 3] {
    [(code >> 16) as u8, (code >> 8) as u8, code as u8]
}

impl Canvas<'_> {
    fn new(pen: &Pen) -> Canvas<'_> {
        let (width, height) = (WIDTH + EDGE * 2, HEIGHT + EDGE * 2);
        Canvas { pen, width, height, pixels: vec![[0; 4]; (width * height) as usize], told: Vec::new() }
    }

    fn at(&mut self, x: i32, y: i32) -> Option<&mut [u8; 4]> {
        let (x, y) = (x + EDGE, y + EDGE);
        let inside = x >= 0 && y >= 0 && x < self.width && y < self.height;
        inside.then(|| &mut self.pixels[(y * self.width + x) as usize])
    }

    /// Por cima do que houver, cobrindo `cover` dele.
    fn veil(&mut self, (x, y, wide, tall): (i32, i32, i32, i32), color: u32, cover: f32) {
        let [r, g, b] = parts(color);
        for row in y..y + tall {
            for column in x..x + wide {
                if let Some(p) = self.at(column, row) {
                    let mix = |under: u8, over: u8| (f32::from(under) + (f32::from(over) - f32::from(under)) * cover) as u8;
                    *p = [mix(p[0], r), mix(p[1], g), mix(p[2], b), 255]
                }
            }
        }
    }

    fn fill(&mut self, place: (i32, i32, i32, i32), color: u32) {
        self.veil(place, color, 1.0)
    }

    /// Uma moldura de `thick` pontos, por dentro do retângulo.
    fn ring(&mut self, (x, y, wide, tall): (i32, i32, i32, i32), thick: i32, color: u32) {
        self.fill((x, y, wide, thick), color);
        self.fill((x, y + tall - thick, wide, thick), color);
        self.fill((x, y + thick, thick, tall - thick * 2), color);
        self.fill((x + wide - thick, y + thick, thick, tall - thick * 2), color)
    }

    /// Um bloco em relevo: a luz vem de cima e da esquerda.
    fn block(&mut self, (x, y, wide, tall): (i32, i32, i32, i32), face: u32, light: u32, shade: u32) {
        self.fill((x, y, wide, tall), shade);
        self.fill((x, y, wide - 2, tall - 2), light);
        // Os cantos em degrau, como numa moldura chanfrada.
        self.fill((x + wide - 2, y, 1, 1), light);
        self.fill((x, y + tall - 2, 1, 1), light);
        self.fill((x + 2, y + 2, wide - 4, tall - 4), face)
    }

    /// Um ponto sim, outro não.
    fn dots(&mut self, (x, y, wide, tall): (i32, i32, i32, i32), color: u32, cover: f32) {
        for row in y..y + tall {
            for column in (x..x + wide).filter(|column| (column + row) % 2 == 0) {
                self.veil((column, row, 1, 1), color, cover)
            }
        }
    }

    fn blocks(&mut self, (x, y): (i32, i32), blocks: Blocks) {
        for (left, top, wide, tall, color) in blocks {
            self.fill((x + left, y + top, *wide, *tall), *color)
        }
    }

    /// Uma ponta de seta de quatro linhas, para cima ou para baixo.
    fn arrow(&mut self, (x, y): (i32, i32), up: bool, color: u32) {
        for row in 0..4 {
            let line = if up { y + row } else { y + 3 - row };
            self.fill((x - row, line, row * 2 + 1, 1), color)
        }
    }

    /// As letras, sem sombra. `x` é a esquerda do texto. Devolve a altura que tomou.
    fn stamp(&mut self, text: &str, (x, y): (i32, i32), limit: i32, scale: i32, color: u32) -> i32 {
        let pen = self.pen;
        let layout = pen.font.layout(text, limit as f32 / scale as f32, false);
        for l in &layout.letters {
            let g = l.glyph;
            for row in 0..g.height as i32 {
                for column in 0..g.width as i32 {
                    if pen.ink[(g.y as usize + row as usize) * pen.width + g.x as usize + column as usize] {
                        let place = (x + (l.x as i32 + column) * scale, y + (l.y as i32 + row) * scale, scale, scale);
                        self.fill(place, color)
                    }
                }
            }
        }
        layout.height as i32 * scale
    }

    /// Com a sombra que todo texto da tela tem.
    fn text(&mut self, text: &str, (x, y): (i32, i32), limit: i32, scale: i32, color: u32) -> i32 {
        let drop = (scale - 1).max(1);
        self.stamp(text, (x + drop, y + drop), limit, scale, BLACK);
        let tall = self.stamp(text, (x, y), limit, scale, color);
        let layout = self.pen.font.layout(text, limit as f32 / scale as f32, false);
        for (i, (_, wide)) in text_lines(&layout, false).enumerate().filter(|(_, line)| line.1 > 0.0) {
            let to = Rect {
                x: x as f32,
                y: y as f32 + LINE_HEIGHT * (i as i32 * scale) as f32,
                width: wide * scale as f32,
                height: LINE_HEIGHT * scale as f32,
            };
            self.told.push((to, text.to_string()))
        }
        tall
    }

    /// Uma linha só, com o meio dela em `x`.
    fn middle(&mut self, text: &str, (x, y): (i32, i32), scale: i32, color: u32) {
        let wide = self.pen.width_of(text) * scale;
        self.text(text, (x - wide / 2, y), 0, scale, color);
    }

    /// O cursor de quem escolhe: amarelo, em volta do que está escolhido.
    fn cursor(&mut self, a: Area, blink: bool) {
        let place = (a.x as i32 - 3, a.z as i32 - 3, a.width as i32 + 6, a.depth as i32 + 6);
        self.ring(place, 2, if blink { GOLD } else { GOLD_DARK })
    }
}

fn place_of(a: Area) -> (i32, i32, i32, i32) {
    (a.x as i32, a.z as i32, a.width as i32, a.depth as i32)
}

/// Tudo o que muda a figura da tela: com isto igual, a que já foi pintada serve de novo.
#[derive(Clone, PartialEq)]
struct Look {
    page: PhonePage,
    chosen: Option<PhoneSpot>,
    hover: Option<PhoneSpot>,
    blink: bool,
    clock: String,
    unread: usize,
    /// O envelope do canto, que pisca quando o que chegou não podia esperar.
    mail: bool,
    /// Os blocos acesos da bateria, e se ela está no fim.
    cells: usize,
    low: bool,
    /// A lanterna volta quando ele for guardado; e se ainda há carga.
    relight: bool,
    empty: bool,
    entries: Vec<Entry>,
    first: usize,
    has_map: bool,
    /// O desenho, com a página dele aberta.
    map: Option<MarketMap>,
    logo: String,
}

impl Look {
    fn of(o: &Office, margin: (f32, f32)) -> Look {
        let hand = &o.player.handset;
        let entries = o.page_entries(hand.page);
        let unread = o.unread_messages();
        let battery = &o.player.battery;
        Look {
            page: hand.page,
            chosen: hand.chosen(),
            hover: o.phone_hover(margin),
            blink: (o.elapsed * 2.0).fract() < 0.5,
            clock: phone_clock(o.elapsed),
            unread,
            // O que não podia esperar pisca.
            mail: unread > 0 && (!o.speech.has_urgent() || (o.elapsed * 3.0).fract() < 0.6),
            cells: (battery.ratio() * 4.0).ceil() as usize,
            low: battery.is_low(),
            relight: hand.relight,
            empty: battery.is_empty(),
            first: hand.scroll.min(entries.len().saturating_sub(1)),
            entries,
            has_map: hand.has_map,
            map: (hand.page == PhonePage::Map).then(|| o.market_map()),
            logo: names().company_long.to_uppercase(),
        }
    }

    fn paint<'a>(&self, pen: &'a Pen) -> Canvas<'a> {
        let mut c = Canvas::new(pen);
        self.shell(&mut c);
        for (i, color) in BANDS.into_iter().enumerate() {
            c.fill((0, 44 * i as i32, WIDTH, 44), color)
        }
        c.dots((0, 0, WIDTH, HEIGHT), BLACK, 0.16);
        match self.page {
            PhonePage::Home => self.home(&mut c),
            PhonePage::Objectives => self.window(&mut c, "O que fazer", Look::tasks),
            PhonePage::Messages => self.window(&mut c, "Mensagens", Look::cards),
            PhonePage::Lamp => self.window(&mut c, "Lanterna", Look::lamp),
            PhonePage::Map => self.window(&mut c, "Mapa do mercado", Look::rooms),
        }
        self.status(&mut c);
        grime(&mut c);
        c
    }

    /// A placa fina em volta da tela, com a câmera da frente.
    fn shell(&self, c: &mut Canvas) {
        let whole = Area { x: -PHONE_BEZEL, z: -PHONE_BEZEL, width: c.width as f32, depth: c.height as f32 };
        for row in -EDGE..HEIGHT + EDGE {
            for column in -EDGE..WIDTH + EDGE {
                // Os cantos redondos, em degraus.
                let dx = (column as f32 + 0.5 - whole.x - whole.width * 0.5).abs() - whole.width * 0.5 + 5.0;
                let dy = (row as f32 + 0.5 - whole.z - whole.depth * 0.5).abs() - whole.depth * 0.5 + 5.0;
                let out = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 5.0;
                if out < 0.0 {
                    c.fill((column, row, 1, 1), if out > -1.2 { 0x30333b } else { 0x14151a })
                }
            }
        }
        c.ring((-1, -1, WIDTH + 2, HEIGHT + 2), 1, BLACK);
        c.fill((WIDTH / 2 - 1, -5, 3, 3), 0x262a33);
        c.fill((WIDTH / 2, -4, 1, 1), 0x4a5a70);
        c.fill((WIDTH / 2 - 14, -4, 8, 1), 0x08090b)
    }

    fn status(&self, c: &mut Canvas) {
        c.fill((0, 0, WIDTH, PHONE_STATUS), BAR);
        c.text(&self.clock, (4, 1), 0, 1, PALE);
        if self.mail {
            c.blocks((38, 3), &[(0, 0, 11, 8, GOLD), (1, 1, 9, 6, BAR), (2, 2, 2, 1, GOLD), (4, 3, 3, 1, GOLD), (7, 2, 2, 1, GOLD)])
        }
        c.middle("SEM REDE", (WIDTH / 2 + 4, 1), 1, RED);
        for i in 0..4 {
            let color = match () {
                () if i >= self.cells => 0x33402a,
                () if self.low => RED,
                () => GREEN,
            };
            c.fill((WIDTH - 20 + 4 * i as i32, 3, 3, 8), color)
        }
    }

    fn home(&self, c: &mut Canvas) {
        // Com o mapa há duas linhas de ícones: o relógio e o dia sobem, e o nome da empresa vai para baixo.
        let up = if self.has_map { 8 } else { 0 };
        c.middle(&self.clock, (WIDTH / 2 + 1, 26 - up), 3, PALE);
        c.middle("sexta-feira", (WIDTH / 2, 62 - up - up / 2), 1, CYAN);
        c.middle(&self.logo, (WIDTH / 2, if self.has_map { 202 } else { 118 }), 1, DIM);
        let apps = phone_apps(self.has_map);
        for (app, (_, name)) in apps.iter().enumerate() {
            let area = app_area(app, self.has_map);
            let (x, y, wide, tall) = place_of(area);
            let (icon, face) = ICONS[app];
            c.block((x, y, wide, tall), face, LIGHT, SHADE);
            c.blocks((x + 8, y + 8), icon);
            let chosen = self.chosen == Some(PhoneSpot::App(app));
            if chosen {
                c.cursor(area, self.blink)
            }
            if apps[app].0 == PhonePage::Messages && self.unread > 0 {
                // O aviso de mensagem nova, no canto do ícone.
                c.fill((x + wide - 7, y - 6, 13, 13), BLACK);
                c.fill((x + wide - 6, y - 5, 11, 11), 0xc8402f);
                let count = if self.unread > 9 { "+".to_string() } else { self.unread.to_string() };
                c.middle(&count, (x + wide, y - 6), 1, PALE)
            }
            c.middle(name, (x + wide / 2, y + tall + 5), 1, if chosen { GOLD } else { PALE })
        }
    }

    /// Um aplicativo: a barra de título em relevo, o miolo e a linha de baixo, com o Voltar.
    fn window(&self, c: &mut Canvas, title: &str, body: fn(&Look, &mut Canvas) -> Option<bool>) {
        c.block((4, 16, WIDTH - 8, 18), BLUE, 0x86a9d8, 0x0b1a30);
        c.text(title, (10, 19), 0, 1, PALE);
        // `None` sem lista para rolar; senão, se ainda há o que ver abaixo.
        let more = body(self, c);
        let button = |c: &mut Canvas, spot: PhoneSpot, a: Area| {
            let lit = self.hover == Some(spot);
            c.block(place_of(a), if lit { 0x34505c } else { BUTTON }, LIGHT, SHADE)
        };
        button(c, PhoneSpot::Back, PHONE_BACK);
        c.middle("Voltar", (PHONE_BACK.x as i32 + PHONE_BACK.width as i32 / 2, PHONE_BACK.z as i32 + 3), 1, PALE);
        if self.chosen == Some(PhoneSpot::Back) {
            c.cursor(PHONE_BACK, self.blink)
        }
        let Some(more) = more else { return };
        for (spot, a, is_up, can) in [(PhoneSpot::Up, PHONE_UP, true, self.first > 0), (PhoneSpot::Down, PHONE_DOWN, false, more)] {
            button(c, spot, a);
            let color = if can { GOLD } else { 0x4a5a60 };
            c.arrow((a.x as i32 + a.width as i32 / 2, a.z as i32 + 7), is_up, color)
        }
    }

    /// O passo de agora, com a caixinha ao lado.
    fn tasks(&self, c: &mut Canvas) -> Option<bool> {
        let (left, limit) = (22, WIDTH - 22 - 5);
        let mut y = BODY_TOP;
        let mut shown = self.first;
        for e in &self.entries[self.first..] {
            let tall = 12 + c.pen.height_of(&e.text, limit);
            if y + tall > BODY_BOTTOM && shown > self.first {
                break;
            }
            c.fill((8, y + 3, 9, 9), BLACK);
            c.fill((7, y + 2, 9, 9), PALE);
            c.fill((9, y + 4, 5, 5), 0x18323f);
            let (head, body) = if e.tone == Tone::Gold { (GOLD, PALE) } else { (CYAN, SOFT) };
            c.text(&e.heading, (left, y), limit, 1, head);
            c.text(&e.text, (left, y + 12), limit, 1, body);
            y += tall + 6;
            shown += 1
        }
        Some(shown < self.entries.len())
    }

    /// As mensagens, em cartões: quem mandou, a hora e, nas que chegaram agora, a etiqueta.
    fn cards(&self, c: &mut Canvas) -> Option<bool> {
        let (left, wide) = (4, WIDTH - 8);
        let limit = wide - 12;
        let mut y = BODY_TOP;
        let mut shown = self.first;
        for e in &self.entries[self.first..] {
            let tall = 3 + 12 + c.pen.height_of(&e.text, limit) + 4;
            if y + tall > BODY_BOTTOM && shown > self.first {
                break;
            }
            c.block((left, y, wide, tall), 0x0d1d27, 0x3d6475, 0x03090d);
            c.text(&e.heading, (left + 6, y + 3), 0, 1, CYAN);
            if e.tone == Tone::Gold {
                let x = left + 6 + c.pen.width_of(&e.heading) + 5;
                c.fill((x, y + 4, c.pen.width_of("NOVA") + 3, 11), GOLD);
                c.stamp("NOVA", (x + 2, y + 3), 0, 1, BLACK);
            }
            let hour = c.pen.width_of(&e.hour);
            c.text(&e.hour, (left + wide - 6 - hour, y + 3), 0, 1, DIM);
            c.text(&e.text, (left + 6, y + 15), limit, 1, PALE);
            y += tall + 4;
            shown += 1
        }
        Some(shown < self.entries.len())
    }

    /// O mapa em cima, e embaixo o nome da sala escolhida e o que se sabe dela.
    fn rooms(&self, c: &mut Canvas) -> Option<bool> {
        let map = self.map.as_ref()?;
        c.fill((2, BODY_TOP, WIDTH - 4, 114), 0x0d1d27);
        for (place, was_there) in &map.rooms {
            c.fill(*place, if *was_there { 0x2d5a6a } else { 0x14303d });
            c.ring(*place, 1, DIM)
        }
        for gap in &map.gaps {
            c.fill(*gap, 0x14303d)
        }
        if let Some((place, _)) = map.rooms.get(map.chosen) {
            c.ring(*place, 1, GOLD)
        }
        for (x, y) in &map.locked {
            for step in -1..=1 {
                c.fill((x + step, y + step, 1, 1), RED);
                c.fill((x + step, y - step, 1, 1), RED)
            }
        }
        if let Some((x, y)) = map.save {
            c.fill((x - 1, y, 3, 3), GOLD)
        }
        c.fill((map.me.0 - 2, map.me.1 - 2, 5, 5), BLACK);
        c.fill((map.me.0 - 1, map.me.1 - 1, 3, 3), PALE);
        let e = self.entries.get(self.first)?;
        c.text(&e.heading, (6, 153), WIDTH - 12, 1, GOLD);
        // Só o que cabe antes da linha de baixo.
        let told: Vec<&str> = e.text.lines().take(2).collect();
        c.text(&told.join("\n"), (6, 166), WIDTH - 12, 1, PALE);
        Some(self.first + 1 < self.entries.len())
    }

    /// O botão que acende e apaga.
    fn lamp(&self, c: &mut Canvas) -> Option<bool> {
        let (x, y, wide, tall) = place_of(PHONE_LAMP);
        let lit = self.hover == Some(PhoneSpot::Lamp);
        c.block((x, y, wide, tall), if lit { 0x34505c } else { BUTTON }, LIGHT, SHADE);
        c.blocks((x + 10, y + 10), TORCH);
        if self.relight {
            // O facho, saindo da boca dela.
            c.blocks((x + 10, y + 10), &[(4, -3, 2, 2, GOLD), (11, -5, 2, 3, GOLD), (18, -3, 2, 2, GOLD), (8, 2, 8, 3, PALE)])
        }
        let (state, ask) = if self.relight { ("Acesa.", "Apagar?") } else { ("Apagada.", "Acender?") };
        c.text(state, (x + 46, y + 9), 0, 1, if self.relight { GOLD } else { PALE });
        c.text(ask, (x + 46, y + 22), 0, 1, SOFT);
        if self.chosen == Some(PhoneSpot::Lamp) {
            c.cursor(PHONE_LAMP, self.blink)
        }
        let note = if self.empty {
            "Sem carga: resta a luz desta tela."
        } else {
            "Ela ilumina o caminho quando o aparelho sai da mão."
        };
        c.text(note, (8, y + tall + 10), WIDTH - 16, 1, DIM);
        None
    }
}

/// O vidro sujo de quem passou o dia com o aparelho na mão: manchas, linhas e as beiradas mais escuras.
fn grime(c: &mut Canvas) {
    for row in 0..HEIGHT {
        for column in 0..WIDTH {
            let smudge = clouds(column as f32 * 0.045, row as f32 * 0.03, 77);
            let (dx, dy) = (column as f32 / WIDTH as f32 - 0.5, row as f32 / HEIGHT as f32 - 0.5);
            let rim = ((dx * dx + dy * dy) * 2.0 - 0.18).clamp(0.0, 0.34);
            let line = if row % 2 == 1 { 0.07 } else { 0.0 };
            let dark = ((smudge - 0.5).max(0.0) * 0.5 + rim + line).min(0.6);
            if let Some(p) = c.at(column, row) {
                for level in &mut p[..3] {
                    *level = (f32::from(*level) * (1.0 - dark)) as u8
                }
            }
        }
    }
}

/// O que já foi pintado para o celular e fica guardado entre um quadro e outro.
#[derive(Default)]
pub struct PhoneSheet {
    pen: Option<Pen>,
    shown: Vec<Shown>,
    /// Qual das guardadas sai quando vier outra.
    next: usize,
    hand: Option<Texture>,
}

struct Shown {
    look: Look,
    slot: u8,
    texture: Texture,
    told: Vec<(Rect, String)>,
}

impl PhoneSheet {
    /// A figura desta tela: a que já existe, ou uma nova no lugar da mais velha.
    fn figure_of(&mut self, look: Look, font: &Font) -> Option<&Shown> {
        if let Some(i) = self.shown.iter().position(|shown| shown.look == look) {
            return self.shown.get(i);
        }
        if self.pen.is_none() {
            self.pen = Some(Pen::read(font)?)
        }
        let canvas = look.paint(self.pen.as_ref()?);
        let slot = self.next as u8;
        self.next = (self.next + 1) % KEPT;
        self.shown.retain(|shown| shown.slot != slot);
        rl::release(Owner::Phone(slot));
        let texture = rl::owned_by(Owner::Phone(slot), || figure(&canvas.pixels, canvas.width as usize));
        self.shown.push(Shown { look, slot, texture, told: canvas.told });
        self.shown.last()
    }

    /// A mão dos painéis, que aqui também é o cursor.
    fn hand(&mut self) -> Texture {
        *self.hand.get_or_insert_with(|| {
            let (pixels, width) = paint_hand();
            figure(&pixels, width)
        })
    }
}

impl Interface {
    /// Before anything else is drawn in the picture.
    pub fn paint_phone(&self, target: RenderTexture, o: &Office) {
        let mut sheet = self.handset.borrow_mut();
        let shown = sheet.figure_of(Look::of(o, self.frame.middle()), &self.font);
        rl::begin_texture(target);
        let scale = target.texture.width as f32 / PHONE_SCREEN.0;
        rl::scale_drawing(scale, scale, 1.0);
        // Sem as letras, que fazem parte do programa, a tela fica apagada.
        if let Some(shown) = shown {
            let of = shown.texture;
            let whole = Rect { x: 0.0, y: 0.0, width: of.width as f32, height: of.height as f32 };
            let to = Rect { x: -PHONE_BEZEL, y: -PHONE_BEZEL, ..whole };
            rl::draw_texture(of, whole, to, ink(1.0, 1.0, 1.0, 1.0));
            for (to, text) in &shown.told {
                rl::note_text(*to, text)
            }
        }
        // Ela acende quando já está virada para o rosto.
        let light = ((o.player.handset.raise - LIT_FROM) / 0.25).clamp(0.0, 1.0);
        if light < 1.0 {
            self.fill(0.0, 0.0, PHONE_SCREEN.0, PHONE_SCREEN.1, ink(0.0, 0.0, 0.0, 1.0 - light))
        }
        rl::end_texture();
    }

    /// O cursor do mouse, por cima de tudo, enquanto o aparelho está diante dos olhos.
    pub(super) fn draw_phone_pointer(&self, o: &Office) {
        let Some((x, y)) = o.player.handset.pointer.filter(|_| o.phone_takes_pointer()) else { return };
        let hand = self.handset.borrow_mut().hand();
        self.in_middle(|| {
            let whole = Rect { x: 0.0, y: 0.0, width: hand.width as f32, height: hand.height as f32 };
            let to = Rect { x: x - FINGERTIP.0, y: y - FINGERTIP.1, width: HAND_SIZE.0, height: HAND_SIZE.1 };
            let shade = Rect { x: to.x + 2.0, y: to.y + 2.5, ..to };
            rl::draw_texture(hand, whole, shade, ink(0.0, 0.0, 0.0, 0.45));
            rl::draw_texture(hand, whole, to, ink(1.0, 1.0, 1.0, 1.0))
        })
    }
}
