//! A mão no painel aberto: onde fica cada peça dos objetos, o que há debaixo do cursor, o que um toque direto faz
//! e o movimento das peças. As regras de cada painel estão em `rules/puzzle.rs`; o desenho, em `gfx/objects.rs`.
//!
//! As medidas são as do bloco de 320 por 240 em que as telas são desenhadas, como o mouse conta.

use crate::prelude::*;

/// Uma peça que se toca.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Digit(u8),
    Erase,
    Enter,
    /// Uma casa do visor do ponto.
    Column(usize),
    Lever(usize),
    /// A ponta de um cabo solto.
    Plug(usize),
    Port(usize),
    /// O "Esc" escrito embaixo.
    Leave,
}

/// O objeto inteiro, e o papel preso com fita ao lado dele.
pub const OBJECT: Area = Area { x: 4.0, z: 6.0, width: 216.0, depth: 204.0 };
pub const NOTE: Area = Area { x: 222.0, z: 10.0, width: 96.0, depth: 196.0 };
pub const LEAVE: Area = Area { x: 262.0, z: 211.0, width: 56.0, depth: 14.0 };

/// Quanto o acerto fica à vista, com o painel já resolvido.
pub const FAREWELL_SECONDS: f32 = 1.3;
/// Quanto uma tecla fica no fundo.
const PUSH_SECONDS: f32 = 0.13;
/// O corte para a sala que uma alavanca acendeu.
pub const ROOM_CUT_SECONDS: f32 = 1.0;
/// Quanto falta do corte quando a luz dela entra.
pub const ROOM_LIT_AT: f32 = 0.7;

const fn area(x: f32, z: f32, width: f32, depth: f32) -> Area {
    Area { x, z, width, depth }
}

/// Uma casa do visor do ponto.
pub fn column_area(column: usize) -> Area {
    area(63.0 + 26.0 * column as f32, 24.0, 20.0, 28.0)
}

/// Uma tecla do ponto ou do telão, pela ordem de `KEYPAD`.
pub fn key_area(job: Job, key: usize) -> Area {
    let (column, row) = ((key % 3) as f32, (key / 3) as f32);
    if job == Job::Mail {
        area(62.0 + 35.0 * column, 74.0 + 23.0 * row, 30.0, 19.0)
    } else {
        area(26.0 + 36.0 * column, 66.0 + 28.0 * row, 30.0, 22.0)
    }
}

/// O meio de uma alavanca, e a altura do punho dela embaixo e em cima.
pub fn lever_x(lever: usize) -> f32 {
    34.0 + 31.0 * lever as f32
}
pub const LEVER_DOWN: f32 = 121.0;
pub const LEVER_UP: f32 = 75.0;

/// O meio de uma porta e o do lugar em que o cabo do mesmo número descansa.
pub fn port_x(port: usize) -> f32 {
    43.0 + 46.0 * port as f32
}
/// Onde fica a ponta do cabo: solto, diante de uma porta e encaixado.
const PLUG_REST: f32 = 138.0;
const PLUG_NEAR: f32 = 84.0;
const PLUG_IN: f32 = 56.0;

/// O que uma tecla é: a última do ponto confirma, e a do telão está arrancada.
pub fn key_part(job: Job, key: usize) -> Option<Part> {
    match KEYPAD[key] {
        Some(ERASE) => Some(Part::Erase),
        Some(digit) => Some(Part::Digit(digit)),
        None if job == Job::Mail => Some(Part::Enter),
        None => None,
    }
}

/// As peças de um painel e o lugar de cada uma.
pub fn panel_parts(job: Job) -> Vec<(Part, Area)> {
    let keys = || (0..KEYPAD.len()).filter_map(|key| Some((key_part(job, key)?, key_area(job, key))));
    match job {
        Job::Mail => keys().chain((0..CODE).map(|i| (Part::Column(i), column_area(i)))).collect(),
        Job::Screen => keys().collect(),
        Job::Power => (0..LEVERS).map(|i| (Part::Lever(i), area(lever_x(i) - 14.0, 46.0, 28.0, 112.0))).collect(),
        Job::Network => {
            let ports = (0..CABLES).map(|i| (Part::Port(i), area(port_x(i) - 19.0, 24.0, 38.0, 62.0)));
            ports.chain((0..CABLES).map(|i| (Part::Plug(i), area(port_x(i) - 14.0, 130.0, 28.0, 46.0)))).collect()
        }
    }
}

/// O que se toca num ponto do bloco.
pub fn part_at(job: Job, (x, y): (f32, f32)) -> Option<Part> {
    // Um pouco além da beirada ainda é a peça: a mão não precisa ser precisa.
    let holds = |a: Area| x >= a.x - 1.5 && x < a.x + a.width + 1.5 && y >= a.z - 1.5 && y < a.z + a.depth + 1.5;
    let leave = holds(LEAVE).then_some(Part::Leave);
    leave.or_else(|| panel_parts(job).into_iter().find(|(_, a)| holds(*a)).map(|(part, _)| part))
}

/// O que o ponteiro e as teclas de número fizeram num quadro, já nas medidas do bloco.
#[derive(Clone, Copy, Default)]
pub struct Touch {
    pub at: (f32, f32),
    pub moved: bool,
    pub click: bool,
    pub held: bool,
    pub digit: Option<u8>,
    pub erase: bool,
}

/// O que se vê da mão e das peças. Nada disto se salva.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PanelHand {
    /// Onde o cursor está; `None` com quem usa só o teclado.
    pub pointer: Option<(f32, f32)>,
    /// A última peça tocada, e quanto ainda fica no fundo.
    pub pushed: Option<(Part, f32)>,
    /// De 0, fora da imagem, a 1, diante dos olhos.
    pub raise: f32,
    /// De 0, embaixo, a 1.
    pub levers: [f32; LEVERS],
    /// A ponta de cada cabo.
    pub plugs: [(f32, f32); CABLES],
    /// O painel que acabou de ser resolvido, e quanto ainda fica à vista.
    pub farewell: Option<(Job, f32)>,
    /// Quanto ainda dura o corte para a sala que acabou de acender.
    pub showing: f32,
    /// A peça em que o botão desceu, enquanto não sobe.
    grabbed: Option<Part>,
}

impl Puzzles {
    /// A peça que o teclado escolheu.
    pub fn chosen_part(&self, job: Job) -> Option<Part> {
        match job {
            Job::Mail => Some(Part::Column(self.cursor % CODE)),
            Job::Screen => key_part(job, self.cursor % KEYPAD.len()),
            Job::Power => Some(Part::Lever(self.cursor % LEVERS)),
            Job::Network if self.holding.is_some() => Some(Part::Port(self.cursor % CABLES)),
            Job::Network => {
                let cable = self.cursor % CABLES;
                Some(self.cables[cable].map_or(Part::Plug(cable), |port| Part::Port(port as usize)))
            }
        }
    }

    /// Toca direto numa peça, sem levar a mão até ela com as setas.
    pub fn touch(&mut self, job: Job, part: Part) -> Outcome {
        match (job, part) {
            (Job::Mail, Part::Digit(digit)) => {
                let column = self.cursor % CODE;
                self.terminal[column] = digit;
                self.cursor = (column + 1) % CODE;
                Outcome::Step
            }
            (Job::Mail, Part::Erase) => {
                self.cursor = (self.cursor + CODE - 1) % CODE;
                self.terminal[self.cursor] = 0;
                Outcome::Step
            }
            (Job::Mail, Part::Enter) => self.press(job, Press::Use),
            (Job::Mail, Part::Column(column)) => {
                self.cursor = column;
                Outcome::Nothing
            }
            (Job::Screen, Part::Digit(_) | Part::Erase) => {
                let Some(key) = (0..KEYPAD.len()).find(|key| key_part(job, *key) == Some(part)) else {
                    return Outcome::Nothing;
                };
                self.cursor = key;
                self.press(job, Press::Use)
            }
            (Job::Power, Part::Lever(lever)) => {
                self.cursor = lever;
                self.press(job, Press::Use)
            }
            (Job::Network, Part::Plug(cable)) => {
                if self.holding.take() == Some(cable) {
                    // De volta ao lugar.
                    self.cursor = cable;
                    return Outcome::Step;
                }
                self.cursor = cable;
                self.press(job, Press::Use)
            }
            (Job::Network, Part::Port(port)) => {
                if self.holding.is_some() {
                    self.cursor = port;
                    return self.press(job, Press::Use);
                }
                match self.cables.iter().position(|at| *at == Some(port as u8)) {
                    Some(cable) => self.touch(job, Part::Plug(cable)),
                    None => Outcome::Nothing,
                }
            }
            _ => Outcome::Nothing,
        }
    }
}

impl Office {
    /// O painel que se vê: o aberto ou o que acabou de ser resolvido.
    pub fn shown_job(&self) -> Option<Job> {
        match self.panel {
            Some(Panel::Job(job)) => Some(job),
            Some(Panel::Clue(_) | Panel::Sheet(_) | Panel::Discs | Panel::Machine | Panel::Evidence(_)) => None,
            None => self.hand.farewell.map(|(job, _)| job),
        }
    }

    /// Se o mouse é da mão, e não de quem olha em volta.
    pub fn wants_pointer(&self) -> bool {
        matches!(self.panel, Some(Panel::Job(_) | Panel::Discs))
    }

    /// Onde a ponta de um cabo quer estar.
    fn plug_goal(&self, cable: usize) -> (f32, f32) {
        let p = &self.puzzles;
        match (p.cables[cable], self.hand.pointer) {
            (Some(port), _) => (port_x(port as usize), PLUG_IN),
            (None, Some((x, y))) if p.holding == Some(cable) => (x.clamp(12.0, 212.0), (y - 4.0).clamp(24.0, 150.0)),
            (None, None) if p.holding == Some(cable) => (port_x(p.cursor % CABLES), PLUG_NEAR),
            _ => (port_x(cable), PLUG_REST),
        }
    }

    /// As peças já no lugar delas, sem caminho nenhum: ao abrir.
    pub(crate) fn settle_hand(&mut self) {
        self.hand = PanelHand::default();
        self.hand.levers = std::array::from_fn(|i| f32::from(self.puzzles.is_up(i)));
        self.hand.plugs = std::array::from_fn(|i| self.plug_goal(i))
    }

    pub(crate) fn tick_hand(&mut self, delta: f32) {
        // Atingido, ou com outra coisa nas mãos, não há despedida.
        let is_busy =
            self.helpless_left > 0.0 || self.shows_plan() || self.shows_phone() || self.pack.is_open;
        // A tela é da sala: o quadro espera.
        if self.hand.showing > 0.0 {
            let was_dark = self.hand.showing > ROOM_LIT_AT;
            self.hand.showing -= delta;
            if was_dark && self.hand.showing <= ROOM_LIT_AT {
                self.light_the_rooms();
                self.sting(S_FUSE_DONE, -9.0)
            }
            if self.hand.showing > 0.0 && !is_busy {
                return;
            }
            self.end_room_cut()
        }
        self.hand.farewell =
            self.hand.farewell.map(|(job, left)| (job, left - delta)).filter(|(_, left)| *left > 0.0 && !is_busy);
        self.hand.pushed = self.hand.pushed.map(|(part, left)| (part, left - delta)).filter(|(_, left)| *left > 0.0);
        if self.shown_job().is_none() {
            self.hand.raise = 0.0;
            return;
        }
        let leaves = self.hand.farewell.is_some_and(|(_, left)| left < 0.25);
        self.hand.raise = move_toward(self.hand.raise, if leaves { 0.0 } else { 1.0 }, delta * 5.0);
        let part = 1.0 - (-delta * 20.0).exp();
        for i in 0..LEVERS {
            let goal = f32::from(self.puzzles.is_up(i));
            self.hand.levers[i] += (goal - self.hand.levers[i]) * part
        }
        for i in 0..CABLES {
            let (goal, at) = (self.plug_goal(i), self.hand.plugs[i]);
            self.hand.plugs[i] = (at.0 + (goal.0 - at.0) * part, at.1 + (goal.1 - at.1) * part)
        }
    }

    /// O mouse e as teclas de número sobre o painel aberto.
    pub fn touch_panel(&mut self, t: Touch) {
        if self.panel == Some(Panel::Discs) {
            self.touch_discs(t);
            return;
        }
        let Some(Panel::Job(job)) = self.panel else {
            return;
        };
        if self.hand.showing > 0.0 {
            if t.click {
                self.end_room_cut()
            }
            return;
        }
        if let Some(digit) = t.digit {
            self.press_part(job, Part::Digit(digit))
        } else if t.erase {
            self.press_part(job, Part::Erase)
        }
        if t.moved || t.click {
            self.hand.pointer = Some(t.at)
        }
        let under = part_at(job, t.at);
        if t.click && self.panel.is_some() {
            self.hand.grabbed = under;
            match under {
                Some(Part::Leave) => self.close_panel(),
                Some(part) => self.press_part(job, part),
                None => self.briefing = false,
            }
        } else if !t.held
            && let Some(from) = self.hand.grabbed.take()
            && let Some(Part::Port(port)) = under
            && from != Part::Port(port)
            && self.puzzles.holding.is_some()
        {
            // Arrastado até a porta e solto nela.
            self.press_part(job, Part::Port(port))
        }
    }

    fn press_part(&mut self, job: Job, part: Part) {
        if matches!((job, part), (Job::Power | Job::Network, Part::Digit(_) | Part::Erase)) {
            return;
        }
        // Quem mexe no objeto já dispensou a lista do que falta.
        self.briefing = false;
        let before = self.puzzles;
        let outcome = self.puzzles.touch(job, part);
        self.settle_press(job, Some(part), before, outcome)
    }

    /// A sala da última alavanca que subiu, vista de um canto dela, já acesa.
    fn cut_to_the_room(&mut self) {
        let s = &self.puzzles.solutions;
        let Some(room) = self.puzzles.flipped.checked_sub(1).map(|last| s.bookings()[last]) else { return };
        let a = ZONES[BOOKED_ZONES[room]].area;
        let look = v3(a.x + a.width * 0.55, 0.7, a.z + a.depth * 0.45);
        // Nas salas grandes, mais para dentro: o canto fica longe da lâmpada.
        let eye = v3((look.x - 4.6).max(a.x + 0.8), 2.35, (look.z + 4.2).min(a.z + a.depth - 0.8));
        self.hand.showing = ROOM_CUT_SECONDS;
        self.scene_shot = Some(Shot { eye, look, is_apart: true, torch: 0.0, lit: look })
    }

    /// De volta ao quadro, ou ao andar.
    pub(crate) fn end_room_cut(&mut self) {
        if self.hand.showing != 0.0 {
            self.hand.showing = 0.0;
            self.scene_shot = None;
            self.light_the_rooms()
        }
    }

    /// O que cada cabo que acabou de acertar faz no andar: o interfone da recepção toca uma vez, e o celular vibra.
    fn wake_the_services(&mut self, before: Puzzles) {
        let (was, live) = (before.live_ports(), self.puzzles.live_ports());
        let ports = self.puzzles.solutions.ports();
        for port in (0..CABLES).filter(|port| live[*port] && !was[*port]) {
            match SERVICES[ports[port]] {
                "ramais" => self.sound(S_INTERCOM, INTERCOM_AT, 2.0),
                "wi-fi" => {
                    self.sting(S_PHONE, -5.0);
                    self.cues.push(Cue::Vibrate)
                }
                _ => {}
            }
        }
    }

    /// O que se vê e se ouve de um toque, venha do mouse ou do teclado. `before` é como o painel estava.
    pub(crate) fn settle_press(&mut self, job: Job, part: Option<Part>, before: Puzzles, outcome: Outcome) {
        let at = job.stand().point(v3(0.0, 1.4, 0.1));
        if let Some(part) = part {
            self.hand.pushed = Some((part, PUSH_SECONDS))
        }
        match outcome {
            Outcome::Nothing => self.sting(S_FLASHLIGHT, -22.0),
            Outcome::Step => {
                let sound = match job {
                    Job::Mail | Job::Screen => S_PANEL_KEY,
                    Job::Power => S_PANEL_LEVER,
                    Job::Network if self.puzzles.holding.is_some() => S_PANEL_UNPLUG,
                    Job::Network => S_PANEL_PLUG,
                };
                self.sound(sound, at, 0.0);
                self.wake_the_services(before);
                if job == Job::Power {
                    self.cut_to_the_room()
                }
            }
            Outcome::Solved => {
                self.wake_the_services(before);
                self.close_panel();
                self.hand.farewell = Some((job, FAREWELL_SECONDS));
                self.sound(S_PANEL_RIGHT, at, 2.0);
                self.finish_job(job);
                if job == Job::Power {
                    self.cut_to_the_room()
                }
            }
            Outcome::Wrong => {
                // A peça que errou chega ao lugar antes de cair com as outras.
                match (part, before.holding) {
                    (Some(Part::Lever(lever)), _) => self.hand.levers[lever] = 1.0,
                    (Some(Part::Port(port)), Some(cable)) => self.hand.plugs[cable] = (port_x(port), PLUG_IN),
                    _ => {}
                }
                if job == Job::Power && before.flipped > 0 {
                    // As que estavam acesas caem todas.
                    self.sound(S_LEVER_DONE, at, 6.0)
                }
                self.fail_panel(job)
            }
        }
    }
}
