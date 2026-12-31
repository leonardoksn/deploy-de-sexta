//! Lugares e o que se acha neles: a mesma vista no escuro e com luz, as salas, a escada, a planta e os papéis.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    /// The same places with the flashlight off and on.
    pub(super) fn lights(&mut self) {
        let places: [(&str, Vec3, Vec3); 35] = [
            ("mesas-inicio", v3(4.8, 0.0, -28.0), v3(-6.0, 1.0, -23.0)),
            ("mesas-sul", v3(4.8, 0.0, -19.3), v3(-7.0, 1.0, -11.0)),
            ("mesas-sul-oeste", v3(-11.3, 0.0, -8.6), v3(0.0, 1.0, -16.0)),
            ("corredor-principal", v3(7.4, 0.0, -9.0), v3(7.4, 1.4, -29.0)),
            ("corredor-principal-centro", v3(7.4, 0.0, -46.5), v3(7.4, 1.4, -32.0)),
            ("corredor-principal-norte", v3(7.4, 0.0, -49.0), v3(7.4, 1.4, -66.0)),
            ("corredor-oeste", v3(-13.5, 0.0, -8.5), v3(-13.5, 1.4, -28.0)),
            ("corredor-noroeste", v3(-14.0, 0.0, -57.2), v3(-14.0, 1.4, -68.0)),
            ("corredor-do-meio", v3(5.0, 0.0, -58.0), v3(-10.0, 1.3, -58.0)),
            ("recepcao", v3(4.6, 0.0, -31.8), v3(-6.0, 1.0, -39.5)),
            ("recepcao-oeste", v3(-6.0, 0.0, -32.0), v3(-14.0, 1.0, -39.5)),
            ("recepcao-norte", v3(-1.0, 0.0, -46.5), v3(-6.0, 1.0, -34.0)),
            ("cafe", v3(0.0, 0.0, -37.5), v3(0.5, 1.0, -43.0)),
            ("elevador", v3(-5.0, 0.0, -38.5), v3(-10.5, 1.4, -38.5)),
            ("servidores", v3(-3.6, 0.0, -45.3), v3(-11.0, 1.2, -45.3)),
            ("sala-da-ti", v3(-16.2, 0.0, -18.2), v3(-25.0, 0.9, -26.0)),
            ("ti-oeste", v3(-29.0, 0.0, -29.0), v3(-20.0, 1.0, -21.0)),
            ("juridico", v3(-16.0, 0.0, -10.1), v3(-25.0, 1.0, -12.0)),
            ("deposito", v3(9.8, 0.0, -28.5), v3(15.0, 1.0, -28.3)),
            ("rh", v3(9.8, 0.0, -20.5), v3(14.0, 1.0, -19.0)),
            ("armarios", v3(9.6, 0.0, -14.0), v3(14.5, 1.2, -14.2)),
            ("banheiro", v3(10.5, 0.0, -12.3), v3(15.0, 1.0, -9.0)),
            ("auditorio", v3(10.2, 0.0, -34.6), v3(17.0, 1.2, -46.0)),
            ("auditorio-fundo", v3(23.0, 0.0, -45.0), v3(14.0, 1.0, -36.0)),
            ("sala-1", v3(-7.5, 0.0, -55.6), v3(-12.0, 1.0, -49.0)),
            ("sala-2", v3(1.5, 0.0, -55.6), v3(-2.0, 1.0, -49.0)),
            ("sala-3", v3(-11.0, 0.0, -60.5), v3(-5.0, 1.0, -66.0)),
            ("sala-4", v3(5.0, 0.0, -60.5), v3(0.0, 1.0, -66.0)),
            ("sala-5", v3(-17.0, 0.0, -57.5), v3(-27.0, 0.8, -65.0)),
            ("copa", v3(-2.5, 0.0, -70.0), v3(-14.0, 1.0, -78.0)),
            ("copa-oeste", v3(-20.5, 0.0, -70.0), v3(-28.0, 1.0, -77.0)),
            ("copa-quadro", v3(-24.0, 0.0, -79.5), v3(-30.0, 1.3, -75.0)),
            ("cozinha", v3(7.5, 0.0, -69.5), v3(1.0, 1.0, -79.0)),
            ("mercadinho", v3(2.0, 0.0, -78.0), v3(8.0, 1.2, -80.0)),
            ("despensa", v3(9.8, 0.0, -72.0), v3(15.5, 1.0, -73.4)),
        ];
        for (name, at, look) in places {
            for on in [false, true] {
                self.pose(at, look, on);
                // Without the objective across the picture.
                self.session().hud = Hud::default();
                self.save(&format!("40-{name}-{}", if on { "acesa" } else { "apagada" }));
            }
        }
        // O trecho mais escuro, com o celular e com a planta na mão.
        self.pose(v3(-6.0, 0.0, -32.0), v3(-14.0, 1.0, -39.5), false);
        self.session().hud = Hud::default();
        self.office().player.handset = Handset::held(1.0);
        self.save("40-recepcao-oeste-celular");
        self.pose(v3(-6.0, 0.0, -32.0), v3(-14.0, 1.0, -39.5), false);
        self.office().take_find(Find::Plan);
        self.office().player.paper.raise = 1.0;
        self.session().hud = Hud::default();
        self.save("40-recepcao-oeste-planta");
    }

    /// One picture of each way to shake the villain off.
    pub(super) fn tricks(&mut self) {
        let clear = |s: &mut Self| s.session().hud = Hud::default();
        // A mug in the hand, with his attention elsewhere.
        self.pose(v3(-13.5, 0.0, -14.0), v3(-13.5, 1.3, -24.0), false);
        clear(self);
        self.office().hold_only(Thing::Mug);
        self.office().summon(v3(-13.5, 0.0, -25.0), PI);
        self.save("50-arremesso");
        // The door of the human resources between the two of them.
        self.pose(v3(10.0, 0.0, -20.5), v3(9.0, 1.4, -20.5), true);
        clear(self);
        self.office().summon(v3(7.2, 0.0, -20.5), -PI * 0.5);
        self.save("51-porta-aberta");
        self.office().slam_door();
        for _ in 0..12 {
            let o = self.office();
            o.tick_doors(TICK);
        }
        self.pass_cues();
        self.save("51-porta-batida");
        for (name, off) in [("52-disjuntor-antes", false), ("52-disjuntor-depois", true)] {
            self.pose(SECTORS[0].breaker.point(v3(0.7, 0.0, 1.0)), SECTORS[0].breaker.point(v3(0.0, 1.5, 0.0)), false);
            clear(self);
            self.office().summon(v3(-9.0, 0.0, -21.8), 0.0);
            if off {
                self.office().use_breaker(0);
                self.wait(6);
                self.pass_cues();
            }
            self.save(name);
        }
        let i = self.office().closed_hideouts + 4;
        let place = self.office().hideouts[i].place;
        self.pose(place.entrance, place.at.add(v3(0.0, 0.4, 0.0)), true);
        clear(self);
        for _ in 0..40 {
            self.office().tick(TICK, Controls { crouch: true, ..Controls::default() });
        }
        let look = Bot::look_at(self.office(), place.at.add(v3(0.0, 0.4, 0.0)));
        self.office().tick(TICK, Controls { crouch: true, ..look });
        self.save("53-mesa-antes");
        self.office().enter_hiding(i);
        let him = place.entrance.add(v3(1.6, 0.0, 0.0));
        self.office().summon(him, PI);
        self.pass_cues();
        self.save("53-mesa-embaixo");
    }

    /// A locker he saw the player get into.
    pub(super) fn warnings(&mut self) {
        let entrance = self.office().hideouts[0].place.entrance;
        self.pose(entrance, entrance, false);
        let o = self.office();
        o.summon(o.grid.nearest_point(entrance.add(v3(0.0, 0.0, 3.0))), PI);
        o.villain.brain.start_chase(Reason::Sight);
        o.enter_hiding(0);
        self.session().hud = Hud::default();
        self.save("55-visto-entrando");
    }

    /// A escada interna e o trecho do andar de cima: quem sobe, a volta lá em cima, quem desce e ele atrás.
    pub(super) fn stairs(&mut self) {
        if !self.asked("escada") {
            return;
        }
        let up = [v3(17.0, 0.0, -14.0), v3(18.9, 0.0, -13.9), v3(76.9, 0.0, -13.9), v3(76.7, 0.0, -14.0)];
        let round = [v3(61.0, 0.0, -14.5), v3(61.5, 0.0, -10.0), v3(70.0, 0.0, -10.5), v3(74.0, 0.0, -14.5)];
        let down = [v3(76.9, 0.0, -14.0), v3(18.9, 0.0, -13.9), v3(16.7, 0.0, -14.0)];
        // As portas podem estar trancadas: começa e acaba nos saguões.
        for (name, from, goals, every) in [
            ("escada-sobe", v3(16.6, 0.0, -14.0), &up[..], 40),
            ("escada-em-cima", v3(74.6, 0.0, -14.4), &round[..], 170),
            ("escada-desce", v3(76.6, 0.0, -14.0), &down[..], 40),
        ] {
            self.pose(from, goals[0].add(v3(0.0, 1.4, 0.0)), true);
            self.walk_and_save(name, goals, every, false)
        }
        for (name, from, his, goals) in [
            ("escada-ele-sobe", v3(19.0, 0.0, -11.2), v3(18.6, 0.0, -14.0), &up[2..]),
            ("escada-ele-desce", v3(77.0, 0.0, -10.8), v3(77.0, 0.0, -14.0), &down[1..]),
        ] {
            self.pose(from, goals[0].add(v3(0.0, 1.4, 0.0)), true);
            self.office().summon(his, 0.0);
            self.office().villain.brain.start_chase(Reason::Sight);
            self.office().villain.brain.target = from;
            self.walk_and_save(name, goals, 24, true)
        }
        // A de serviço, a mesma espelhada: quem sobe, quem desce e ele atrás.
        let up = [v3(10.0, 0.0, -63.8), v3(11.9, 0.0, -63.9), v3(69.9, 0.0, -63.9), v3(69.7, 0.0, -63.8)];
        let down = [v3(69.9, 0.0, -63.8), v3(11.9, 0.0, -63.9), v3(9.7, 0.0, -63.8)];
        for (name, from, goals) in [("escada-servico-sobe", v3(9.6, 0.0, -63.8), &up[..]), ("escada-servico-desce", v3(69.6, 0.0, -63.8), &down[..])] {
            self.pose(from, goals[0].add(v3(0.0, 1.4, 0.0)), true);
            self.walk_and_save(name, goals, 40, false)
        }
        self.pose(v3(12.0, 0.0, -66.6), v3(12.0, 1.4, -69.0), true);
        self.office().summon(v3(11.6, 0.0, -63.8), 0.0);
        self.office().villain.brain.start_chase(Reason::Sight);
        self.office().villain.brain.target = v3(12.0, 0.0, -66.6);
        self.walk_and_save("escada-servico-ele-sobe", &up[2..], 24, true);
        // Olhando para baixo do alto do lance, com ele subindo.
        self.pose(v3(77.0, 0.0, -12.6), v3(77.0, -1.0, -8.5), true);
        self.office().summon(v3(77.2, 0.0, -9.0), 0.0);
        self.save("escada-ele-no-patamar");
    }

    /// Os gestos do corpo, e quem se esconde atrás e embaixo dos móveis. Depois de tudo, pelo mesmo motivo.
    /// Cada sala fechada, e os corredores do andar de cima: em pé em dois lugares e escondido em cada tipo de esconderijo; e um de cada fora delas.
    pub(super) fn rooms(&mut self) {
        let is_closed = |i: usize| ZONES[i].is_room;
        for zone in (Map::Office.zones()).filter(|i| is_closed(*i) || *i >= GROUND_ZONES) {
            let a = ZONES[zone].area;
            let name = format!("sala-{zone:02}-{}", ZONES[zone].name.to_lowercase().replace(' ', "-"));
            let spot = |fx: f32, fz: f32| v3(a.x + a.width * fx, 0.0, a.z + a.depth * fz);
            for (n, (fx, fz)) in [(0.35, 0.3), (0.65, 0.75)].into_iter().enumerate() {
                self.pose(spot(0.5, 0.5), spot(0.5, 0.0), true);
                let at = self.office().grid.nearest_point(spot(fx, fz));
                self.office().player.at = at;
                self.wait(30);
                self.session().hud = Hud::default();
                self.save(&format!("{name}-em-pe-{n}"));
            }
            // Onde se salva, também junto da impressora.
            if let Some(i) = SAVE_ZONES.iter().position(|room| *room == zone) {
                self.pose(spot(0.5, 0.5), spot(0.5, 0.0), true);
                let beside = SAVE_SPOTS[i].point(v3(0.0, 0.0, 1.2));
                let at = self.office().grid.nearest_point(beside);
                self.office().player.at = at;
                self.wait(30);
                self.session().hud = Hud::default();
                self.save(&format!("{name}-em-pe-salvar"));
            }
        }
        // Escondido: o primeiro de cada tipo em cada sala fechada, e um de cada fora delas.
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), false);
        let mut seen = Vec::new();
        let mut wanted = Vec::new();
        for (i, hideout) in self.office().hideouts.iter().enumerate() {
            let place = hideout.place;
            let room = zone_of(place.entrance).filter(|zone| is_closed(*zone));
            if !seen.contains(&(room, place.low)) {
                seen.push((room, place.low));
                let kind = if place.low { "mesa" } else { "armario" };
                let room = room.map_or("fora".to_string(), |z| format!("{z:02}-{}", ZONES[z].name.to_lowercase()));
                wanted.push((i, format!("sala-{}-escondido-{kind}", room.replace(' ', "-"))));
            }
        }
        for (i, name) in wanted {
            self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), false);
            self.office().player.at = self.office().hideouts[i].place.entrance;
            self.wait(5);
            self.office().start_hiding(i);
            self.wait(90);
            self.session().hud = Hud::default();
            self.save(&name);
        }
    }

    /// A planta de papel: caída no corredor, em branco, com o que se descobre e cada ala.
    pub(super) fn plan(&mut self) {
        // No chão, antes de achar: de quem sai de onde a noite começa, de perto e no escuro.
        for (name, at, torch) in [
            ("da-porta", v3(5.0, 0.0, -25.5), true),
            ("do-corredor", v3(7.4, 0.0, -21.5), true),
            ("perto", v3(7.3, 0.0, -26.2), true),
            ("perto-apagada", v3(7.3, 0.0, -26.2), false),
        ] {
            self.pose(at, PLAN_AT, torch);
            self.office().without_villain();
            self.wait(40);
            self.look(PLAN_AT);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("79-planta-{name}"));
        }
        // De quem passa pela porta olhando para a parede: ela aparece ao lado do corpo.
        for (name, at, look) in
            [("entrando", v3(6.4, 0.0, -25.2), v3(8.9, 0.5, -25.6)), ("passando", v3(7.0, 0.0, -24.0), v3(7.6, 0.3, -27.0))]
        {
            self.pose(at, look, true);
            self.office().without_villain();
            self.wait(40);
            self.look(look);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("79-planta-{name}"));
        }
        // Acabou de pegar: abre em branco e diz a tecla.
        self.office().take_find(Find::Plan);
        self.office().player.paper.raise = 1.0;
        self.pass_cues();
        self.save("80-mapa-achado");
        self.session().hud = Hud::default();
        self.save("80-mapa-em-branco");
        // Ato 1: ainda no sul, com o ponto por fazer.
        self.pose(v3(-3.0, 0.0, -25.5), v3(-3.0, 1.5, -35.0), true);
        self.office().without_villain();
        self.office().pockets.take(Find::Plan);
        let walk = |s: &mut Self, zones: &[usize], searched: &[usize], crossed: &[usize], tried: &[usize]| {
            let o = s.office();
            zones.iter().for_each(|zone| o.visited[*zone] = true);
            searched.iter().for_each(|zone| o.searched[*zone] = true);
            crossed.iter().for_each(|door| o.doors[*door].crossed = true);
            tried.iter().for_each(|door| o.doors[*door].tried = true)
        };
        walk(
            self,
            &[Z_START_DESKS, Z_SOUTH_DESKS, Z_MAIN_CORRIDOR, Z_LOCKERS, Z_BATHROOM],
            &[Z_START_DESKS, Z_BATHROOM],
            &[D_BATHROOM, ROOM_DOORS.start, ROOM_DOORS.start + 1],
            &[D_STORAGE, D_FIRE_SOUTH],
        );
        self.office().open_panel(Job::Mail);
        self.office().close_panel();
        self.pass_cues();
        self.each_wing("81-mapa-ato-1");
        // Ato 2: passou pela porta do corredor principal.
        self.office().finish_job(Job::Mail);
        for door in [D_STORAGE, D_FIRE_SOUTH] {
            self.office().unlock_door(door)
        }
        walk(
            self,
            &[Z_HR, Z_STORAGE, Z_IT, Z_WEST_CORRIDOR, Z_RECEPTION, Z_AUDITORIUM],
            &[Z_HR, Z_IT],
            &[D_HR, D_STORAGE, D_FIRE_SOUTH, D_AUDITORIUM, ROOM_DOORS.start + 2, ROOM_DOORS.start + 4],
            &[D_FIRE_NORTH, D_ROOM_1],
        );
        self.pass_cues();
        self.each_wing("82-mapa-ato-2");
        // Ato 3: a rede solta o norte.
        self.office().finish_job(Job::Network);
        walk(
            self,
            &[Z_SERVERS, Z_MIDDLE_CORRIDOR, Z_ROOM_2, Z_ROOM_3, Z_ROOM_4, Z_KITCHEN, Z_CANTEEN, Z_PANTRY],
            &[Z_SERVERS, Z_ROOM_2, Z_ROOM_3, Z_KITCHEN],
            &[D_SERVERS, D_FIRE_NORTH, D_ROOM_2, D_ROOM_3, D_ROOM_4, D_PANTRY],
            &[D_ROOM_1, D_FIRE_WEST],
        );
        self.pass_cues();
        self.each_wing("83-mapa-ato-3");
        // E o quadro: só falta a arma.
        self.office().finish_job(Job::Power);
        self.pass_cues();
        self.each_wing("83-mapa-da-arma");
        for (name, at) in [
            ("norte", v3(-14.0, 0.0, -58.0)),
            ("centro", v3(-4.0, 0.0, -34.5)),
            ("sul", v3(-13.5, 0.0, -20.0)),
            ("beirada", v3(14.0, 0.0, -9.0)),
        ] {
            self.office().player.at = at;
            self.office().player.paper = PaperMap::held(Wing::of(at));
            self.save(&format!("83-mapa-estando-{name}"));
        }
        // Com o que se diz por cima, e no meio de abrir.
        self.session().hud.take(&Cue::Notice("Trancada. Leitor de crachá.".to_string()), 5.0);
        self.save("84-mapa-com-aviso");
        self.session().hud = Hud::default();
        self.office().player.paper.raise = 0.55;
        self.save("84-mapa-abrindo");
        self.office().player.battery.is_on = false;
        self.office().player.paper.raise = 1.0;
        self.save("84-mapa-sem-lanterna");
        self.office().player.paper = PaperMap::default();
    }

    pub(super) fn each_wing(&mut self, name: &str) {
        self.session().hud = Hud::default();
        for wing in WINGS {
            self.office().player.paper = PaperMap::held(wing);
            self.save(&format!("{name}-{}", format!("{wing:?}").to_lowercase()));
        }
        self.office().player.paper = PaperMap::default();
    }

    /// Achar os papéis: o que se vê de longe, o painel sem a pista, o que se procura no celular e na planta.
    pub(super) fn search(&mut self) {
        // O primeiro papel, a três distâncias, com a lanterna apagada e acesa.
        let paper = self.office().clue_place(Clue::Email).at;
        for gap in [3.0, 8.0, 12.0] {
            for (suffix, torch) in [("apagada", false), ("acesa", true)] {
                self.pose(v3(paper.x, 0.0, paper.z + gap - 0.05), paper, torch);
                self.office().without_villain();
                self.session().hud = Hud::default();
                self.save(&format!("96-papel-a-{gap}m-{suffix}"));
            }
        }
        // O começo da noite, com o que se diz.
        self.session().start_attempt();
        self.office().without_villain();
        self.session().take_cues();
        self.save("97-comeco-da-noite");
        for (job, name) in [(Job::Power, "disjuntores"), (Job::Mail, "terminal")] {
            let front = Errand::Task(job).stand(self.office());
            let aim = Errand::Task(job).aim(self.office());
            self.pose(front, aim, true);
            self.office().without_villain();
            self.office().open_panel(job);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("98-sem-pista-{name}"));
        }
        // Dois painéis abertos sem nada lido e um papel já achado.
        self.pose(v3(-3.0, 0.0, -25.5), v3(-3.0, 1.5, -35.0), true);
        self.office().without_villain();
        for job in [Job::Mail, Job::Power] {
            self.office().open_panel(job);
            self.office().close_panel();
        }
        // Ler um papel não põe lugar nenhum na planta.
        self.office().puzzles.read_clue(Clue::Email);
        self.office().visited = [true; ZONES.len()];
        self.session().hud = Hud::default();
        for (wing, name) in [(Wing::Floor, "andar"), (Wing::South, "sul"), (Wing::North, "norte"), (Wing::Upper, "de-cima"), (Wing::UpperCentre, "de-cima-centro")] {
            self.office().player.paper = PaperMap::held(wing);
            self.save(&format!("99-mapa-com-marca-{name}"));
        }
        self.office().player.paper = PaperMap::default();
        // A plaquinha da sala 4, que dá para o corredor principal: de perto e de longe, com e sem a lanterna.
        let spots: Vec<DoorSpot> = self.office().doors.iter().map(|d| d.spot).collect();
        let plate = room_plates(&spots).into_iter().find(|p| zone_number(p.zone) == 4).expect("há a sala 4");
        for (name, off, aim, torch) in [
            ("encostado", v3(0.6, 0.0, 0.25), v3(0.0, 0.0, 0.0), true),
            ("perto", v3(0.9, 0.0, 0.9), v3(0.0, 0.0, -0.8), true),
            ("perto-apagada", v3(0.9, 0.0, 0.9), v3(0.0, 0.0, -0.8), false),
            ("longe", v3(0.9, 0.0, 5.0), v3(0.0, 0.0, -0.8), true),
        ] {
            let stand = plate.at.add(off);
            let aim = plate.at.add(aim);
            self.pose(v3(stand.x, 0.0, stand.z), aim, torch);
            self.office().without_villain();
            self.wait(40);
            self.look(aim);
            self.session().hud = Hud::default();
            self.save(&format!("99-plaquinha-{name}"));
        }
    }
}
