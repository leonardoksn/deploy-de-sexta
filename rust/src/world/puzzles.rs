//! Os puzzles no andar: o painel que se abre em close e o que cada toque nele provoca. O que se lê está em
//! `papers.rs`. As regras de cada painel estão em `rules/puzzle.rs`.

use crate::prelude::*;

/// Quanto o painel fica vermelho depois de um erro.
pub const ALARM_SECONDS: f32 = 0.9;

/// O que está em close: um painel ou um objeto que se lê.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    Job(Job),
    Clue(Clue),
    /// Um papel do mercado.
    Sheet(MarketSheet),
    /// As gavetas de discos.
    Discs,
    /// A máquina velha.
    Machine,
    /// Um ponto do cenário, num plano de perto.
    Evidence(Evidence),
}

/// Os controles de um toque.
pub fn controls_of(press: Press) -> Controls {
    let c = Controls::default();
    match press {
        Press::Left => Controls { step: -1, ..c },
        Press::Right => Controls { step: 1, ..c },
        Press::Up => Controls { lift: -1, ..c },
        Press::Down => Controls { lift: 1, ..c },
        Press::Use => Controls { use_pressed: true, ..c },
    }
}

/// E o contrário: os toques que estes controles são.
fn presses_of(c: Controls) -> impl Iterator<Item = Press> {
    let presses = [
        (c.step < 0, Press::Left),
        (c.step > 0, Press::Right),
        (c.lift < 0, Press::Up),
        (c.lift > 0, Press::Down),
        (c.use_pressed, Press::Use),
    ];
    presses.into_iter().filter(|(is_pressed, _)| *is_pressed).map(|(_, press)| press)
}

/// O toque com que o ponto recusa uma senha.
const REFUSED_DB: f32 = -6.0;

impl Office {
    pub fn clue_place(&self, clue: Clue) -> CluePlace {
        let hung = self.papers.iter().find(|(other, _)| *other == clue).map(|(_, place)| *place);
        hung.unwrap_or_else(|| clue_place(clue, self.puzzles.solutions.rooms))
    }

    /// A caixa que `E` pega.
    pub fn clue_box(&self, clue: Clue) -> Solid {
        let p = self.clue_place(clue);
        if p.flat {
            Solid::centered(p.at.add(v3(0.0, 0.05, 0.0)), v3(0.45, 0.2, 0.45), 0)
        } else {
            Solid::turned(p.at, radians(p.turn), v3(0.0, 0.0, 0.05), v3(0.4, 0.45, 0.12), 0)
        }
    }

    pub fn open_panel(&mut self, job: Job) {
        if self.sabotage.is_done(job) {
            return;
        }
        self.discovered[job.index()] = true;
        if let Some(lack) = self.lacks(job) {
            self.sound(S_SWITCH, job.stand().point(v3(0.0, 1.2, 0.2)), -6.0);
            self.player_lacks(lack);
            return;
        }
        self.puzzles.rest_hand();
        self.briefing = !self.knows_the_answer(job);
        self.panel = Some(Panel::Job(job));
        self.panel_alarm = 0.0;
        self.drop_act();
        self.settle_hand();
        self.sting(S_FLASHLIGHT, -12.0)
    }

    /// Ler é guardar: daí em diante está no inventário. Na primeira vez ele comenta, e o que estiver escrito atrás
    /// fica por virar.
    pub fn read_clue(&mut self, clue: Clue) {
        if !self.puzzles.has_read(clue) {
            self.puzzles.read_clue(clue);
            match clue {
                Clue::WorkOrder => self.mark(Marco::ServiceOrder),
                Clue::Card => self.mark(Marco::BoardCard),
                Clue::Roster => self.mark(Marco::Roster),
                Clue::Badge => {
                    self.pockets.take(Find::FirstBadge);
                    self.jot(Jot::Of(Event::ForgottenBadge))
                }
                // O que está ao lado dela vai junto, sem pensar.
                Clue::Planner => self.pockets.take(Find::Adapter),
                Clue::Photo => self.jot(Jot::Of(Event::Photo)),
                _ => {}
            }
            self.pack.unturned[clue as usize] = clue_back_from(clue) != usize::MAX;
            self.chat(Speaker::Player, PLAYER_READS, clue as usize)
        }
        self.panel = Some(Panel::Clue(clue));
        self.pack.exam = Some(Exam::of(Kept::Paper(clue), true));
        self.pack.touch = PackTouch::default();
        self.pack.pointer = None;
        self.drop_act();
        self.sting(S_PICKUP, -6.0)
    }

    /// O erro num painel se ouve no andar todo, por mais paredes que haja: se ele está em cena, vem ver.
    pub(crate) fn call_him_to(&mut self, at: Vec3) {
        self.loud_noise(at);
        if self.villain.active {
            self.villain.noise = Some(at)
        }
    }

    pub fn close_panel(&mut self) {
        if let Some(panel) = self.panel.take() {
            self.puzzles.holding = None;
            if matches!(panel, Panel::Clue(_) | Panel::Sheet(_)) {
                self.pack.exam = None
            }
            if matches!(panel, Panel::Evidence(_)) {
                self.scene_shot = None
            }
            self.end_room_cut()
        }
    }

    pub fn press_panel(&mut self, job: Job, press: Press) {
        let before = self.puzzles;
        let part = if press == Press::Use { before.chosen_part(job) } else { None };
        let outcome = self.puzzles.press(job, press);
        // No ponto e no computador, `E` é a tecla de confirmar.
        let part = part.map(|part| if job == Job::Mail { Part::Enter } else { part });
        self.settle_press(job, part, before, outcome)
    }

    /// O que um erro provoca no andar. O objeto treme e fica vermelho enquanto `panel_alarm` dura.
    pub(crate) fn fail_panel(&mut self, job: Job) {
        self.panel_alarm = ALARM_SECONDS;
        if job == Job::Mail {
            // O ponto só recusa: um toque curto, que não passa da sala.
            self.sound(S_PANEL_WRONG, job.stand().at, REFUSED_DB);
            return;
        }
        self.puzzle_noise = Some(job.stand().at);
        self.cues.push(Cue::Mistake { job, at: job.stand().point(v3(0.0, 1.4, 0.1)) });
        let at = job.stand().at;
        self.call_him_to(at);
        // A alavanca errada se ouve de longe.
        if job == Job::Power {
            self.raise_a_din(at, Din::Forced)
        }
    }

    /// Com o painel aberto as teclas são dele: sobram a lanterna e o agachar, que larga os que se usam em pé. O andar não espera.
    pub fn tick_panel(&mut self, delta: f32, c: Controls) -> Controls {
        self.panel_alarm = (self.panel_alarm - delta).max(0.0);
        self.tick_hand(delta);
        let Some(panel) = self.panel else {
            if c.ahead != 0.0 || c.right != 0.0 {
                self.end_room_cut()
            }
            return c;
        };
        // O celular, a planta e a mochila tomam o lugar dele.
        if c.phone_pressed || c.plan_pressed || c.pack_pressed || self.player.spot.is_some() {
            self.close_panel();
            return c;
        }
        // Um aparelho de tela e teclado se usa em pé: quem se abaixa sai dele.
        let ducks = if self.crouch_toggle { c.crouch_pressed } else { c.crouch };
        if ducks && matches!(panel, Panel::Job(job) if standing_place(Target::Task(job)).is_some()) {
            self.close_panel();
            return c;
        }
        match panel {
            // O papel recém-pego se examina como qualquer item: gira, vira e chega perto.
            Panel::Clue(_) | Panel::Sheet(_) => {
                let touch = self.take_touch();
                if self.turn_exam(delta, c, touch) {
                    self.close_panel()
                }
            }
            Panel::Discs => {
                self.tick_discs(delta);
                for press in presses_of(c) {
                    self.discs.pointer = None;
                    self.press_discs(press)
                }
            }
            Panel::Machine => self.tick_machine_panel(delta, c),
            Panel::Evidence(_) => self.tick_evidence(c),
            // A lista do que falta: `E` fecha e vai procurar; uma seta mostra o painel.
            Panel::Job(_) if self.briefing => {
                if c.use_pressed {
                    self.close_panel()
                } else if c.step != 0 || c.lift != 0 {
                    self.briefing = false
                }
            }
            // No corte para a sala, um toque só volta ao quadro.
            Panel::Job(_) if self.hand.showing > 0.0 => {
                if presses_of(c).next().is_some() {
                    self.end_room_cut()
                }
            }
            Panel::Job(job) => {
                for press in presses_of(c) {
                    // Quem usa as setas largou o mouse.
                    self.hand.pointer = None;
                    if self.panel.is_some() {
                        self.press_panel(job, press)
                    }
                }
            }
        }
        Controls {
            ahead: 0.0,
            right: 0.0,
            run: false,
            aim: false,
            use_pressed: false,
            use_held: false,
            throw_pressed: false,
            fire_pressed: false,
            slam_pressed: false,
            slot_pressed: None,
            step: 0,
            lift: 0,
            turn: 0.0,
            tilt: 0.0,
            ..c
        }
    }

    /// Se já viu tudo de que se tira a resposta deste painel: os papéis e, na rede e na energia, um ponto do cenário.
    pub fn knows_the_answer(&self, job: Job) -> bool {
        self.puzzles.knows(job) && self.unseen_point(job).is_none()
    }

    /// O toque que daria quem leu os objetos e juntou as partes, para quem joga sozinho.
    pub fn known_press(&self) -> Option<Press> {
        let Some(Panel::Job(job)) = self.panel else {
            return None;
        };
        if !self.knows_the_answer(job) {
            return None;
        }
        self.puzzles.next_press(job, &self.puzzles.solutions)
    }
}
