//! O painel em close: o objeto diante dos olhos, as peças dele em movimento, o papel preso ao lado e a mão. Tudo no
//! miolo de 320 por 240, por cima do jogo, que continua.

use super::coarse::figure;
use super::early::{Early, make_behind, with_letters};
use super::interface::{Anchor, Interface, ink};
use super::objects::*;
use super::pen::Letters;
use super::relief::GRAIN;
use super::rl::{self, Color, Owner, Rect, Texture};
use super::scrap::{Said, Scrap, paint_scrap};
use crate::prelude::*;
use std::sync::{Once, OnceLock};

/// As figuras de um painel, na placa.
struct Shown {
    job: Job,
    rest: Texture,
    down: Option<Texture>,
    glow: Texture,
}

/// Cada objeto se pinta uma vez só por jogo aberto: leva perto de um segundo, que não cabe em abrir um painel.
static SHEETS: [OnceLock<Sheets>; JOBS.len()] = [const { OnceLock::new() }; JOBS.len()];

/// As peças soltas, que todos os painéis usam.
fn loose_parts() -> &'static (Vec<[u8; 4]>, usize) {
    static PARTS: OnceLock<(Vec<[u8; 4]>, usize)> = OnceLock::new();
    PARTS.get_or_init(|| {
        let parts = paint_parts();
        (parts.lit(false), parts.width)
    })
}

fn sheets(letters: &Letters, job: Job) -> &'static Sheets {
    SHEETS[job as usize].get_or_init(|| paint_object(letters, job))
}

/// Pinta todos por trás da tela do título. Quem abrir um antes da hora só espera o resto dele.
pub(super) fn paint_ahead() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| {
            loose_parts();
            Letters::read().map(|letters| JOBS.map(|job| sheets(&letters, job).width))
        });
    })
}

/// O que não muda de um painel para outro.
#[derive(Clone, Copy)]
struct Tools {
    parts: Texture,
    lights: Texture,
    hand: Texture,
    flash: Texture,
}

/// Uma figura e quantos pontos de largura.
type Painted = (Vec<[u8; 4]>, usize);

/// O que já foi pintado para os painéis e fica guardado entre um quadro e outro.
#[derive(Default)]
pub struct Bench {
    letters: Option<Letters>,
    tools: Option<Tools>,
    shown: Option<Shown>,
    scrap: Option<(Scrap, Texture)>,
    /// O papel de cada painel, pintado por trás assim que muda o que se sabe dele.
    scraps: [Option<(Scrap, Early<Option<Painted>>)>; JOBS.len()],
    /// De qual deles é a vez de conferir: um por quadro.
    turn: usize,
}

impl Bench {
    fn letters(&mut self) -> Option<&Letters> {
        if self.letters.is_none() {
            self.letters = Some(Letters::read()?)
        }
        self.letters.as_ref()
    }

    fn tools(&mut self) -> Tools {
        *self.tools.get_or_insert_with(|| {
            rl::owned_by(Owner::Panel(2), || {
                let (parts, parts_width) = loose_parts();
                let (lights, lights_width) = paint_lights();
                let (hand, hand_width) = paint_hand();
                let (flash, flash_width) = paint_flash();
                Tools {
                    parts: figure(parts, *parts_width),
                    lights: figure(&lights, lights_width),
                    hand: figure(&hand, hand_width),
                    flash: figure(&flash, flash_width),
                }
            })
        })
    }

    /// Pinta o objeto deste painel, se não for o que já está pronto.
    fn ready(&mut self, job: Job) -> Option<()> {
        if self.shown.as_ref().is_some_and(|now| now.job == job) {
            return Some(());
        }
        let sheets = sheets(self.letters()?, job);
        let texture = |of: &Vec<[u8; 4]>| figure(of, sheets.width);
        rl::release(Owner::Panel(0));
        self.shown = Some(rl::owned_by(Owner::Panel(0), || Shown {
            job,
            rest: texture(&sheets.rest),
            down: sheets.down.as_ref().map(texture),
            glow: texture(&sheets.glow),
        }));
        Some(())
    }

    /// Adianta o papel de cada painel. Vale a cada quadro.
    pub(super) fn prepare(&mut self, o: &Office) {
        self.turn = (self.turn + 1) % JOBS.len();
        let job = JOBS[self.turn];
        if o.sabotage.is_done(job) {
            return;
        }
        let scrap = scrap_of(o, job);
        if self.scraps[self.turn].as_ref().is_none_or(|(of, _)| *of != scrap) {
            let of = scrap.clone();
            let paper = Early::new(move || with_letters(|letters| paint_scrap(letters, &of, of.seed())));
            make_behind([paper.clone()]);
            self.scraps[self.turn] = Some((scrap, paper))
        }
    }

    /// O papel com isto escrito.
    pub(super) fn paper(&mut self, scrap: Scrap) -> Option<Texture> {
        if let Some((_, texture)) = self.scrap.as_ref().filter(|(now, _)| *now == scrap) {
            return Some(*texture);
        }
        rl::release(Owner::Panel(1));
        let ahead = self.scraps.iter().flatten().find(|(of, _)| *of == scrap).map(|(_, paper)| paper.clone());
        let texture = match &ahead {
            Some(paper) => {
                let (pixels, width) = paper.get().as_ref()?;
                rl::owned_by(Owner::Panel(1), || figure(pixels, *width))
            }
            None => {
                let (pixels, width) = paint_scrap(self.letters()?, &scrap, scrap.seed());
                rl::owned_by(Owner::Panel(1), || figure(&pixels, width))
            }
        };
        self.scrap = Some((scrap, texture));
        Some(texture)
    }
}

/// De um lugar numa figura pintada com tantos pontos por medida.
fn cut(a: Area, grain: f32) -> Rect {
    Rect { x: a.x * grain, y: a.z * grain, width: a.width * grain, height: a.depth * grain }
}

fn to_rect(a: Area) -> Rect {
    Rect { x: a.x, y: a.z, width: a.width, height: a.depth }
}

fn colored(code: u32, light: f32, cover: f32) -> Color {
    let part = |shift: u32| (code >> shift & 255) as f32 / 255.0 * light;
    ink(part(16).min(1.0), part(8).min(1.0), part(0).min(1.0), cover)
}

/// O que o papel ao lado diz: o que ele anotou dos objetos lidos ou, sem nada, o que o painel pede e a suspeita dele.
fn scrap_of(o: &Office, job: Job) -> Scrap {
    let mut said = Vec::new();
    if let Some(card) = o.clue_card(job) {
        said.push(Said::Title(card.heading.to_lowercase()));
        said.extend(card.text.lines().map(|line| Said::Text(line.to_string())))
    } else {
        let (title, hints) = o.briefing_text(job);
        said.push(Said::Title(title.to_lowercase()));
        said.extend(hints.into_iter().map(|hint| Said::Doubt(hint.to_string())));
        said.push(Said::Warning("Errar aqui faz barulho.".to_string()))
    }
    let yellow = job == Job::Screen && o.puzzles.knows(job);
    Scrap { width: NOTE.width, height: NOTE.depth, yellow, said }
}

impl Interface {
    /// O painel aberto, ou o que acabou de ser resolvido e está saindo da vista.
    pub(super) fn draw_close_up(&self, o: &Office) {
        let Some(job) = o.shown_job() else {
            return;
        };
        let mut bench = self.bench.borrow_mut();
        let raise = o.hand.raise;
        let up = raise * raise * (3.0 - 2.0 * raise);
        self.cover(ink(0.0, 0.0, 0.0, 0.66 * up));
        // Sem as figuras, que fazem parte do programa, não há o que mostrar.
        if bench.ready(job).is_none() {
            return;
        }
        let tools = bench.tools();
        let alarm = (o.panel_alarm / ALARM_SECONDS).clamp(0.0, 1.0);
        let jolt = if alarm > 0.3 { ((o.panel_alarm * 75.0).sin() * 3.0 * alarm).round() } else { 0.0 };
        // Sem a lanterna sobra a luz que houver.
        let light = if o.player.battery.is_on { 1.0 } else { 0.62 };
        let is_open = o.panel.is_some();
        let paper = if is_open { bench.paper(scrap_of(o, job)) } else { None };
        let Some(shown) = &bench.shown else {
            return;
        };
        self.in_middle(|| {
            self.moved((0.0, ((1.0 - up) * 236.0).round()), || {
                self.moved((jolt, 0.0), || {
                    let stage = Stage { ui: self, o, job, shown, tools, light, alarm, solved: !is_open };
                    stage.draw()
                });
                if let Some(paper) = paper {
                    let whole = Rect { x: 0.0, y: 0.0, width: paper.width as f32, height: paper.height as f32 };
                    rl::draw_texture(paper, whole, to_rect(NOTE), ink(light, light, light, 1.0))
                }
            });
            if is_open && raise >= 1.0 {
                self.draw_keys(o, job)
            }
            if is_open && let Some((x, y)) = o.hand.pointer {
                let whole = Rect { x: 0.0, y: 0.0, width: tools.hand.width as f32, height: tools.hand.height as f32 };
                let to = Rect { x: x - FINGERTIP.0, y: y - FINGERTIP.1, width: HAND_SIZE.0, height: HAND_SIZE.1 };
                let shade = Rect { x: to.x + 2.0, y: to.y + 2.5, ..to };
                rl::draw_texture(tools.hand, whole, shade, ink(0.0, 0.0, 0.0, 0.45));
                rl::draw_texture(tools.hand, whole, to, ink(1.0, 1.0, 1.0, 1.0))
            }
        })
    }

    fn draw_keys(&self, o: &Office, job: Job) {
        let keys = match job {
            _ if o.briefing => "[E] ir procurar   Setas ou mouse: tentar",
            Job::Mail => "Mouse ou números   [Enter] confirma",
            Job::Screen => "Mouse, números ou setas e [Enter]",
            Job::Network => "Mouse, ou setas e [Enter]: pegar e ligar",
            Job::Power => "Mouse, ou setas e [Enter]: subir",
            Job::Version => "Mouse, ou setas e [Enter]",
        };
        let grey = ink(0.7, 0.68, 0.6, 1.0);
        self.text(keys, 146.0, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, grey);
        let over = o.hand.pointer.and_then(|at| part_at(job, at)) == Some(Part::Leave);
        let color = if over { ink(1.0, 0.8, 0.35, 1.0) } else { grey };
        self.text("[Esc] sai", LEAVE.x + LEAVE.width * 0.5, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, color);
    }
}

/// Um quadro do objeto.
struct Stage<'a> {
    ui: &'a Interface,
    o: &'a Office,
    job: Job,
    shown: &'a Shown,
    tools: Tools,
    light: f32,
    /// De 1, no instante do erro, a 0.
    alarm: f32,
    solved: bool,
}

impl Stage<'_> {
    /// Um pedaço de uma das figuras do objeto, no lugar dele.
    fn piece(&self, of: Texture, a: Area, cover: f32) {
        let from = Area { x: a.x - OBJECT.x, z: a.z - OBJECT.z, ..a };
        rl::draw_texture(of, cut(from, GRAIN), to_rect(a), ink(self.light, self.light, self.light, cover))
    }

    fn part(&self, from: Area, to: Area) {
        rl::draw_texture(self.tools.parts, cut(from, GRAIN), to_rect(to), ink(self.light, self.light, self.light, 1.0))
    }

    /// Uma das figuras de luz, que não depende da lanterna.
    fn shine(&self, from: Area, to: Area, color: Color) {
        rl::draw_texture(self.tools.lights, cut(from, GRAIN), to_rect(to), color)
    }

    /// O clarão por cima do objeto todo, no meio dele.
    fn flash(&self, color: Color) {
        let of = self.tools.flash;
        let whole = Rect { x: 0.0, y: 0.0, width: of.width as f32, height: of.height as f32 };
        rl::draw_texture(of, whole, Rect { x: -46.0, y: -52.0, width: FLASH, height: FLASH }, color)
    }

    fn lamp(&self, (x, y): (f32, f32), radius: f32, color: u32, level: f32) {
        if level <= 0.0 {
            return;
        }
        let around = |r: f32| Area { x: x - r, z: y - r, width: r * 2.0, depth: r * 2.0 };
        self.shine(FLARE, around(radius * 5.0), colored(color, 1.0, 0.5 * level));
        self.shine(ROUND, around(radius), colored(color, 1.0, level));
        self.shine(FLARE, around(radius * 0.9), ink(1.0, 1.0, 0.9, 0.8 * level))
    }

    /// Pisca devagar, em poucos degraus, para dizer onde a mão está.
    fn pulse(&self) -> f32 {
        0.8 + 0.2 * ((self.o.elapsed * 6.0).sin() * 1.5).round() / 1.5
    }

    fn is_blinking(&self, speed: f32) -> bool {
        // O erro começa aceso.
        let clock = if self.alarm > 0.0 { ALARM_SECONDS - self.o.panel_alarm } else { self.o.elapsed };
        (clock * speed).fract() < 0.55
    }

    fn draw(&self) {
        let (hand, p) = (&self.o.hand, &self.o.puzzles);
        self.piece(self.shown.rest, OBJECT, 1.0);
        let places = panel_parts(self.job);
        let place = |part: Part| places.iter().find(|(of, _)| *of == part).map(|(_, a)| *a);
        let grown = |a: Area| Area { x: a.x - 1.5, z: a.z - 1.5, width: a.width + 3.0, depth: a.depth + 3.0 };
        if let Some((part, _)) = hand.pushed
            && let Some(down) = self.shown.down
            && let Some(a) = place(part)
        {
            self.piece(down, grown(a), 1.0)
        }
        // O que está sob a mão. No ponto, as setas andam pelo visor, que tem a marca dele.
        let under = match hand.pointer {
            Some(at) => part_at(self.job, at),
            None => p.chosen_part(self.job),
        };
        if !self.solved
            && let Some(a) = under.and_then(place)
        {
            let is_pushed = hand.pushed.is_some_and(|(part, _)| Some(part) == under);
            self.piece(self.shown.glow, grown(a), if is_pushed { 0.35 } else { self.pulse() })
        }
        match self.job {
            Job::Mail => self.digits_of_clock(p),
            Job::Screen => self.digits_of_desk(p),
            Job::Power => self.levers(),
            Job::Network => self.cables(p),
            Job::Version => self.versions(p),
        }
        if self.alarm > 0.0 {
            // O clarão vermelho por cima do objeto.
            self.flash(colored(0xff2a12, 1.0, 0.4 * self.alarm))
        }
        if self.solved {
            self.flash(colored(0x59d060, 1.0, 0.22))
        }
        let [right, wrong] = signal_lamps(self.job);
        self.lamp(right, 2.4, 0x5dff6a, f32::from(self.solved));
        self.lamp(wrong, 2.4, 0xff3a22, if self.alarm > 0.0 && self.is_blinking(5.0) { 1.0 } else { 0.0 })
    }

    /// A lista na tela do computador. Só os números: as horas estão no papel.
    fn versions(&self, p: &Puzzles) {
        let ui = self.ui;
        let green = colored(0x9fe2b0, 1.0, 0.95);
        let dim = colored(0x6f9a7c, 1.0, 0.9);
        let head = format!("{} / ROLLBACK", names().deploy_system);
        ui.text(&head, 32.0, 23.0, 0.0, Anchor::Left, 1.0, green);
        ui.fill(30.0, 36.0, 164.0, 1.0, dim);
        for row in 0..VERSIONS {
            let a = row_area(row);
            let is_chosen = row == p.version;
            if is_chosen {
                ui.fill(a.x, a.z, a.width, a.depth, colored(0x3f7a52, 1.0, 0.75))
            }
            let color = if is_chosen { colored(0xeaffef, 1.0, 1.0) } else { green };
            ui.text(&p.solutions.version_name(row), a.x + 6.0, a.z + 2.0, 0.0, Anchor::Left, 1.0, color);
            if row == 0 {
                ui.text("no ar", a.x + a.width - 40.0, a.z + 2.0, 0.0, Anchor::Left, 1.0, if is_chosen { color } else { dim });
            }
        }
        let is_wrong = self.alarm > 0.0;
        let said = if is_wrong { "falhou" } else if self.solved { "certo" } else { "" };
        let color = if is_wrong { colored(0xff5a2a, 1.0, 1.0) } else { green };
        ui.text(said, 34.0, CONFIRM.z + 3.0, 0.0, Anchor::Left, 1.0, color);
        ui.fill(CONFIRM.x, CONFIRM.z, CONFIRM.width, CONFIRM.depth, colored(0x24402e, 1.0, 0.9));
        ui.text("PREPARAR", CONFIRM.x + CONFIRM.width * 0.5, CONFIRM.z + 3.0, 0.0, Anchor::Middle, 1.0, green);
    }

    fn sign(&self, sign: char, a: Area, color: u32) {
        // Os traços apagados aparecem de leve, como em todo visor velho.
        if let Some(all) = sign_picture('8') {
            self.shine(all, a, colored(color, 0.6, 0.1))
        }
        if let Some(from) = sign_picture(sign) {
            self.shine(from, a, colored(color, 1.0, 0.95))
        }
    }

    fn digits_of_clock(&self, p: &Puzzles) {
        let color = if self.solved { 0x62ff78 } else { 0xff4a24 };
        let is_wrong = self.alarm > 0.0;
        for column in 0..CODE {
            let a = column_area(column);
            let digit = char::from(b'0' + p.terminal[column]);
            let sign = match () {
                () if is_wrong && !self.is_blinking(5.0) => ' ',
                () if is_wrong => ['E', 'r', 'r', 'o'][column],
                () if self.solved && !self.is_blinking(4.0) => ' ',
                () => digit,
            };
            self.sign(sign, a, color);
            if column == p.cursor % CODE && !is_wrong && !self.solved && self.is_blinking(1.8) {
                self.ui.fill(
                    (a.x + 3.0).round(),
                    (a.z + a.depth).round(),
                    (a.width - 6.0).round(),
                    2.0,
                    colored(color, 1.0, 0.95),
                )
            }
        }
    }

    fn digits_of_desk(&self, p: &Puzzles) {
        let is_wrong = self.alarm > 0.0;
        for i in 0..CODE {
            let a = Area { x: 34.0 + 23.0 * i as f32, z: 27.0, width: 17.0, depth: 24.0 };
            // Depois do quarto número o visor ainda mostra o que foi digitado, certo ou errado.
            let sign = match () {
                () if is_wrong || self.solved => {
                    if self.is_blinking(5.0) {
                        char::from(b'0' + p.typed[i])
                    } else {
                        ' '
                    }
                }
                () if i < p.typed_len => char::from(b'0' + p.typed[i]),
                () if i == p.typed_len && self.is_blinking(1.8) => '-',
                () => ' ',
            };
            self.sign(sign, a, if is_wrong { 0xff5a2a } else { 0x9fe27a })
        }
    }

    fn levers(&self) {
        for i in 0..LEVERS {
            let (x, up) = (lever_x(i), self.o.hand.levers[i]);
            let y = LEVER_DOWN + (LEVER_UP - LEVER_DOWN) * up;
            self.lamp((x, LAMP_Y), 2.9, if self.solved { 0x5dff6a } else { 0xffa62e }, ((up - 0.8) * 5.0).clamp(0.0, 1.0));
            // A haste encurta ao passar diante do eixo: vem na direção de quem olha.
            let (top, foot) = (y.min(LEVER_AXIS), y.max(LEVER_AXIS));
            if foot - top > 1.0 {
                // Cortada, e não encolhida: os pontos dela continuam do mesmo tamanho.
                let long = (foot - top).round();
                self.part(Area { depth: long, ..ARM }, Area { x: x - 4.0, z: top, width: 8.0, depth: long })
            }
            // Em três tamanhos só.
            let near = 1.0 + 0.08 * (2.0 * (1.0 - (up * 2.0 - 1.0).abs())).round();
            let (width, height) = (GRIP.width * near, GRIP.depth * near);
            let shade = Area { x: x - width * 0.5 + 2.5, z: y - height * 0.5 + 5.0, width, depth: height };
            rl::draw_texture(self.tools.parts, cut(GRIP, GRAIN), to_rect(shade), ink(0.0, 0.0, 0.0, 0.5));
            self.part(GRIP, Area { x: x - width * 0.5, z: y - height * 0.5, width, depth: height })
        }
    }

    /// Um cabo do furo da chapa até a ponta: uma fila de discos, a sombra, a borda, o corpo e o brilho.
    fn cable(&self, i: usize) {
        let (x, y) = self.o.hand.plugs[i];
        let (from, to) = ((port_x(i), GROMMET_Y), (x, y + 38.0));
        let far = (from.0 - to.0).hypot(from.1 - to.1);
        // Com folga: ele barriga para um lado antes de subir.
        let belly = if i.is_multiple_of(2) { 1.0 } else { -1.0 } * (far * 0.16).min(13.0);
        let (one, two) = ((from.0 + belly, from.1 - far * 0.34), (to.0 - belly * 0.6, to.1 + far * 0.4));
        let curve = |t: f32| {
            let s = 1.0 - t;
            let along =
                |a: f32, b: f32, c: f32, d: f32| s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d;
            (along(from.0, one.0, two.0, to.0), along(from.1, one.1, two.1, to.1))
        };
        let steps = (far * 1.15).ceil().max(4.0) as usize;
        let color = cable_ink(i);
        for (radius, off, color, stride) in [
            (3.8, (2.5, 4.0), ink(0.0, 0.0, 0.0, 0.2), 2),
            (3.1, (0.0, 0.0), colored(color, 0.22 * self.light, 1.0), 1),
            (2.4, (-0.1, -0.1), colored(color, 0.62 * self.light, 1.0), 1),
            (1.0, (-0.8, -0.7), colored(color, 1.15 * self.light, 0.75), 1),
        ] {
            for k in (0..=steps).step_by(stride) {
                let (x, y) = curve(k as f32 / steps as f32);
                let to = Area { x: x + off.0 - radius, z: y + off.1 - radius, width: radius * 2.0, depth: radius * 2.0 };
                self.shine(ROUND, to, color)
            }
        }
    }

    fn cables(&self, p: &Puzzles) {
        for (k, at) in rack_lights().enumerate() {
            // Cada luzinha no ritmo dela.
            let beat = (self.o.elapsed * (1.3 + (k * 7 % 5) as f32 * 0.9) + k as f32 * 0.37).fract();
            if beat < 0.45 {
                self.lamp(at, 0.9, if k % 7 == 3 { 0xffa62e } else { 0x4dff7a }, 0.75)
            }
        }
        // O que a mão segura passa por cima dos outros.
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|i| p.holding == Some(*i));
        for i in order {
            self.cable(i);
            let (x, y) = self.o.hand.plugs[i];
            let from = plug_picture(i);
            self.part(from, Area { x: x - from.width * 0.5, z: y, width: from.width, depth: from.depth })
        }
    }
}
