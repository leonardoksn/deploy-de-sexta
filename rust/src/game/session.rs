//! Flow of the game: title, play, pause, options, capture and end. Knows nothing of the window, so
//! that all of it can be tested; `game.blood` gives it the input and shows what it says.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    Caught,
    Won,
}

/// What happens to the sounds that are playing when the screen changes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hush {
    Keep,
    Freeze,
    Thaw,
    Clear,
}

/// Steps per second of the simulation, whatever the picture does.
pub const TICK: f32 = 0.016666668;

/// What a row of a menu does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Start,
    /// From the saved game.
    Continue,
    Resume,
    Options,
    Quit,
    Volume,
    WindowMode,
    FrameLimit,
    Graphics,
    Quality,
    Retro,
    CrouchMode,
    CameraMode,
    Back,
    Retry,
    Again,
}

pub struct Row {
    pub action: Action,
    pub label: String,
    pub y: f32,
}

/// One frame of keys and mouse, already in pixels of the 320x240 picture.
#[derive(Clone, Copy)]
pub struct Input {
    pub controls: Controls,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    /// The key that uses things also tries again.
    pub use_key: bool,
    pub escape: bool,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub pointer_moved: bool,
    /// The left button: pressed now, and still down.
    pub click: bool,
    pub drag: bool,
    /// Quanto o mouse andou neste quadro, em pontos da janela, mesmo com o cursor parado na beirada dela.
    pub pointer_by: (f32, f32),
    /// O que se digita num painel aberto.
    pub digit: Option<u8>,
    pub erase: bool,
    /// No exame de um item: `V` vira, a roda do mouse aproxima e as setas no fundo giram (direita, cima).
    pub flip: bool,
    pub wheel: i32,
    pub spin: (i32, i32),
    /// As setas para os lados, e só elas: com o celular na mão, `A` e `D` são de quem anda.
    pub side: i32,
    /// Quanto de imagem sobra de cada lado do bloco de 320 por 240: diz onde o celular está.
    pub margin: (f32, f32),
    /// Troca entre os planos fixos e a câmera de ombro.
    pub view_pressed: bool,
    pub focused: bool,
    /// O último comando veio de um controle: as telas dizem os botões dele.
    pub pad: bool,
    /// Só na sala de treino: trocar de alvo e repor tudo.
    pub training_next: bool,
    pub training_reset: bool,
}

/// Segundos de partida até dizer que a câmera de ombro existe.
const CAMERA_TOLD_AT: f32 = 15.0;
const CAMERA_NOTICE: &str = "[V] A câmera fica no seu ombro: gire com o mouse ou as setas.";

impl Default for Input {
    fn default() -> Input {
        Input {
            controls: Controls::default(),
            up: false,
            down: false,
            left: false,
            right: false,
            confirm: false,
            use_key: false,
            escape: false,
            pointer_x: 0.0,
            pointer_y: 0.0,
            pointer_moved: false,
            click: false,
            drag: false,
            pointer_by: (0.0, 0.0),
            digit: None,
            erase: false,
            flip: false,
            wheel: 0,
            spin: (0, 0),
            side: 0,
            margin: (0.0, 0.0),
            view_pressed: false,
            focused: true,
            pad: false,
            training_next: false,
            training_reset: false,
        }
    }
}

pub const SLIDER_LEFT: f32 = 90.0;
pub const SLIDER_WIDTH: f32 = 140.0;
pub const VOLUME_STEP: f32 = 0.05;

pub struct Session {
    /// Onde uma partida nova começa.
    pub first: Map,
    pub plan: Plan,
    pub office: Office,
    pub hud: Hud,
    /// `Input::pad` do último quadro.
    pub pad: bool,
    pub screen: Screen,
    pub in_options: bool,
    /// The row of the menu that is chosen.
    pub cursor: usize,
    /// A bar follows the mouse only when the button went down on it.
    pub grabbed: bool,
    pub settings: Settings,
    /// Whether something besides the processor draws: what the automatic graphics go by.
    pub has_card: bool,
    /// Whoever draws knows how to do the retro look, and the options show it.
    pub offers_retro: bool,
    /// Tells `Game` to write the settings to the disk.
    pub must_save: bool,
    /// The saved game, if there is one: whoever runs the session reads it from the disk at the start.
    pub saved: Option<Snapshot>,
    /// The file is of a floor that no longer exists: the title says so.
    pub has_old_save: bool,
    /// Whether this night saved it or came from it: only then is it where one goes back to.
    pub is_saved_night: bool,
    /// Tells `Game` to write `saved` to the disk.
    pub must_save_game: bool,
    pub wants_to_quit: bool,
    pub with_villain: bool,
    pub attempts: usize,
    pub seed: usize,
    pub left_over: f32,
    /// Seconds played in this match.
    pub play_time: f32,
    pub reason: Reason,
    /// After a capture the player has to look at him for a moment; the end also waits before its menu.
    pub locked_left: f32,
    /// Segundos desde que a tela abriu.
    pub shown_for: f32,
    /// Presses seen by a frame that had no step of the simulation.
    pub pending: Controls,
    pub shown_step: Goal,
    /// No mercado o passo muda sem que `Goal` mude.
    pub shown_objective: String,
}

impl Session {
    pub fn new(plan: &Plan, seed: usize) -> Session {
        Session {
            first: plan.map,
            office: Office::new(plan, seed),
            plan: plan.clone(),
            seed,
            hud: Hud::default(),
            pad: false,
            screen: Screen::Title,
            in_options: false,
            cursor: 0,
            grabbed: false,
            settings: Settings::default(),
            has_card: true,
            offers_retro: false,
            must_save: false,
            saved: None,
            has_old_save: false,
            is_saved_night: false,
            must_save_game: false,
            wants_to_quit: false,
            with_villain: true,
            attempts: 0,
            left_over: 0.0,
            play_time: 0.0,
            reason: Reason::Unknown,
            locked_left: 0.0,
            shown_for: 0.0,
            pending: Controls::default(),
            shown_step: Goal::Network,
            shown_objective: String::new(),
        }
    }

    /// Constrói o lugar de um salvamento, ou o do começo, quando não é o de agora.
    fn move_to(&mut self, map: Map) {
        if self.plan.map != map {
            self.plan = Plan::of(map, self.plan.font.clone())
        }
    }

    pub fn show_title(&mut self) {
        self.move_to(self.first);
        self.attempts = 0;
        self.play_time = 0.0;
        self.office = Office::new(&self.plan, self.seed);
        self.go(Screen::Title)
    }

    /// A whole new match.
    pub fn start_attempt(&mut self) {
        self.seed += 1;
        self.play_time = 0.0;
        self.is_saved_night = false;
        self.move_to(self.first);
        self.office = Office::new(&self.plan, self.seed);
        if !self.with_villain {
            self.office.without_villain()
        }
        self.office.begin();
        self.enter_match()
    }

    /// The saved night again.
    pub fn load(&mut self) {
        let Some(map) = self.saved.as_ref().map(|saved| saved.map) else { return };
        self.move_to(map);
        let Some(saved) = &self.saved else { return };
        self.office = Office::restore(&self.plan, saved, self.with_villain);
        self.seed = saved.seed as usize;
        self.play_time = saved.play_time;
        self.is_saved_night = true;
        self.enter_match()
    }

    /// A sala montada de novo, para este alvo.
    pub fn train(&mut self, target: TrainingTarget) {
        self.office = Office::new(&self.plan, self.seed);
        self.office.set_up_training(target);
        self.office.begin();
        self.enter_match()
    }

    /// As duas teclas da sala de treino. Devolve se a sala foi montada de novo.
    fn ask_the_training(&mut self, input: Input) -> bool {
        let Some(target) = self.office.training.as_ref().map(|t| t.target) else { return false };
        if input.training_next {
            self.train(target.next())
        } else if input.training_reset {
            self.train(target)
        }
        input.training_next || input.training_reset
    }

    fn keep_night(&mut self) {
        // A sala de treino nunca toca na partida salva.
        if self.office.training.is_some() {
            return;
        }
        self.saved = Some(Snapshot { play_time: self.play_time, ..self.office.snapshot() });
        self.is_saved_night = true;
        self.must_save_game = true;
        self.has_old_save = false;
        self.hud.notice = "Partida salva.".to_string();
        self.hud.notice_left = 3.0
    }

    /// After a capture: back to the save of this night; without one, to the last checkpoint, or a whole
    /// new match without that either.
    pub fn try_again(&mut self) {
        // Na luta e na fuga volta-se a elas, e não a um ponto de antes.
        if let Some(point) = self.office.finale.rewind.take()
            && self.office.marcos.has(Marco::FirstDrive)
        {
            self.office = Office::restore(&self.plan, &point, self.with_villain);
            self.office.finale.rewind = Some(point);
            return self.enter_match();
        }
        if self.is_saved_night && self.saved.is_some() {
            return self.load();
        }
        let Some(point) = self.office.sabotage.checkpoint.clone() else {
            self.start_attempt();
            return;
        };
        // O que o jogador leu continua lido: ele não esquece por ter sido pego.
        let read = self.office.puzzles.read;
        // Nem perde a planta, nem o que anotou nela.
        let (has_plan, visited, searched) = (self.office.pockets.has(Find::Plan), self.office.visited, self.office.searched);
        let discovered = self.office.discovered;
        let marks: Vec<(bool, bool)> = self.office.doors.iter().map(|door| (door.tried, door.crossed)).collect();
        self.office = Office::resume(&self.plan, self.seed, point, self.with_villain);
        self.office.puzzles.read = read;
        (self.office.visited, self.office.searched, self.office.discovered) = (visited, searched, discovered);
        self.office.pockets.finds[Find::Plan as usize] |= has_plan;
        for (door, (tried, crossed)) in self.office.doors.iter_mut().zip(marks) {
            (door.tried, door.crossed) = (tried && door.locked, crossed)
        }
        self.enter_match()
    }

    fn enter_match(&mut self) {
        self.attempts += 1;
        self.hud = Hud::default();
        self.left_over = 0.0;
        self.pending = Controls::default();
        self.shown_step = self.office.goal();
        self.shown_objective = self.office.objective();
        self.hud.show_objective(&self.shown_objective);
        self.go(Screen::Playing)
    }

    /// Between two frames, given the screen and the number of attempts of the first one.
    pub fn hush(&self, screen: Screen, attempts: usize) -> Hush {
        if self.attempts != attempts {
            return Hush::Clear;
        }
        if (self.screen == Screen::Paused) == (screen == Screen::Paused) {
            return Hush::Keep;
        }
        if self.screen == Screen::Paused { Hush::Freeze } else { Hush::Thaw }
    }

    pub fn go(&mut self, next: Screen) {
        self.screen = next;
        self.in_options = false;
        self.shown_for = 0.0;
        self.cursor = 0;
    }

    /// The rows of whatever menu is open. None while playing, nor just after a capture or the end.
    pub fn rows(&self) -> Vec<Row> {
        if self.in_options {
            let set = self.settings;
            let row = |action, label, y| Row { action, label, y };
            let graphics = match set.graphics {
                Graphics::Automatic if set.look(self.has_card).is_some() => "automático (Alto)",
                Graphics::Automatic => "automático (Leve)",
                Graphics::High => "Alto",
                Graphics::Light => "Leve",
            };
            let mut rows = vec![
                row(Action::Volume, format!("Volume: {}%", (set.volume * 100.0).round() as usize), 70.0),
                row(Action::WindowMode, format!("Tela: {}", if set.fullscreen { "cheia" } else { "janela" }), 96.0),
                row(Action::FrameLimit, format!("Quadros por segundo: {}", set.frame_limit), 110.0),
                row(Action::Graphics, format!("Gráficos: {graphics}"), 124.0),
                row(Action::Quality, format!("Qualidade do Alto: {}", set.quality.name()), 138.0),
                row(Action::Back, "Voltar".to_string(), 156.0),
            ];
            if self.offers_retro {
                let on = if set.retro { "ligado" } else { "desligado" };
                rows.insert(rows.len() - 1, row(Action::Retro, format!("Visual retrô: {on}"), 152.0));
                if let Some(back) = rows.last_mut() {
                    back.y = 170.0
                }
            }
            if let Some(back) = rows.pop() {
                let hold = if set.crouch_toggle { "alternar" } else { "segurar" };
                rows.push(row(Action::CrouchMode, format!("Agachar: {hold}"), back.y));
                let camera = if set.own_camera == Some(true) { "no ombro" } else { "planos fixos" };
                rows.push(row(Action::CameraMode, format!("Câmera [V]: {camera}"), back.y + 14.0));
                rows.push(Row { y: back.y + 28.0, ..back });
            }
            return rows;
        }
        match self.screen {
            Screen::Title => {
                let mut rows = vec![
                    Row { action: Action::Start, label: "Entrar".to_string(), y: 126.0 },
                    Row { action: Action::Options, label: "Opções".to_string(), y: 141.0 },
                    Row { action: Action::Quit, label: "Sair".to_string(), y: 156.0 },
                ];
                if self.saved.is_some() {
                    rows.insert(0, Row { action: Action::Continue, label: "Continuar".to_string(), y: 111.0 })
                }
                rows
            }
            Screen::Paused => vec![
                Row { action: Action::Resume, label: "Continuar".to_string(), y: 94.0 },
                Row { action: Action::Options, label: "Opções".to_string(), y: 109.0 },
                Row { action: Action::Quit, label: "Sair do jogo".to_string(), y: 124.0 },
            ],
            Screen::Caught => {
                if self.locked_left > 0.0 {
                    Vec::new()
                } else {
                    vec![Row { action: Action::Retry, label: "[E] Tentar de novo".to_string(), y: 208.0 }]
                }
            }
            Screen::Won if self.locked_left > 0.0 => Vec::new(),
            Screen::Won => vec![
                Row { action: Action::Again, label: "Jogar de novo".to_string(), y: 200.0 },
                Row { action: Action::Quit, label: "Sair".to_string(), y: 215.0 },
            ],
            Screen::Playing => Vec::new(),
        }
    }
}

impl Session {
    /// One frame.
    pub fn advance(&mut self, delta: f32, input: Input) {
        self.pad = input.pad;
        if self.screen == Screen::Playing {
            if input.escape && self.office.panel.is_some() {
                self.office.close_panel()
            } else if input.escape && self.office.player.paper.is_open {
                self.office.close_plan()
            } else if input.escape && self.office.pack.is_open && self.office.pack.exam.is_some() {
                // Do exame volta-se ao inventário.
                self.office.pack.exam = None
            } else if input.escape && self.office.pack.is_open {
                self.office.pack.is_open = false
            } else if input.escape && self.office.phone_takes_pointer() {
                self.office.back_on_phone()
            } else if input.escape || !input.focused {
                self.go(Screen::Paused)
            } else {
                if input.view_pressed && self.turns_camera() {
                    self.change_camera()
                }
                if self.ask_the_training(input) {
                    return;
                }
                let mut controls = self.hand_on_panel(input);
                if self.office.training.is_some() {
                    // Não há celular nem planta: os botões deles trocam o alvo.
                    (controls.phone_pressed, controls.plan_pressed) = (false, false)
                }
                let controls = self.hand_on_phone(input, controls);
                self.play(delta, controls)
            }
            return;
        }
        self.locked_left -= delta;
        self.shown_for += delta;
        if self.screen == Screen::Caught && input.use_key && self.locked_left <= 0.0 {
            self.try_again();
            return;
        }
        if input.escape {
            if self.in_options {
                self.close_options()
            } else if self.screen == Screen::Paused {
                self.go(Screen::Playing)
            }
            return;
        }
        self.use_menu(input)
    }

    /// Se o cursor fica preso: só anda solto nos menus, sobre um painel aberto e sobre o celular, que desenham o
    /// deles.
    pub fn catches_pointer(&self) -> bool {
        self.screen == Screen::Playing && !self.office.wants_pointer()
            && !self.office.wants_cursor()
            && !self.office.phone_takes_pointer()
    }

    /// Se o mouse e as setas são da câmera de ombro: com a planta aberta, as teclas são dela.
    pub fn turns_camera(&self) -> bool {
        self.catches_pointer() && !self.office.player.paper.is_open
    }

    fn change_camera(&mut self) {
        self.settings.own_camera = Some(self.settings.own_camera != Some(true));
        self.must_save = true
    }

    /// Uma vez só, com as primeiras falas já ditas: depois, a tecla está nas opções.
    fn tell_of_the_camera(&mut self) {
        let is_time = self.play_time > CAMERA_TOLD_AT && self.hud.notice_left <= 0.0 && self.turns_camera();
        if self.settings.own_camera.is_none() && is_time {
            self.office.notice(CAMERA_NOTICE);
            self.settings.own_camera = Some(false);
            self.must_save = true
        }
    }

    /// Com o celular diante dos olhos, o mouse, o Enter e as setas para os lados são dele.
    fn hand_on_phone(&mut self, input: Input, c: Controls) -> Controls {
        if !self.office.phone_takes_pointer() {
            return c;
        }
        self.office.touch_phone(PhoneTouch {
            at: (input.pointer_x, input.pointer_y),
            moved: input.pointer_moved,
            click: input.click,
            margin: input.margin,
        });
        // O espaço é de quem atira, e o clique já fez o que tinha de fazer.
        let enter = input.confirm && !c.fire_pressed;
        Controls {
            use_pressed: c.use_pressed || enter,
            list_step: c.list_step + input.side,
            fire_pressed: c.fire_pressed && !input.click,
            ..c
        }
    }

    /// Com um painel aberto, o mouse, os números e o Enter são dele. O que sobra é de quem anda.
    fn hand_on_panel(&mut self, input: Input) -> Controls {
        let c = input.controls;
        if self.office.wants_cursor() {
            // No inventário e no exame o clique é do cursor, e não da mão; `E` e Enter fazem o mesmo.
            self.office.touch_pack(PackTouch {
                at: (input.pointer_x, input.pointer_y),
                moved: input.pointer_moved,
                click: input.click,
                held: input.drag,
                dragged: input.pointer_by,
                flip: input.flip,
                wheel: input.wheel,
                spin: input.spin,
            });
            let fires = c.fire_pressed && !input.click;
            return Controls { use_pressed: c.use_pressed || (input.confirm && !c.fire_pressed), fire_pressed: fires, ..c };
        }
        if !self.office.wants_pointer() {
            return c;
        }
        self.office.touch_panel(Touch {
            at: (input.pointer_x, input.pointer_y),
            moved: input.pointer_moved,
            click: input.click,
            held: input.drag,
            digit: input.digit,
            erase: input.erase,
        });
        // O toque que resolveu não vira outra coisa na mão de quem ficou de pé.
        let is_open = self.office.panel.is_some();
        let confirms = is_open && (c.use_pressed || input.confirm);
        Controls { use_pressed: confirms, slot_pressed: None, fire_pressed: false, ..c }
    }

    pub fn use_menu(&mut self, input: Input) {
        let rows = self.rows();
        if rows.is_empty() {
            return;
        }
        if input.down {
            self.cursor = (self.cursor + 1) % rows.len();
        }
        if input.up {
            self.cursor = (self.cursor + rows.len() - 1) % rows.len();
        }
        if self.cursor >= rows.len() {
            self.cursor = 0;
        }
        let mut pointed = false;
        for i in 0..rows.len() {
            let tall: f32 = if rows[i].action == Action::Volume { 26.0 } else { 14.0 };
            let inside = input.pointer_y >= rows[i].y - 1.0
                && input.pointer_y < rows[i].y + tall - 1.0
                && (input.pointer_x - 160.0).abs() < 90.0;
            if !inside {
                continue;
            }
            pointed = true;
            if (input.pointer_moved && !self.grabbed) || input.click {
                self.cursor = i;
            }
        }
        let action = rows[self.cursor].action;
        self.grabbed =
            input.drag && (self.grabbed || (input.click && pointed && action == Action::Volume));
        match action {
            Action::Volume => {
                let mut ratio: Option<f32> = None;
                if self.grabbed {
                    ratio = Some(((input.pointer_x - SLIDER_LEFT) / SLIDER_WIDTH).clamp(0.0, 1.0));
                }
                let steps: f32 = if input.right == input.left {
                    0.0
                } else if input.right {
                    1.0
                } else {
                    -1.0
                };
                if ratio.is_some() || steps != 0.0 {
                    self.slide(ratio, steps)
                }
            }
            _ => {
                if input.confirm || (input.click && pointed) {
                    self.choose(action)
                }
            }
        }
    }

    /// To a place on the bar, or so many steps to the right.
    pub fn slide(&mut self, ratio: Option<f32>, steps: f32) {
        let wanted = ratio.unwrap_or(self.settings.volume + steps * VOLUME_STEP);
        self.settings.volume = ((wanted / VOLUME_STEP).round() * VOLUME_STEP).clamp(0.0, 1.0)
    }

    pub fn choose(&mut self, action: Action) {
        match action {
            Action::Start => self.start_attempt(),
            Action::Continue => self.load(),
            Action::Retry => self.try_again(),
            Action::Resume => self.go(Screen::Playing),
            Action::Options => {
                self.in_options = true;
                self.cursor = 0;
            }
            Action::WindowMode => {
                self.settings.fullscreen = !self.settings.fullscreen;
            }
            Action::FrameLimit => {
                self.settings.frame_limit = if self.settings.frame_limit == 30 { 60 } else { 30 };
            }
            Action::Graphics => self.settings.change_graphics(),
            Action::Quality => {
                self.settings.quality = self.settings.quality.next();
                self.settings.is_high_too_heavy = false
            }
            Action::Retro => self.settings.retro = !self.settings.retro,
            Action::CrouchMode => self.settings.crouch_toggle = !self.settings.crouch_toggle,
            Action::CameraMode => self.change_camera(),
            Action::Back => self.close_options(),
            Action::Again => self.show_title(),
            Action::Quit => {
                self.must_save = true;
                self.wants_to_quit = true;
            }
            Action::Volume => {}
        }
    }

    pub fn close_options(&mut self) {
        self.in_options = false;
        self.must_save = true;
        // Back on the row that opened them.
        self.cursor = self.rows().iter().position(|row| row.action == Action::Options).unwrap_or(0);
    }

    /// Runs the steps that fit in the frame. The cues stay in the office for whoever plays the sounds.
    pub fn play(&mut self, delta: f32, controls: Controls) {
        let mut c = Controls {
            use_pressed: controls.use_pressed || self.pending.use_pressed,
            light_pressed: controls.light_pressed || self.pending.light_pressed,
            throw_pressed: controls.throw_pressed || self.pending.throw_pressed,
            fire_pressed: controls.fire_pressed || self.pending.fire_pressed,
            slam_pressed: controls.slam_pressed || self.pending.slam_pressed,
            crouch_pressed: controls.crouch_pressed || self.pending.crouch_pressed,
            phone_pressed: controls.phone_pressed || self.pending.phone_pressed,
            pack_pressed: controls.pack_pressed || self.pending.pack_pressed,
            slot_pressed: controls.slot_pressed.or(self.pending.slot_pressed),
            step: controls.step + self.pending.step,
            lift: controls.lift + self.pending.lift,
            list_step: controls.list_step + self.pending.list_step,
            plan_pressed: controls.plan_pressed || self.pending.plan_pressed,
            wing_pressed: controls.wing_pressed || self.pending.wing_pressed,
            here_pressed: controls.here_pressed || self.pending.here_pressed,
            floor_pressed: controls.floor_pressed || self.pending.floor_pressed,
            turn: controls.turn + self.pending.turn,
            tilt: controls.tilt + self.pending.tilt,
            ..controls
        };
        self.office.crouch_toggle = self.settings.crouch_toggle;
        self.play_time += delta;
        self.tell_of_the_camera();
        // Com a planta aberta, `V` é dela, e ela o diz: as duas dicas não ficam juntas.
        if self.office.player.paper.is_open && self.hud.notice == CAMERA_NOTICE {
            self.hud.notice_left = 0.0
        }
        // After a hitch the game slows down instead of jumping.
        self.left_over += delta.min(0.1);
        while self.left_over >= TICK {
            self.left_over -= TICK;
            self.office.tick(TICK, c);
            // The presses and the turn count only once.
            c = Controls {
                use_pressed: false,
                light_pressed: false,
                throw_pressed: false,
                fire_pressed: false,
                slam_pressed: false,
                crouch_pressed: false,
                phone_pressed: false,
                pack_pressed: false,
                slot_pressed: None,
                step: 0,
                lift: 0,
                list_step: 0,
                plan_pressed: false,
                wing_pressed: false,
                here_pressed: false,
                floor_pressed: false,
                turn: 0.0,
                tilt: 0.0,
                ..c
            };
        }
        self.pending = c;
        self.hud.update(delta);
        self.take_cues()
    }

    pub fn take_cues(&mut self) {
        let seconds = self.office.tuning.message_seconds;
        let cues = std::mem::take(&mut self.office.cues);
        let mut saves = false;
        for cue in &cues {
            self.hud.take(cue, seconds);
            match cue {
                Cue::Save => saves = true,
                Cue::Caught(reason) => {
                    if self.screen != Screen::Playing {
                        continue;
                    }
                    self.reason = *reason;
                    let t = &self.office.tuning;
                    self.locked_left = t.capture_look_seconds;
                    self.go(Screen::Caught)
                }
                Cue::Won if self.screen == Screen::Playing => {
                    self.locked_left = self.office.tuning.end_look_seconds;
                    self.go(Screen::Won)
                }
                _ => {}
            }
        }
        self.office.cues = cues;
        if saves {
            self.keep_night()
        }
        let step = self.office.goal();
        let now = self.office.objective();
        if self.screen != Screen::Playing || step == Goal::Done || (step == self.shown_step && now == self.shown_objective)
        {
            return;
        }
        self.shown_step = step;
        self.hud.show_objective(&now);
        self.shown_objective = now
    }
}

/// Minutes and seconds.
pub fn clock_text(seconds: f32) -> String {
    let whole = seconds as usize;
    format!("{}:{}{}", whole / 60, whole % 60 / 10, whole % 10)
}

pub fn reason_text(reason: Reason) -> String {
    match reason {
        Reason::Unknown => "Ele encontrou você.".to_string(),
        Reason::Sight => "Ele viu você.".to_string(),
        Reason::Flashlight => "A luz da lanterna entregou você de longe.".to_string(),
        Reason::Noise => "Ele ouviu um barulho e veio conferir.".to_string(),
        Reason::Proximity => "Você passou perto demais dele.".to_string(),
        Reason::Hiding => "Ele viu você entrar no esconderijo.".to_string(),
        Reason::Cloth => "Uma das coisas de pano alcançou você.".to_string(),
        Reason::Struck => "Ele se levantou e alcançou você.".to_string(),
        Reason::Inspection => "Ele perdeu você ali perto e revistou o esconderijo.".to_string(),
    }
}
