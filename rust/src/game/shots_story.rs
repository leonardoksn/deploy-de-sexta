//! A noite na ordem em que se joga: o ato 1, os exames, as cenas e os finais.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    /// Os lugares novos da partida: a escada, o servidor velho, os papéis e o computador.
    pub(super) fn night(&mut self) {
        let shot = |s: &mut Self, name: &str, at: Vec3, look: Vec3, torch: bool, set: &mut dyn FnMut(&mut Office)| {
            s.pose(at, look, torch);
            s.office().without_villain();
            set(s.office());
            s.wait(30);
            s.look(look);
            s.pass_cues();
            s.session().hud = Hud::default();
            s.save(&format!("n-{name}"))
        };
        let nothing: &mut dyn FnMut(&mut Office) = &mut |_| {};
        let door = EXIT.point(v3(0.4, 1.3, 0.0));
        shot(self, "01-comeco", START_AT, v3(-6.0, 1.3, -36.0), false, nothing);
        shot(self, "01-comeco-lanterna", START_AT, v3(-6.0, 1.3, -36.0), true, nothing);
        shot(self, "02-escada-apagada", v3(-12.6, 0.0, -37.0), door, true, nothing);
        shot(self, "02-escada-acesa", v3(-12.6, 0.0, -37.0), door, false, &mut |o| o.finish_job(Job::Power));
        shot(self, "02-escada-cedendo", v3(-12.6, 0.0, -37.0), door, true, &mut |o| {
            o.finish_job(Job::Power);
            o.release_exit()
        });
        let screen = OLD_SERVER.point(v3(0.0, 1.4, 0.35));
        for (name, back) in [("longe", 2.2), ("perto", 1.0)] {
            shot(self, &format!("03-servidor-{name}"), OLD_SERVER.point(v3(0.3, 0.0, back)), screen, name == "longe", nothing)
        }
        for (name, on) in [("sem-energia", false), ("com-energia", true)] {
            for (place, at, look) in [
                ("corredor", v3(-3.0, 0.0, -52.0), v3(-7.0, 1.4, -62.0)),
                ("recepcao", v3(2.0, 0.0, -36.0), v3(-9.0, 1.3, -37.0)),
                ("copa", v3(-6.0, 0.0, -71.0), v3(-16.0, 1.0, -78.0)),
            ] {
                shot(self, &format!("04-{place}-{name}"), at, look, false, &mut |o| {
                    if on {
                        o.finish_job(Job::Power)
                    }
                })
            }
        }
        for clue in [Clue::Email, Clue::Planner] {
            let place = self.office().clue_place(clue);
            shot(self, &format!("05-papel-{clue:?}").to_lowercase(), place.front, place.at, true, nothing)
        }
        let computer = TERMINAL.point(v3(0.0, 1.0, 0.1));
        shot(self, "06-computador", TERMINAL.point(v3(0.2, 0.0, 1.3)), computer, false, &mut |o| o.finish_job(Job::Power));
    }

    /// A partida com o monstro nela, na ordem em que se joga; e o monstro que se desfaz, em `undoing.rs`, como se fosse chamado diante da porta.
    pub(super) fn night_with_him(&mut self) {
        type Set<'a> = &'a mut dyn FnMut(&mut Office);
        let mut shot = |name: &str, at: Vec3, look: Vec3, torch: bool, him: Option<(Vec3, Stance, f32)>, set: Set| {
            self.pose(at, look, torch);
            self.office().without_villain();
            set(self.office());
            self.wait(40);
            self.look(look);
            self.pass_cues();
            self.session().hud = Hud::default();
            if let Some((to, stance, stride)) = him {
                let o = self.office();
                (o.villain.active, o.arrived, o.villain.at) = (true, true, to);
                let yaw = yaw_of(at.sub(to));
                o.villain.pose = Pose { at: to, yaw, stance, stride, moving: stride > 0.0 };
                self.game.renderer.settle(&mut self.game.session.office)
            }
            self.save(&format!("j-{name}"))
        };
        let nothing: Set = &mut |_| {};
        let head = |at: Vec3| at.add(v3(0.0, 1.5, 0.0));
        shot("01-escada", START_AT, EXIT.point(v3(0.2, 1.3, 0.0)), true, None, nothing);
        let screen = OLD_SERVER.point(v3(0.0, 1.4, 0.35));
        shot("02-sem-resposta", OLD_SERVER.point(v3(0.1, 0.0, 1.1)), screen, false, None, nothing);
        // A primeira vez que se dá com ele: a porta dos servidores aberta, e ele que vem de entre os racks.
        let network: Set = &mut |o| {
            o.finish_job(Job::Network);
            if !o.doors[D_SERVERS].is_open {
                o.doors[D_SERVERS].locked = false;
                o.use_door(D_SERVERS)
            }
        };
        let way = v3(DOORS[D_SERVERS].0, 0.0, DOORS[D_SERVERS].1);
        for (name, torch, near) in [("03-aparece-escuro", false, 0.5), ("03-aparece", true, 0.5), ("03-sai-da-sala", true, -0.6)] {
            let him = way.add(v3(0.0, 0.0, -near));
            shot(name, way.add(v3(-1.2, 0.0, 3.0)), head(him), torch, Some((him, Stance::Walk, 0.6)), network)
        }
        let clock = Job::Mail.stand();
        let badge: Set = &mut |o| {
            o.finish_job(Job::Network);
            o.finish_job(Job::Power);
            o.finish_job(Job::Mail)
        };
        shot("04-cracha", clock.at, clock.at.add(forward_of(clock.yaw)).add(v3(0.0, 1.3, 0.0)), true, None, badge);
        let hall = v3(7.5, 0.0, -22.0);
        shot("05-persegue", v3(7.2, 0.0, -16.0), head(hall), true, Some((hall, Stance::Chase, 0.3)), badge);
        // O corpo que falha: antes, durante e depois de ele falhar.
        for (i, left) in [0.9_f32, -0.2, 2.0].into_iter().enumerate() {
            let fails: Set = &mut |o| {
                badge(o);
                o.villain.strike.is_failing = true;
                let t = o.villain.strike.tuning;
                o.villain.strike.stall_clock = t.stall_every - t.stall_seconds - left
            };
            let near = v3(7.4, 0.0, -19.4);
            shot(&format!("05-falha-{i}"), v3(7.2, 0.0, -16.0), head(near), true, Some((near, Stance::Chase, 0.3)), fails)
        }
        let stand = EXIT.point(v3(0.2, 0.0, 0.8));
        let loose: Set = &mut |o| {
            o.finish_job(Job::Power);
            o.release_exit()
        };
        shot("06-destrancada", stand, EXIT.point(v3(0.0, 1.2, 0.0)), true, None, loose);
        let near = v3(-9.4, 0.0, -34.8);
        shot("06-ele-vem", stand, head(near), true, Some((near, Stance::Chase, 0.8)), badge);
        // A segunda via, na mão.
        self.pose(clock.at, clock.at.add(forward_of(clock.yaw)), true);
        self.office().without_villain();
        self.office().pockets.take(Find::Card);
        self.wait(20);
        self.office().pack.is_open = true;
        self.office().examine(Kept::Pocket(Find::Card), false);
        self.wait(2);
        self.session().hud = Hud::default();
        self.save("j-04-segunda-via");
        self.office().pack.exam = None;
        self.office().pack.is_open = false;
        // O corpo some, e só o manto cai.
        self.pose(stand, EXIT.point(v3(0.0, 1.2, 0.0)), true);
        let o = self.office();
        for job in JOBS_IN_ORDER {
            o.finish_job(job)
        }
        o.pockets.take(Find::Card);
        o.with_villain = true;
        o.summon(v3(7.4, 0.0, -12.0), 0.0);
        o.exit.lock = Lock::Open;
        o.undo_him();
        let mut last = 0;
        for _ in 0..1200 {
            self.session().play(TICK, Controls::default());
            let time = self.office().undoing.map_or(0.0, |undoing| undoing.time);
            let moments = [0.6, 1.2, 2.1, 3.2, 4.2, 5.4];
            if last < moments.len() && time >= moments[last] {
                self.session().hud = Hud::default();
                self.game.renderer.settle(&mut self.game.session.office);
                self.save(&format!("j-07-se-desfaz-{last}"));
                last += 1
            }
        }
        self.all_saved &= last == 6
    }

    /// O susto do crachá, no RH: antes, ele de braços erguidos e já na caçada, na câmera de quem joga.
    pub(super) fn badge_scare(&mut self) {
        self.pose(v3(14.6, 0.0, -19.6), MAIL_DESK.at.add(v3(0.0, 1.2, 0.0)), true);
        let o = self.office();
        o.with_villain = true;
        o.take_find(Find::Card);
        for (i, ticks) in [6, 45, 40, 50].into_iter().enumerate() {
            (0..ticks).for_each(|_| self.session().play(TICK, Controls::default()));
            self.session().hud = Hud::default();
            self.save(&format!("susto-{i}"))
        }
    }

    /// A porta que ele arromba na última etapa, a linha no visor da divisa e a recepção que se apaga.
    pub(super) fn growth(&mut self) {
        let clean = |b: &mut Self, name: &str| {
            b.session().hud = Hud::default();
            b.save(name)
        };
        let door = v3(7.5, 0.0, -30.5);
        self.pose(v3(8.3, 0.0, -34.6), door.add(v3(0.0, 1.2, 0.0)), true);
        let o = self.office();
        o.unlock_door(D_FIRE_SOUTH);
        [Marco::Power, Marco::SecondBadge, Marco::FirstDrive].into_iter().for_each(|marco| o.mark(marco));
        o.reading = Reading::Over;
        o.villain.body = SECOND_FORM;
        o.summon(door.add(v3(0.0, 0.0, 1.4)), 0.0);
        o.villain.brain.start_chase(Reason::Sight);
        o.grace = 30.0;
        for i in 0..12 {
            clean(self, &format!("66-porta-{i:02}"));
            (0..12).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        self.all_saved &= self.office().doors[D_FIRE_SOUTH].is_down();
        self.office().without_villain();
        // Por uma porta aberta, com o manto da última etapa.
        self.pose(v3(8.3, 0.0, -34.6), door.add(v3(0.0, 1.2, 0.0)), true);
        let o = self.office();
        o.unlock_door(D_FIRE_SOUTH);
        o.swing_door(D_FIRE_SOUTH, true);
        o.elapsed += 9.0;
        [Marco::Power, Marco::SecondBadge, Marco::FirstDrive].into_iter().for_each(|marco| o.mark(marco));
        o.reading = Reading::Over;
        (0..40).for_each(|_| self.session().play(TICK, Controls::default()));
        let o = self.office();
        o.villain.body = SECOND_FORM;
        o.summon(door.add(v3(0.0, 0.0, 2.4)), 0.0);
        o.villain.brain.start_chase(Reason::Sight);
        o.grace = 30.0;
        for i in 0..12 {
            clean(self, &format!("70-vao-{i:02}"));
            (0..7).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        // O corte em que ele chega à quarta etapa, no lugar em que estiver.
        self.pose(MACHINE.point(v3(0.3, 0.0, 1.6)), MACHINE.point(v3(0.0, 1.3, 0.0)), true);
        let o = self.office();
        o.summon(v3(7.5, 0.0, -40.0), 0.0);
        o.with_villain = true;
        o.villain.body = 1;
        o.elapsed += 9.0;
        [Marco::Power, Marco::SecondBadge, Marco::FirstDrive].into_iter().for_each(|marco| o.mark(marco));
        o.arms.stun_left = 20.0;
        o.reading = Reading::Doors(0.0);
        while self.office().his_moment().is_none() {
            self.session().play(TICK, Controls::default())
        }
        for i in 0..8 {
            clean(self, &format!("69-corte-{i}"));
            (0..24).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        self.all_saved &= self.office().villain.body == SECOND_FORM;
        // De volta à máquina: a fala, e depois os dois pequenos, um de cada lado.
        for i in 0..10 {
            clean(self, &format!("69-dois-{i}"));
            (0..60).for_each(|_| {
                let o = self.office();
                (o.arms.stun_left, o.grace) = (20.0, 20.0);
                self.session().play(TICK, Controls::default())
            })
        }
        let glass = v3(67.5, 1.6, -56.5);
        for (i, far) in [9.0, 5.0, 2.2].into_iter().enumerate() {
            self.pose(v3(67.9, 0.0, glass.z - far), glass, true);
            let o = self.office();
            o.with_villain = true;
            o.mark(Marco::ServiceOrder);
            clean(self, &format!("67-visor-{i}"))
        }
        // O vislumbre, visto de dentro de cada sala da chave.
        for (room, from, to) in [
            (Z_ROOM_2, v3(1.0, 0.0, -51.5), v3(0.8, 1.5, -56.5)),
            (Z_ROOM_3, v3(-7.5, 0.0, -64.5), v3(-7.5, 1.5, -59.5)),
            (Z_ROOM_4, v3(1.5, 0.0, -64.0), v3(6.0, 1.5, -64.0)),
            (Z_ROOM_5, v3(-20.5, 0.0, -62.5), v3(-16.0, 1.5, -62.5)),
        ] {
            for (i, seconds) in [1.3, 2.0, 2.9].into_iter().enumerate() {
                self.pose(from, to, true);
                let o = self.office();
                o.with_villain = true;
                o.begin_glimpse(room);
                (0..(seconds / TICK) as usize).for_each(|_| self.session().play(TICK, Controls::default()));
                self.session().hud = Hud::default();
                self.save(&format!("67-vislumbre-{room}-{i}"));
                self.office().glimpse = None
            }
            // E o corredor, depois: vazio, com a faixa.
            let [a, .., b] = trail_of([Z_ROOM_2, Z_ROOM_3, Z_ROOM_4, Z_ROOM_5].iter().position(|r| *r == room).unwrap_or(0));
            let (a, b) = (v3(a.0, 0.0, a.1), v3(b.0, 0.0, b.1));
            self.pose(a.lerp(b, 0.15), a.lerp(b, 0.6), true);
            let o = self.office();
            o.puzzles.solutions.rooms[0] = (room - Z_ROOM_2) as u8;
            o.jot(Jot::Of(Event::BehindTheGlass));
            self.session().hud = Hud::default();
            self.save(&format!("67-faixa-{room}"));
        }
        self.pose(v3(-7.4, 0.0, -34.4), v3(7.5, 1.6, -34.2), false);
        self.office().without_villain();
        self.office().finish_job(Job::Power);
        self.wait(20);
        self.office().mark(Marco::ExitHeld);
        for i in 0..4 {
            self.look(v3(7.5, 1.6, -34.2));
            clean(self, &format!("68-recepcao-{i}"));
            (0..120).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        // O Glitch Man diante de uma porta destrancada: para, mexe na maçaneta, abre devagar e passa.
        self.pose(v3(12.6, 0.0, -29.4), v3(9.0, 1.3, -29.0), true);
        let o = self.office();
        o.unlock_door(D_STORAGE);
        o.cloths.all[0] = Cloth { state: ClothState::Awake, at: v3(7.4, 0.0, -29.0), goal: Some(v3(12.0, 0.0, -29.0)), ..Cloth::default() };
        for i in 0..5 {
            clean(self, &format!("66-glitch-{i}"));
            (0..70).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        self.office().cloths.all[0] = Cloth::default();
        // A câmera de ombro: no corredor, sem recuo, numa sala, no vão de uma porta, na escada e mirando.
        self.session().settings.own_camera = Some(true);
        let places = [
            (v3(7.5, 0.0, -24.0), v3(7.5, 1.5, -40.0)),
            (v3(8.6, 0.0, -22.0), v3(0.0, 1.5, -22.0)),
            (v3(12.0, 0.0, -30.0), v3(16.0, 1.2, -34.0)),
            (v3(7.5, 0.0, -36.3), v3(7.5, 1.5, -50.0)),
            (v3(18.9, 0.0, -10.5), v3(18.9, 1.5, -5.0)),
            (v3(-2.0, 0.0, -12.0), v3(4.0, 1.5, -12.0)),
        ];
        for (i, (at, look)) in places.into_iter().enumerate() {
            self.pose(at, look, true);
            clean(self, &format!("71-ombro-{i}"))
        }
        self.pose(v3(7.5, 0.0, -26.0), v3(7.5, 1.3, -30.0), true);
        let o = self.office();
        o.take_gun();
        (o.cloths.all[0].state, o.cloths.all[0].at) = (ClothState::Awake, v3(7.3, 0.0, -29.0));
        (o.player.aiming, o.grace) = (true, 9.0);
        clean(self, "71-ombro-mira");
        self.office().cloths.all[0] = Cloth::default();
        for (name, light, left) in [("arma-baixa", true, 0.0), ("arma-no-escuro", false, 0.0), ("arma-recarga", false, 1.0)] {
            let o = self.office();
            (o.player.aiming, o.player.battery.is_on, o.arms.reload_left) = (left > 0.0, light, left);
            clean(self, &format!("71-ombro-{name}"))
        }
        self.office().arms.reload_left = 0.0;
        for (name, light) in [("na-luz", true), ("no-escuro", false)] {
            self.office().hold_only(Thing::Crowbar);
            self.office().player.battery.is_on = light;
            self.office().player.aiming = false;
            clean(self, &format!("71-pe-de-cabra-{name}"))
        }
        for i in (0..STASHES.len()).filter(|i| STASHES[*i].is_jammed) {
            let stand = STASHES[i].stand;
            self.pose(stand.point(v3(0.0, 0.0, 1.0)), stand.point(v3(0.0, 1.1, 0.0)), true);
            self.office().hold_only(Thing::Crowbar);
            for (step, done) in [0.25, 0.55, 0.85].into_iter().enumerate() {
                self.office().acting.now = Some(Doing { act: Act::Pry, target: Target::Stash(i), done });
                clean(self, &format!("71-forca-{i}-{step}"))
            }
            self.office().acting.now = None
        }
        self.pose(v3(7.5, 0.0, -26.0), v3(7.5, 1.3, -30.0), false);
        self.office().take_gun();
        self.office().pack.is_open = true;
        self.office().examine(Kept::Carried(Thing::Gun), false);
        clean(self, "71-exame-da-arma");
        (self.office().pack.is_open, self.office().pack.exam) = (false, None);
        self.session().settings.own_camera = Some(false);
    }

    /// As duas telas do fim, em alguns momentos de cada uma. A do ato vem depois da descida.
    pub(super) fn endings(&mut self) {
        self.pose(EXIT.point(v3(0.0, 0.0, 0.9)), EXIT.point(v3(0.0, 1.4, -3.0)), true);
        let o = self.office();
        o.without_villain();
        for job in JOBS_IN_ORDER {
            o.finish_job(job)
        }
        o.pockets.take(Find::Card);
        o.exit.lock = Lock::Open;
        self.wait(60);
        self.office().player.at = EXIT.point(v3(0.0, 0.0, -1.1));
        self.wait(2);
        for _ in 0..(90.0 / TICK) as usize {
            let c = self.office().descent_hands();
            self.office().tick(TICK, c)
        }
        self.pass_cues();
        self.all_saved &= self.session().screen == Screen::Won;
        self.session().play_time = 1031.0;
        for (i, seconds) in [1.5, 4.0, 9.0].into_iter().enumerate() {
            self.session().shown_for = seconds;
            self.session().locked_left = 8.0 - seconds;
            self.save(&format!("n-final-{i}"))
        }
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.session().reason = Reason::Noise;
        self.session().go(Screen::Caught);
        for (i, seconds) in [0.3, 1.2, 2.4, 4.0].into_iter().enumerate() {
            self.session().shown_for = seconds;
            self.session().locked_left = 0.9 - seconds;
            self.save(&format!("n-derrota-{i}"))
        }
    }

    /// O caminho do ato 1: as salas de cima com o que se busca nelas, as gavetas de discos e o que vai para o bolso.
    pub(super) fn first_act(&mut self) {
        type Place = (&'static str, (f32, f32), (f32, f32, f32));
        let places: [Place; 13] = [
            ("diretoria", (36.0, -20.5), (36.0, 0.9, -25.0)),
            ("financeiro", (39.0, -10.6), (40.4, 1.2, -7.6)),
            ("estoque", (57.8, -34.0), (53.4, 1.2, -36.6)),
            ("arquivo-morto", (50.5, -72.0), (53.8, 0.8, -73.7)),
            ("arquivo-morto-fundo", (48.6, -71.5), (40.0, 1.0, -78.0)),
            ("vigilancia", (62.4, -75.0), (65.8, 0.9, -77.2)),
            ("vigilancia-mesa", (61.0, -76.0), (57.6, 1.0, -80.6)),
            ("almoxarifado", (50.5, -59.6), (48.9, 0.8, -56.8)),
            ("manutencao", (59.6, -61.0), (56.2, 1.3, -62.2)),
            ("manutencao-bancada", (61.0, -61.6), (61.0, 0.8, -57.0)),
            ("backups", (63.4, -46.2), (60.4, 0.8, -48.0)),
            ("mesa", (-27.4, -23.6), (-27.5, 0.8, -25.0)),
            ("instalacao", (-5.4, -44.6), (-5.0, 1.4, -47.4)),
        ];
        for (name, (x, z), (a, b, c)) in places {
            self.pose(v3(x, 0.0, z), v3(a, b, c), true);
            self.office().without_villain();
            self.wait(40);
            self.session().hud = Hud::default();
            self.save(&format!("caminho-{name}"))
        }
        for drawer in [ST_FILES, ST_SUPPLIES] {
            self.pose(STASHES[drawer].stand.point(v3(0.35, 0.0, 1.15)), STASHES[drawer].stand.point(v3(0.0, 0.8, 0.4)), true);
            self.office().without_villain();
            self.office().puzzles.solutions.drive_in_supplies = drawer == ST_SUPPLIES;
            self.office().hold_only(Thing::Crowbar);
            self.office().open_stash(drawer);
            self.wait(30);
            self.session().hud = Hud::default();
            self.save(&format!("caminho-pendrive-{drawer}"))
        }
        self.pose(DISC_BANK.point(v3(0.0, 0.0, 1.0)), DISC_BANK.point(v3(0.0, 0.9, 0.0)), true);
        self.office().without_villain();
        self.office().open_discs();
        for (i, presses) in [vec![], vec![Press::Down, Press::Down, Press::Right, Press::Right], vec![Press::Use, Press::Right]].into_iter().enumerate() {
            for press in presses {
                self.office().press_discs(press)
            }
            if i == 1 {
                self.office().puzzles.read_clue(Clue::Photo);
                self.office().jot(Jot::Seen(Evidence::Crate));
            }
            self.wait(30);
            self.session().hud = Hud::default();
            self.save(&format!("caminho-discos-{i}"))
        }
        self.office().close_panel();
        for find in [Find::Card, Find::StorageKey, Find::PantryKey, Find::ServiceKey, Find::Adapter, Find::Drive] {
            self.office().pockets.take(find)
        }
        for item in [Kept::Pocket(Find::Adapter), Kept::Pocket(Find::Drive), Kept::Disc(26), Kept::Paper(Clue::Install), Kept::Paper(Clue::Photo)] {
            self.office().pack.is_open = true;
            self.office().examine(item, false);
            self.wait(4);
            let name = item.name(&self.office().puzzles.solutions).to_lowercase().replace(' ', "-");
            self.save(&format!("caminho-exame-{name}"));
        }
        self.office().pack.exam = None;
        self.wait(4);
        self.save("caminho-inventario")
    }

    /// A máquina velha: a sala, ela de perto e a tela em cada momento.
    pub(super) fn old_machine(&mut self) {
        for (name, (x, z), at) in [
            ("sala", (54.0, -46.5), v3(47.5, 1.0, -56.0)),
            ("fundo", (48.5, -46.0), v3(55.0, 1.0, -56.0)),
            ("perto", (47.9, -54.4), v3(47.5, 1.0, -56.0)),
        ] {
            self.pose(v3(x, 0.0, z), at, true);
            self.office().without_villain();
            self.office().finish_job(Job::Power);
            self.wait(160);
            self.session().hud = Hud::default();
            self.save(&format!("maquina-{name}"));
            if name == "perto" {
                self.office().mark(Marco::FirstDrive);
                self.wait(4);
                self.save("maquina-perto-lida")
            }
        }
        // O painel, antes de o pendrive ser lido.
        (self.office().marcos, self.office().machine) = Default::default();
        let s = self.office().puzzles.solutions;
        self.office().open_machine();
        let told = |i: usize| Cue::Line { who: Speaker::Player, text: line_of(PLAYER_AT_THE_MACHINE, i).to_string(), seconds: 5.0, subtitle: true };
        self.wait(20);
        self.session().hud.take(&told(9), 5.0);
        self.save("maquina-painel-0-sem-o-papel");
        let mut shot = |name: &str, change: &dyn Fn(&mut Office)| {
            change(self.office());
            self.wait(12);
            self.session().hud = Hud::default();
            self.save(&format!("maquina-painel-{name}"))
        };
        shot("0-vazia", &|_| {});
        shot("0-com-o-papel", &|o| {
            o.puzzles.read_clue(Clue::Install);
        });
        shot("1-disco-errado", &|o| {
            (o.machine.thrown, o.discs.carried, o.panel_alarm) = (0.5, Some(14), ALARM_SECONDS);
            o.machine.rejected = true
        });
        shot("1-disco-certo", &|o| (o.machine.disc, o.machine.thrown, o.machine.pulled, o.panel_alarm) = (Some(s.first_night), 0.0, 1.0, 0.0));
        let at = |time: f32| {
            move |o: &mut Office| {
                (o.machine.disc, o.machine.plug, o.machine.at, o.machine.thrown) = (Some(s.first_night), Plug::Slot, time, 0.0)
            }
        };
        shot("2-antes", &at(1.0));
        shot("3-forca", &at(s.beat_at(Beat::Power) + 0.6));
        shot("4-tremendo", &at(s.beat_at(Beat::Power) + 2.5));
        shot("5-firme", &at(s.beat_at(Beat::Spin) + 0.6));
        shot("6-colunas", &at(s.beat_at(Beat::Call) + 1.3));
        shot("7-queda", &at(s.beat_at(Beat::Outage) + 1.6));
        shot("8-reinicio", &at(s.beat_at(Beat::Restart) + 1.8));
        shot("9-um-pedaco", &|o| (o.machine.pieces, o.machine.at) = (1, s.beat_at(Beat::Power) + 2.5));
        shot("9-um-pedaco-na-hora", &|o| o.machine.writing = 1.4);
        shot("9-um-pedaco-erro", &|o| (o.machine.writing, o.machine.refused, o.panel_alarm) = (0.0, 1.0, ALARM_SECONDS));
        shot("9-dois-pedacos", &|o| (o.machine.pieces, o.machine.refused, o.machine.at) = (2, 0.0, s.beat_at(Beat::Call) + 1.3));
        shot("9-tres-pedacos", &|o| o.machine.pieces = 3);
        shot("a-palavras", &|o| {
            (o.machine.pieces, o.machine.plug) = (3, Plug::Away);
            o.machine.decoded = 2.4;
            o.mark(Marco::FirstDrive)
        });
        // A resposta a um pedaço, como quem joga a vê.
        let o = self.office();
        (o.marcos, o.machine) = Default::default();
        (o.machine.disc, o.machine.plug, o.machine.pieces, o.machine.at) = (Some(s.first_night), Plug::Slot, 1, s.beat_at(Beat::Power) + 2.0);
        self.wait(12);
        self.session().hud.take(&told(4), 5.0);
        self.save("maquina-painel-b-fala");
        self.session().hud = Hud::default();
        self.office().close_panel()
    }

    /// As cenas do fim do ato no andar: a recepção que apaga e o corte para o monstro, em três lugares dele.
    pub(super) fn act_scenes(&mut self) {
        for (i, seconds) in [0.0, 3.0, 8.0].into_iter().enumerate() {
            self.pose(v3(-6.0, 0.0, -35.0), v3(6.0, 1.2, -36.0), true);
            let o = self.office();
            o.without_villain();
            for job in JOBS_IN_ORDER {
                o.finish_job(job)
            }
            self.wait(60);
            if i > 0 {
                self.office().mark(Marco::ExitHeld);
                self.wait((seconds * 60.0) as usize)
            }
            self.session().hud = Hud::default();
            self.save(&format!("cena-7-{i}"))
        }
        for (i, him) in [v3(7.5, 0.0, -30.0), v3(48.0, 0.0, -42.0), v3(-3.0, 0.0, -45.5)].into_iter().enumerate() {
            self.pose(MACHINE.point(v3(0.0, 0.0, 1.0)), MACHINE.point(v3(0.0, 1.2, 0.0)), true);
            let o = self.office();
            for job in JOBS_IN_ORDER {
                o.finish_job(job)
            }
            let him = o.grid.nearest_point(him);
            o.summon(him, 0.6);
            o.mark(Marco::FirstDrive);
            o.reading = Reading::Doors(0.0);
            self.wait(75);
            self.session().hud = Hud::default();
            self.save(&format!("cena-9-{i}"))
        }
    }

    /// A armadilha, a luta com os três cabos, o corpo no chão e a fuga.
    pub(super) fn boss(&mut self) {
        let front = MACHINE.point(v3(0.0, 0.0, 1.0));
        let door = v3(52.5, 1.3, -43.0);
        let play = |s: &mut Self, ticks: usize| (0..ticks).for_each(|_| s.session().play(TICK, Controls::default()));
        let clean = |s: &mut Self, name: &str| {
            s.session().hud = Hud::default();
            s.save(&format!("chefe-{name}"))
        };
        self.pose(front, MACHINE.point(v3(0.0, 1.2, 0.0)), true);
        let o = self.office();
        o.with_villain = true;
        for job in JOBS_IN_ORDER {
            o.finish_job(job)
        }
        o.pockets.take(Find::Card);
        o.mark(Marco::FirstDrive);
        o.reading = Reading::Doors(0.0);
        play(self, 70);
        clean(self, "0-corte");
        play(self, 200);
        self.look(door);
        self.office().grace = 60.0;
        play(self, 2);
        clean(self, "1-porta-selada");
        for cable in 0..CABLES_TO_PULL {
            let o = self.office();
            o.player.at = front;
            let him = o.grid.nearest_point(MACHINE.point(v3(1.6, 0.0, 2.6)));
            (o.villain.at, o.villain.pose.at) = (him, him);
            while !o.arms.kneels {
                o.harm_him(Hit::Shot);
            }
            o.villain.yaw = yaw_of(o.player.at.sub(him));
            play(self, 80);
            self.look(him.add(v3(0.0, 1.0, 0.0)));
            clean(self, &format!("2-joelhos-{cable}"));
            self.look(MACHINE.point(v3(0.0, 0.9, 0.3)));
            self.save(&format!("chefe-3-cabo-{cable}"));
            self.office().pull_cable();
            if cable + 1 < CABLES_TO_PULL {
                play(self, 200)
            }
        }
        play(self, 30);
        let him = self.office().villain.at;
        self.look(him.add(v3(0.0, 0.6, 0.0)));
        clean(self, "4-caindo");
        play(self, 120);
        self.look(him.add(v3(0.0, 0.3, 0.0)));
        clean(self, "5-morto");
        self.look(MACHINE.point(v3(0.0, 1.2, 0.0)));
        clean(self, "6-maquina-apagada");
        for (name, at, look) in [
            ("7-fuga-corredor", v3(7.5, 0.0, -34.0), v3(7.5, 1.2, -20.0)),
            ("7-fuga-galeria", v3(47.0, 0.0, -41.5), v3(60.0, 1.2, -41.5)),
        ] {
            let o = self.office();
            o.player.at = at;
            o.grace = 60.0;
            self.look(look);
            for (k, i) in [0, 8].into_iter().enumerate() {
                let away = at.lerp(v3(look.x, 0.0, look.z), 0.35 + 0.2 * k as f32);
                let c = &mut self.office().cloths.all[i];
                (c.state, c.at, c.waking) = (ClothState::Awake, away, 0.0);
            }
            play(self, 20);
            clean(self, name)
        }
        let o = self.office();
        o.player.at = EXIT.point(v3(0.2, 0.0, 1.0));
        self.look(EXIT.point(v3(0.0, 1.3, 0.0)));
        play(self, 5);
        self.save("chefe-8-saida")
    }

    /// A descida inteira, com as teclas do robô: uma foto em cada trecho.
    pub(super) fn descent(&mut self) {
        self.pose(EXIT.point(v3(0.0, 0.0, -0.8)), EXIT.point(v3(0.0, 1.4, -4.0)), true);
        let o = self.office();
        o.without_villain();
        o.exit.lock = Lock::Open;
        o.exit.angle = 100.0;
        self.wait(20);
        self.office().begin_descent();
        type Moment = (&'static str, fn(&Office, Descent) -> bool);
        let mut left: Vec<Moment> = vec![
            ("a-corredor", |o, _| o.player.at.x < -17.6),
            ("b-barra", |_, now| now.shut.is_some_and(|time| time > 1.5)),
            ("c-pancada", |_, now| now.blows == 1),
            ("d-lance-1", |o, _| o.player.at.x < -23.0),
            ("e-lance-2", |o, _| o.player.at.x < -27.5),
            ("f-lance-3", |o, _| o.player.at.x < -33.0),
            ("g-cartaz", |_, now| now.staff_angle() > 20.0),
            ("h-sala", |o, _| o.player.at.x < -38.5),
            ("i-mercado", |_, now| now.window.is_some_and(|time| time > 1.0)),
            ("j-pano", |_, now| now.cloth_frame() == CLOTH_FRAMES / 2),
            ("k-de-pe", |_, now| now.window.is_some_and(|time| time > 6.5)),
        ];
        for _ in 0..5400 {
            let o = self.office();
            let (true, Some(now)) = (o.running, o.descent) else { break };
            if left.first().is_some_and(|(_, is_now)| is_now(o, now)) {
                let (name, _) = left.remove(0);
                self.session().hud = Hud::default();
                self.save(&format!("cena-10-{name}"));
                continue;
            }
            let c = o.descent_hands();
            o.tick(1.0 / 60.0, c)
        }
    }

    /// Cada ponto que se examina: de longe, como quem chega, e no plano de perto.
    pub(super) fn evidence(&mut self) {
        self.session().start_attempt();
        for evidence in EVIDENCES {
            let spot = evidence.spot(self.office());
            let away = v3(spot.eye.x - spot.at.x, 0.0, spot.eye.z - spot.at.z).normalize_or_zero();
            let floor = v3(spot.at.x, 0.0, spot.at.z);
            self.pose(floor.add(away.scale(1.9)), spot.at, true);
            // Com o pé de cabra na mão: no plano de perto ele não pode aparecer.
            self.office().hold_only(Thing::Crowbar);
            self.wait(40);
            self.session().hud = Hud::default();
            self.office().cues.clear();
            let name = format!("{evidence:?}").to_lowercase();
            self.save(&format!("exame-{name}-chegando"));
            self.office().look_at_evidence(evidence);
            self.wait(6);
            self.save(&format!("exame-{name}-perto"));
            self.office().close_panel()
        }
        // O estoque, para quem passa pela galeria: sem a lanterna e com ela.
        for (name, lit) in [("sem-lanterna", false), ("com-lanterna", true)] {
            for (from, at) in [("leste", v3(62.0, 0.0, -41.5)), ("oeste", v3(51.0, 0.0, -41.5))] {
                self.pose(at, v3(57.6, 0.4, -40.8), lit);
                self.wait(40);
                self.session().hud = Hud::default();
                self.office().cues.clear();
                self.save(&format!("exame-galeria-{from}-{name}"))
            }
        }
        self.notebook()
    }

    /// O caderno: com pouca coisa, na bolsa, cheio, e o canto do painel que ele preenche.
    pub(super) fn notebook(&mut self) {
        self.session().start_attempt();
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        for (evidence, at) in [(Evidence::Dinner, 95.0), (Evidence::Intercom, 140.0)] {
            self.office().elapsed = at;
            self.office().jot(Jot::Seen(evidence))
        }
        for (name, is_full) in [("comeco", false), ("cheio", true)] {
            if is_full {
                for (i, evidence) in EVIDENCES.into_iter().enumerate() {
                    self.office().elapsed = 200.0 + 40.0 * i as f32;
                    self.office().jot(Jot::Seen(evidence))
                }
                EVENTS.into_iter().for_each(|event| self.office().jot(Jot::Of(event)));
                self.office().puzzles.read_clue(Clue::Planner)
            }
            self.office().pack.is_open = true;
            self.office().pack.row = Tier::Papers;
            self.wait(10);
            self.session().hud = Hud::default();
            self.save(&format!("caderno-bolsa-{name}"));
            let pages = self.office().notebook_pages().len();
            for page in 0..pages {
                self.office().examine(Kept::Notebook, false);
                if let Some(exam) = &mut self.office().pack.exam {
                    exam.page = page
                }
                self.wait(10);
                self.save(&format!("caderno-{name}-{}", page + 1))
            }
            (self.office().pack.exam, self.office().pack.is_open) = (None, false)
        }
    }
}
