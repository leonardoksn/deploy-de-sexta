//! Pictures and measurements without anybody at the keyboard.

use crate::gfx::rl::Image;
use crate::prelude::*;
use std::path::Path;
use std::time::{Duration, Instant};

/// The scenes of `shots`, in the order they are saved.
struct Shots<'a> {
    game: &'a mut Game,
    folder: &'a Path,
    /// Only the names with one of these in them; all of them when there are none.
    wanted: &'a [String],
    all_saved: bool,
}

impl Shots<'_> {
    fn save(&mut self, name: &str) {
        if !self.wanted.is_empty() && !self.wanted.iter().any(|part| name.contains(part.as_str())) {
            return;
        }
        self.game.draw();
        let path = self.folder.join(name).with_extension("png");
        let saved = Image::from_render(self.game.renderer.screen).is_some_and(|image| image.save(&path));
        eprintln!("{name}: {} malhas, salvo = {saved}", self.game.renderer.drawn);
        self.all_saved &= saved;
    }

    fn session(&mut self) -> &mut Session {
        &mut self.game.session
    }

    fn office(&mut self) -> &mut Office {
        &mut self.game.session.office
    }

    /// Puts the player somewhere looking at a point, in a fresh attempt.
    fn pose(&mut self, at: Vec3, look: Vec3, torch: bool) {
        self.session().start_attempt();
        self.office().player.at = at;
        self.look(look);
        if torch {
            self.office().player.battery.toggle();
        }
        self.office().player.flicker = 1.0;
    }

    fn look(&mut self, at: Vec3) {
        let controls = Bot::look_at(self.office(), at);
        self.office().tick(TICK, controls);
    }

    fn wait(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.office().tick(TICK, Controls::default());
        }
    }

    /// Carrega uma noite salva no escritório e depois começa outra no mercado: tudo o que está montado troca duas vezes.
    fn change_of_place(&mut self) {
        let office = Plan::of(Map::Office, self.session().plan.font.clone());
        self.session().saved = Some(Office::new(&office, 7).snapshot());
        self.session().load();
        self.look(v3(0.0, 1.2, -20.0));
        self.save("troca-1-escritorio");
        self.pose(MARKET_START, MARKET_START_LOOK, false);
        self.session().hud = Hud::default();
        self.save("troca-2-mercado")
    }

    /// Cada sala do mercado e cada parada da ronda, sem lanterna e com ela.
    /// Cada lugar que o pé de cabra força, de perto e de longe, como quem chega sem ter tentado.
    fn pry_places(&mut self) {
        let place = if self.office().map == Map::Market { "mercado" } else { "escritorio" };
        for (n, spot) in self.office().pry_spots().into_iter().enumerate() {
            for (suffix, away) in [("perto", 1.25), ("longe", 2.6)] {
                let (at, look) = self.office().facing_pry_spot(spot, away);
                self.pose(at, look, true);
                self.office().without_villain();
                self.look(look);
                self.session().hud = Hud::default();
                self.save(&format!("marca-{place}-{n:02}-{suffix}"))
            }
        }
    }

    /// A mochila com os curativos empilhados, aberta e fechada.
    fn bandage_stacks(&mut self) {
        self.pose(v3(7.5, 0.0, -26.0), v3(7.5, 1.3, -30.0), true);
        let o = self.office();
        o.without_villain();
        o.pack = Pack::default();
        for thing in [Thing::Bandage, Thing::Bandage, Thing::Bandage, Thing::Bandage, Thing::Crowbar] {
            o.stow(Carried { thing });
        }
        self.wait(30);
        self.save("curativos-na-mao");
        self.office().pack.is_open = true;
        self.save("curativos-na-mochila")
    }

    fn market(&mut self) {
        let extra = [(22.0, 28.4), (28.0, 36.0), (40.7, 33.0), (57.5, 47.0), (70.4, 37.0), (30.8, 57.0), (66.0, 55.0), (79.8, 10.0), (89.8, 27.0)];
        let stops: Vec<Vec3> = [MARKET_START].into_iter().chain(market_round()).chain(extra.map(|(x, z)| v3(x, 0.0, z))).collect();
        for (i, at) in stops.iter().enumerate() {
            let name = zone_of(*at).map_or("fora", |zone| ZONES[zone].name).to_lowercase().replace([' ', '(', ')'], "-");
            // De costas para a lente ou de lado, tanto faz: olha para o fundo da sala.
            let look = if i == 0 { MARKET_START_LOOK } else { stops.get(i + 1).copied().unwrap_or(MARKET_START) };
            for (suffix, torch) in [("", false), ("-lanterna", true)] {
                self.pose(*at, look.add(v3(0.0, 1.2, 0.0)), torch);
                self.session().hud = Hud::default();
                self.save(&format!("mercado-{i:02}-{name}{suffix}"))
            }
        }
    }

    /// Cada passo das cinco sequências do mercado, de frente para a coisa e com ela à mão, e os papéis abertos.
    fn market_steps(&mut self) {
        let steps: [(&str, Station); 17] = [
            ("cartoes", Station::Sheet(2)),
            ("chaves-do-ponto", Station::Sheet(1)),
            ("armario", Station::Locker(3)),
            ("chave-preparos", Station::Take(MarketFind::PrepKey)),
            ("quadro", Station::Lever(2)),
            ("aviso-do-quadro", Station::Sheet(4)),
            ("caixa-apagado", Station::Sheet(3)),
            ("haste", Station::Take(MarketFind::Rod)),
            ("chave-do-fiscal", Station::Take(MarketFind::FiscalKey)),
            ("caixa-aceso", Station::Till),
            ("aviso-do-rack", Station::Sheet(0)),
            ("chave-frio", Station::Take(MarketFind::ColdKey)),
            ("molho", Station::Take(MarketFind::ManagerKeys)),
            ("cracha", Station::Take(MarketFind::Badge)),
            ("gerencia", Station::ManagerDesk),
            ("recebimento", Station::ReceivingDesk),
            ("servidor", Station::Server),
        ];
        for (i, (name, station)) in steps.into_iter().enumerate() {
            self.pose(MARKET_START, MARKET_START_LOOK, true);
            let o = self.office();
            if i >= 3 {
                o.quest.lockers[o.quest.locker] = true
            }
            if i >= 8 {
                o.quest.levers = [false, false, true, true]
            }
            if name == "cracha" {
                o.quest.taken[MarketFind::ManagerKeys as usize] = true;
                o.mark_market(MarketMarco::ManagerKeys)
            }
            let (at, target) = MarketErrand::Use(station).stand(o);
            o.player.at = o.grid.nearest_point(at);
            let look = target.map_or(at, |(_, at)| at);
            self.look(look.add(v3(0.0, 1.2, 0.0)));
            self.session().hud = Hud::default();
            self.save(&format!("passo-{i:02}-{name}"));
            if let Station::Sheet(k) = station {
                self.office().read_market_sheet(k);
                self.wait(20);
                self.save(&format!("papel-{k}"))
            }
        }
        // O celular do mercado: a tela inicial, o passo e o mapa, com o que já se andou.
        for (name, page) in [("inicio", PhonePage::Home), ("fazer", PhonePage::Objectives), ("mapa", PhonePage::Map)] {
            self.pose(v3(31.0, 0.0, 15.8), v3(31.0, 1.2, 20.0), true);
            let o = self.office();
            for zone in [Z_STAFF_CORRIDOR, Z_FIRST_CHANGING_ROOM, Z_OFFICE_STAIRS, Z_TIME_CLOCK, Z_MONITORS] {
                o.visited[zone] = true
            }
            o.use_door(market_door(31.0, 17.0));
            o.player.handset = Handset { page, has_map: true, ..Handset::held(1.0) };
            self.session().hud = Hud::default();
            self.save(&format!("celular-{name}"))
        }
        self.pose(MARKET_SAVE_SPOT.point(v3(0.4, 0.0, 1.4)), MARKET_SAVE_SPOT.point(v3(0.0, 1.0, 0.3)), false);
        self.session().hud = Hud::default();
        self.save("passo-salvar");
        // As portas, do lado de quem chega: a grade no meio da subida também.
        for (name, x, z, side, up) in [
            ("grade-restaurante", 72.0, 62.0, 1.6, 0.0),
            ("grade-subindo", 72.0, 62.0, 1.6, 0.5),
            ("grade-chaveiro", 54.0, 65.0, -1.6, 0.0),
            ("etiqueta-preparos", 31.0, 17.0, 1.2, 0.0),
            ("etiqueta-frio", 43.0, 17.0, 1.2, 0.0),
            ("trincos", 13.0, 50.0, -1.2, 0.0),
            ("corrente", 18.0, 57.0, 1.2, 0.0),
            ("portao-conferencia", 96.0, 12.0, -1.6, 0.0),
            ("portao-docas", 107.0, 12.0, -1.6, 0.0),
            ("camara", 35.0, 14.0, 1.2, 0.0),
            ("vestiario", 10.0, 17.0, -2.4, 0.0),
            ("leitor-monitoramento-a", 13.0, 42.5, -1.5, 0.0),
            ("leitor-monitoramento-b", 13.0, 42.5, 1.5, 0.0),
            ("leitor-rack-a", 13.0, 50.0, -1.5, 0.0),
            ("leitor-rack-b", 13.0, 50.0, 1.5, 0.0),
        ] {
            self.pose(MARKET_START, MARKET_START_LOOK, true);
            let o = self.office();
            let door = market_door(x, z);
            let spot = o.doors[door].spot;
            let out = if spot.yaw.abs() == 90.0 { v3(side, 0.0, 0.0) } else { v3(0.0, 0.0, side) };
            o.player.at = o.grid.nearest_point(spot.at.add(out));
            o.doors[door].angle = spot.open_degrees * up;
            self.look(spot.at.add(v3(0.0, 1.3, 0.0)));
            self.session().hud = Hud::default();
            self.save(&format!("porta-{name}"))
        }
    }

    /// De frente para cada parede de cada sala, encostado e a um passo: a luz não pode aparecer onde não chega.
    fn walls(&mut self) {
        for (i, zone) in ZONES[Map::Office.zones()].iter().enumerate().filter(|(_, zone)| zone.is_room) {
            let a = zone.area;
            let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
            for (side, way) in [("n", v3(0.0, 0.0, -1.0)), ("s", v3(0.0, 0.0, 1.0)), ("o", v3(-1.0, 0.0, 0.0)), ("l", v3(1.0, 0.0, 0.0))]
            {
                let far = (way.x.abs() * a.width + way.z.abs() * a.depth) * 0.5;
                for (name, gap) in [("encostado", 0.4), ("um-passo", 1.4)] {
                    let at = middle.add(way.scale(far - gap));
                    self.pose(at, at.add(way).add(v3(0.0, 1.4, 0.0)), true);
                    self.office().without_villain();
                    let near = self.office().grid.nearest_point(at);
                    self.office().player.at = near;
                    self.wait(10);
                    self.session().hud = Hud::default();
                    self.save(&format!("luz-{i:02}-{side}-{name}"))
                }
            }
        }
    }

    /// A escada interna e o trecho do andar de cima: quem sobe, a volta lá em cima, quem desce e ele atrás.
    fn stairs(&mut self) {
        if !self.wanted.iter().any(|part| part.contains("escada")) {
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

    fn walk_and_save(&mut self, name: &str, goals: &[Vec3], every: usize, run: bool) {
        let mut bot = Bot::default();
        let mut ticks = 0;
        for goal in goals {
            for _ in 0..1500 {
                if ticks % every == 0 {
                    self.session().hud = Hud::default();
                    self.save(&format!("{name}-{:02}", ticks / every))
                }
                let o = self.office();
                if Bot::is_at(o, *goal) || !o.running || o.downed.is_some() {
                    break;
                }
                o.grace = 1.0;
                let controls = bot.walk_to(o, *goal, run, TICK);
                o.tick(TICK, controls);
                ticks += 1
            }
        }
    }

    /// Os planos encenados do Bevy (`bevy/src/planos.rs`): dois lugares de cada área.
    fn cameras(&mut self) {
        let places = [
            ("entrada", v3(-0.5, 0.0, -33.0), v3(0.5, 0.0, -36.0)),
            ("corredor", v3(7.5, 0.0, -14.0), v3(7.5, 0.0, -21.0)),
            ("sala-de-vidro", v3(-7.5, 0.0, -57.8), v3(-7.5, 0.0, -55.0)),
            ("reuniao", v3(-17.5, 0.0, -62.5), v3(-20.5, 0.0, -58.0)),
            ("banheiro", v3(10.5, 0.0, -12.2), v3(12.0, 0.0, -10.0)),
            ("auditorio", v3(10.0, 0.0, -45.0), v3(16.5, 0.0, -38.0)),
        ];
        for (i, (name, first, second)) in places.into_iter().enumerate() {
            for (letter, at) in [("a", first), ("b", second)] {
                self.pose(at, at.add(v3(-2.0, 1.4, -2.0)), true);
                self.save(&format!("camera-{}{letter}-{name}", i + 1));
            }
        }
        // Com o vilão perto, a câmera que segue.
        self.pose(v3(7.5, 0.0, -14.0), v3(7.5, 1.4, -22.0), true);
        self.office().summon(v3(7.5, 0.0, -21.0), PI);
        self.save("camera-7-vilao-perto");
    }

    fn floor(&mut self) {
        self.save("01-titulo");
        self.session().has_old_save = true;
        self.save("01-titulo-com-partida-antiga");
        self.session().has_old_save = false;
        self.pose(START_AT, v3(-9.0, 1.1, -37.0), false);
        self.save("02-inicio");
        self.pose(v3(-9.0, 0.0, -35.0), EXIT.point(v3(0.4, 1.4, 0.0)), true);
        self.save("03-saida");
        self.pose(v3(-3.6, 0.0, -20.5), v3(2.6, 1.0, -18.0), true);
        self.save("04-mesas-lanterna");
        self.pose(WALL_SCREEN.point(v3(0.0, 0.0, 5.0)), WALL_SCREEN.point(v3(0.0, 1.4, 0.0)), false);
        self.save("05-telao");
        self.pose(v3(1.0, 0.0, -35.0), TREE_AT.add(v3(0.0, 1.1, 0.0)), false);
        self.save("07-arvore");
        self.pose(v3(-6.0, 0.0, -71.0), v3(-16.0, 1.0, -78.0), false);
        self.save("08-copa");
        // The sign from the side, where the letters used to sink into the wall.
        self.pose(v3(8.6, 0.0, -33.5), v3(6.1, 2.1, -39.5), false);
        self.session().hud = Hud::default();
        self.save("13-letreiro");
        for (name, stand) in [("14-quadro", POWER_BOARD), ("14-rede", NETWORK_RACK), ("14-ponto", MAIL_DESK)] {
            self.pose(stand.point(v3(0.3, 0.0, 2.2)), stand.point(v3(0.0, 1.4, 0.0)), true);
            self.save(name)
        }
        self.glass_doors()
    }

    /// O acabamento: as vistas que o usuário reprovou, cada coisa presa à parede e cada porta aberta.
    fn finishing(&mut self) {
        let open_all = |shots: &mut Self| {
            for door in &mut shots.office().doors {
                (door.is_open, door.angle) = (true, door.spot.open_degrees)
            }
        };
        // Cada área, de dois cantos opostos.
        for (i, zone) in ZONES[Map::Office.zones()].iter().enumerate() {
            let a = &zone.area;
            for (side, low, high) in [("nw", 0.0, 1.0), ("se", 1.0, 0.0)] {
                let inside = |t: f32, from: f32, size: f32| from + 0.9 + t * (size - 1.8);
                let corner = |t: f32| v3(inside(t, a.x, a.width), 0.0, inside(t, a.z, a.depth));
                let from = self.office().grid.nearest_point(corner(low));
                self.pose(from, corner(high).add(v3(0.0, 1.3, 0.0)), true);
                open_all(self);
                self.session().hud = Hud::default();
                self.save(&format!("a-area-{i:02}-{side}"))
            }
        }
        let mut stands: Vec<(String, Stand)> = Vec::new();
        stands.extend(PHONES.iter().enumerate().map(|(i, s)| (format!("telefone-{i}"), *s)));
        stands.extend(SECTORS.iter().enumerate().map(|(i, s)| (format!("disjuntor-{i}"), s.breaker)));
        stands.extend(JOBS.iter().map(|job| (format!("painel-{job:?}").to_lowercase(), job.stand())));
        for clue in CLUES {
            let place = self.office().clue_place(clue);
            self.pose(place.front, place.at, true);
            self.save(&format!("a-pista-{clue:?}").to_lowercase());
            // E o objeto sem ninguém na frente: quem olha fica de lado.
            let back = v3(place.front.x - place.at.x, 0.0, place.front.z - place.at.z).normalize_or_zero();
            let side = v3(back.z, 0.0, -back.x);
            let from = self.office().grid.nearest_point(place.at.add(back.scale(1.5)).add(side.scale(1.1)));
            self.pose(from, place.at, true);
            self.save(&format!("a-objeto-{clue:?}").to_lowercase())
        }
        for (name, stand) in stands {
            self.pose(stand.point(v3(0.5, 0.0, 1.5)), stand.point(v3(0.0, 1.4, 0.0)), true);
            self.save(&format!("a-{name}"))
        }
        for i in 0..self.office().doors.len() {
            let spot = self.office().doors[i].spot;
            let side = -spot.open_degrees.signum();
            let at = placed_yaw(spot.at, spot.yaw);
            let (from, to) = (at.transform_point3(v3(0.9, 0.0, 2.2 * side)), at.transform_point3(v3(-0.5, 1.3, 0.4 * side)));
            self.pose(from, to, true);
            open_all(self);
            self.session().hud = Hud::default();
            self.save(&format!("a-aberta-{i:02}"))
        }
    }

    /// O caminho do ato 1: as salas de cima com o que se busca nelas, as gavetas de discos e o que vai para o bolso.
    fn first_act(&mut self) {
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

    /// As cenas do fim do ato no andar: a recepção que apaga e o corte para o monstro, em três lugares dele.
    fn act_scenes(&mut self) {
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
            o.reading = Reading::Doors(0.0);
            for door in &mut o.doors {
                door.locked = false
            }
            self.wait(75);
            self.session().hud = Hud::default();
            self.save(&format!("cena-9-{i}"))
        }
    }

    /// A descida inteira, com as teclas do robô: uma foto em cada trecho.
    fn descent(&mut self) {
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

    /// A máquina velha: a sala, ela de perto e a tela em cada momento.
    fn old_machine(&mut self) {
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
        shot("1-disco-errado", &|o| (o.machine.thrown, o.discs.carried, o.panel_alarm) = (0.5, Some(14), ALARM_SECONDS));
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
            (o.machine.pieces, o.machine.plug) = (3, Plug::Office);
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

    /// As trancas: cada porta antes e depois, o que se lê ao tentar, as coisas de arremessar, as gavetas, os armários, o crachá saindo e os atalhos.
    fn locks(&mut self) {
        let door = |shots: &mut Self, name: &str, i: usize, side: f32, far: f32| {
            let spot = shots.office().doors[i].spot;
            let at = |x: f32, z: f32| placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z * side));
            let (from, look) = (at(0.7, far), at(0.25, 0.0).add(v3(0.0, 1.25, 0.0)));
            shots.office().player.at = from;
            shots.look(look);
            shots.office().player.battery.is_on = true;
            shots.wait(30);
            shots.session().hud = Hud::default();
            shots.save(name)
        };
        // A do corredor principal e a do depósito dividem um canto: de longe, só a outra estaria ao alcance.
        for (name, i, far) in
            [("t-deposito", D_STORAGE, 1.0), ("t-corredor", D_FIRE_SOUTH, 1.0), ("t-eletronica", D_FIRE_NORTH, 1.0)]
        {
            self.pose(START_AT, START_AT, true);
            let outside = self.office().doors[i].inside;
            let side = if outside != 0.0 { -outside } else { 1.0 };
            door(self, &format!("{name}-trancada"), i, side, far);
            self.office().use_door(i);
            self.pass_cues();
            self.wait(4);
            self.pass_cues();
            self.save(&format!("{name}-tentada"));
            self.office().unlock_door(i);
            self.office().swing_door(i, true);
            door(self, &format!("{name}-destrancada"), i, side, far);
        }
        for (name, (i, x, z)) in ["t-atalho-recepcao", "t-atalho-noroeste"].into_iter().zip(BARS) {
            self.pose(START_AT, START_AT, true);
            let open_side = self.office().doors[i].side_of(v3(x, 0.0, z));
            door(self, &format!("{name}-barrado"), i, open_side, 2.2);
            door(self, &format!("{name}-pelo-outro-lado"), i, -open_side, 2.2);
            self.office().player.at = v3(x, 0.0, z);
            self.office().use_door(i);
            self.wait(60);
            door(self, &format!("{name}-aberto"), i, open_side, 2.6);
        }
        let loose: Vec<Vec3> =
            self.office().loose.iter().filter(|l| matches!(l.thing, Thing::Mug | Thing::Stapler)).map(|l| l.at).collect();
        for (i, at) in loose.into_iter().enumerate() {
            let from = (0..16).map(|k| at.add(turn_y(v3(0.0, -at.y, 1.3), k as f32 * TAU / 16.0)));
            let from = from.map(|p| self.office().grid.nearest_point(p)).min_by(|a, b| {
                let off = |p: &Vec3| (flat_distance(*p, at) - 1.3).abs();
                off(a).total_cmp(&off(b))
            });
            self.pose(from.expect("dezesseis lugares"), at, true);
            self.session().hud = Hud::default();
            self.save(&format!("t-arremesso-{i}"))
        }
        let near = |shots: &mut Self, name: &str, stand: Stand, back: f32, height: f32| {
            shots.office().player.at = stand.point(v3(0.35, 0.0, back));
            shots.look(stand.point(v3(0.0, height, 0.2)));
            shots.office().player.battery.is_on = true;
            shots.wait(20);
            shots.session().hud = Hud::default();
            shots.save(name)
        };
        self.pose(START_AT, START_AT, true);
        near(self, "t-gaveta-fechada", STASHES[ST_DRAWER].stand, 1.3, 0.8);
        self.office().open_stash(ST_DRAWER);
        near(self, "t-gaveta-com-chave", STASHES[ST_DRAWER].stand, 1.2, 0.8);
        near(self, "t-armario-emperrado", STASHES[ST_WATCH].stand, 1.7, 0.95);
        self.office().hold_only(Thing::Crowbar);
        self.office().open_stash(ST_WATCH);
        near(self, "t-armario-forcado", STASHES[ST_WATCH].stand, 1.7, 0.95);
        near(self, "t-relogio-antes", MAIL_DESK, 1.4, 1.1);
        self.office().finish_job(Job::Mail);
        self.office().cues.clear();
        near(self, "t-cracha-saindo", MAIL_DESK, 1.0, 1.05);
        // O pé de cabra onde ele começa, e a chave da despensa na mesa dela.
        self.pose(v3(11.3, 0.0, -28.2), v3(12.4, 0.0, -28.2), true);
        self.session().hud = Hud::default();
        self.save("t-pe-de-cabra");
        let key = key_on_table(self.office().puzzles.solutions.pantry);
        self.office().player.at = key.add(v3(0.0, -key.y, 1.1));
        self.look(key);
        self.wait(10);
        self.session().hud = Hud::default();
        self.save("t-chave-da-despensa")
    }

    /// Cada porta com leitor de crachá, dos dois lados, sem energia e com ela.
    fn badge_doors(&mut self) {
        let names = ["rede", "divisa", "rh", "auditorio", "escada-interna", "data-center"];
        for (power, state) in [(false, "sem-energia"), (true, "com-energia")] {
            self.session().start_attempt();
            for (name, i) in names.into_iter().zip(READER_DOORS) {
                for (side, face) in [(1.0, "a"), (-1.0, "b")] {
                    let spot = self.office().doors[i].spot;
                    let at = |x: f32, z: f32| placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z * side));
                    self.pose(at(-0.35, 1.1), at(0.7, 0.0).add(v3(0.0, 1.25, 0.0)), true);
                    if power && !self.office().has_power() {
                        self.office().finish_job(Job::Power)
                    }
                    self.wait(40);
                    self.session().hud = Hud::default();
                    self.office().cues.clear();
                    self.save(&format!("cracha-{name}-{face}-{state}"))
                }
            }
        }
    }

    /// Cada ponto que se examina: de longe, como quem chega, e no plano de perto.
    fn evidence(&mut self) {
        self.session().start_attempt();
        for evidence in EVIDENCES {
            let spot = evidence.spot(self.office());
            let away = v3(spot.eye.x - spot.at.x, 0.0, spot.eye.z - spot.at.z).normalize_or_zero();
            let floor = v3(spot.at.x, 0.0, spot.at.z);
            self.pose(floor.add(away.scale(1.9)), spot.at, true);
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
    fn notebook(&mut self) {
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
        let (front, aim) = (Errand::Task(Job::Network).stand(self.office()), Errand::Task(Job::Network).aim(self.office()));
        self.pose(front, aim, true);
        self.office().without_villain();
        self.office().jot(Jot::Seen(Evidence::Intercom));
        self.office().open_panel(Job::Network);
        self.wait(30);
        self.session().hud = Hud::default();
        self.save("caderno-painel-cabos");
        self.office().close_panel();
        let (front, aim) = (Errand::Task(Job::Mail).stand(self.office()), Errand::Task(Job::Mail).aim(self.office()));
        self.pose(front, aim, true);
        let o = self.office();
        o.without_villain();
        o.finish_job(Job::Power);
        [Clue::Email, Clue::Card, Clue::Roster].into_iter().for_each(|clue| o.puzzles.read_clue(clue));
        o.pack.unturned = Default::default();
        o.open_panel(Job::Mail);
        self.wait(30);
        self.session().hud = Hud::default();
        self.save("caderno-painel-ponto");
        self.office().close_panel();
    }

    /// The villain behind a door of glass, shut and open, and a box of ammunition from close.
    fn glass_doors(&mut self) {
        self.session().start_attempt();
        let i = self.office().doors.iter().position(|d| d.spot.has_blinds).unwrap();
        for (name, open) in [("15-porta-de-vidro", false), ("15-porta-de-vidro-aberta", true)] {
            let spot = self.office().doors[i].spot;
            let side = |x: f32, z: f32| placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z));
            self.pose(side(-0.5, 2.6), side(0.1, -2.0).add(v3(0.0, 1.2, 0.0)), true);
            if self.office().doors[i].is_open != open {
                self.office().use_door(i)
            }
            self.wait(40);
            self.office().summon(side(0.1, -1.9), yaw_of(side(-0.5, 2.6).sub(side(0.1, -1.9))));
            self.wait(4);
            self.session().hud = Hud::default();
            self.office().cues.clear();
            self.save(name)
        }
        self.pose(AMMO_AT[0].add(v3(0.2, 0.0, 1.3)), AMMO_AT[0].add(v3(0.0, 0.1, 0.0)), true);
        self.office().take_gun();
        self.office().player.at = AMMO_AT[0].add(v3(0.2, 0.0, 1.3));
        self.look(AMMO_AT[0].add(v3(0.0, 0.1, 0.0)));
        self.session().hud = Hud::default();
        self.save("16-caixa-de-municao")
    }

    fn villain(&mut self) {
        // At three metres, with the flashlight on him.
        self.pose(v3(7.5, 0.0, -24.0), v3(7.5, 1.5, -20.0), true);
        self.office().summon(v3(7.5, 0.0, -20.8), 0.0);
        self.wait(20);
        self.office().player.flicker = 1.0;
        self.save("09-vilao");
        // Inside a locker, through the slats.
        let i = nearest_hideout(self.office(), v3(15.4, 0.0, -10.0));
        let place = self.office().hideouts[i].place;
        self.pose(place.entrance, place.at.add(v3(0.0, 1.4, 0.0)), false);
        self.office().enter_hiding(i);
        let front = place.at.lerp(place.entrance, 3.0);
        self.office().summon(front, PI * 0.5);
        self.wait(20);
        self.save("10-armario");
        // Played until he strikes, twice.
        self.pose(v3(7.5, 0.0, -20.0), v3(7.5, 1.6, -14.0), true);
        self.office().summon(v3(7.5, 0.0, -14.0), 0.0);
        self.office().villain.brain.start_chase(Reason::Sight);
        // O primeiro golpe: o aviso, a garra que desce, o empurrão e como a imagem fica depois.
        for _ in 0..900 {
            if self.office().villain.strike.is_warning() {
                break;
            }
            self.session().play(TICK, Controls::default());
        }
        for (name, steps) in [("11-aviso", 20), ("11-golpe", 18), ("11-empurrao", 14), ("11-ferido", 90)] {
            for _ in 0..steps {
                self.session().play(TICK, Controls::default());
            }
            self.save(name);
        }
        for _ in 0..1500 {
            if self.office().downed.is_some() {
                break;
            }
            self.session().play(TICK, Controls::default());
        }
        for _ in 0..40 {
            self.session().play(TICK, Controls::default());
        }
        self.save("11-queda");
        for _ in 0..1500 {
            if self.session().screen == Screen::Playing {
                self.session().play(TICK, Controls::default());
            }
        }
        self.session().locked_left = 0.0;
        self.save("11-captura");
        self.all_saved &= self.session().screen == Screen::Caught;
    }

    /// O golpe jogado de verdade, uma foto a cada décimo de segundo: um acerto, um que mata, um erro, um no vão de uma porta
    /// e um tiro que o derruba. Em sequência se vê se o corpo pula de uma pose para a outra.
    fn strikes(&mut self) {
        const EVERY: usize = 6;
        let way = self.office().doors[4].spot.at;
        let hall = (v3(7.5, 0.0, -20.0), v3(7.5, 0.0, -14.0));
        for (name, (player, him), shots) in [
            ("acerta", hall, 24),
            ("erra", hall, 20),
            ("porta", (way.add(v3(0.0, 0.0, 1.1)), way.add(v3(0.0, 0.0, -3.0))), 18),
            ("cai", hall, 24),
            ("mata", hall, 38),
        ] {
            self.pose(player, him.add(v3(0.0, 1.5, 0.0)), true);
            if name == "porta" && !self.office().doors[4].is_open {
                self.office().doors[4].locked = false;
                self.office().use_door(4);
                self.wait(40)
            }
            self.session().hud = Hud::default();
            let o = self.office();
            o.life.heal(4);
            if name == "mata" {
                o.life.hurt(2);
            }
            o.arrived = true;
            o.summon(him, yaw_of(player.sub(him)));
            o.villain.brain.start_chase(Reason::Sight);
            if name == "cai" {
                o.villain.pose.at = him;
                for i in 0..shots {
                    self.office().villain.pose.stance = if i < 10 { Stance::Hurt } else { Stance::Fallen };
                    self.office().villain.pose.stride = ((i as f32 - 10.0) / 10.0).clamp(0.0, 1.0);
                    self.save(&format!("seq-{name}-{i:02}"))
                }
                continue;
            }
            for _ in 0..900 {
                if self.office().villain.strike.is_warning() {
                    break;
                }
                self.session().play(TICK, Controls::default());
            }
            for i in 0..shots {
                self.save(&format!("seq-{name}-{i:02}"));
                for _ in 0..EVERY {
                    // Recua até sair do alcance.
                    let back = if name == "erra" && i < 9 { -1.0 } else { 0.0 };
                    self.session().play(TICK, Controls { ahead: back, ..Default::default() });
                }
            }
            self.session().screen = Screen::Playing;
            self.session().locked_left = 0.0;
        }
    }

    /// Os golpes novos jogados de verdade, um a cada décimo de segundo: a investida que pega e a que acaba na parede, a
    /// varredura, a tira que acerta e a que crava.
    fn blows(&mut self) {
        let (north, south) = (v3(7.5, 0.0, -26.0), v3(7.5, 0.0, -20.0));
        for (name, kind, player, him, shots) in [
            ("investida", BlowKind::Charge, north, south, 26),
            ("parede", BlowKind::Charge, v3(7.5, 0.0, -13.0), v3(7.5, 0.0, -18.5), 34),
            ("varredura", BlowKind::Sweep, north, north.add(v3(0.9, 0.0, 0.9)), 14),
            ("estilhaco", BlowKind::Shard, north, north.add(v3(0.0, 0.0, 8.0)), 18),
            ("estilhaco-longe", BlowKind::Shard, north, north.add(v3(0.0, 0.0, 11.8)), 20),
            ("cravada", BlowKind::Shard, north, north.add(v3(0.0, 0.0, 6.0)), 22),
        ] {
            self.pose(player, him.add(v3(0.0, 1.5, 0.0)), true);
            self.session().hud = Hud::default();
            let o = self.office();
            o.life.heal(4);
            o.shard = None;
            o.arrived = true;
            // Na varredura, quem joga está ao lado dele.
            let turned = if kind == BlowKind::Sweep { radians(100.0) } else { 0.0 };
            o.summon(him, yaw_of(player.sub(him)) + turned);
            o.villain.brain.start_chase(Reason::Sight);
            o.warn(kind);
            for i in 0..shots {
                self.session().hud = Hud::default();
                self.save(&format!("seq-{name}-{i:02}"));
                for _ in 0..6 {
                    // Depois de sair da frente, os olhos voltam para ele.
                    if matches!((name, i), ("parede", 13..) | ("cravada", 14..)) {
                        let o = self.office();
                        o.player.yaw = yaw_of(o.villain.at.sub(o.player.at))
                    }
                    // Quem escapa anda para o lado antes do fim do aviso.
                    let leaves = matches!((name, i), ("parede", 6..=12) | ("cravada", 8..=13));
                    self.session().play(TICK, Controls { right: f32::from(leaves), ..Default::default() });
                }
            }
            self.session().screen = Screen::Playing;
            self.session().locked_left = 0.0;
        }
    }

    /// A tira de perto: no ar, vindo para quem joga, e cravada na parede.
    fn strips(&mut self) {
        for (name, at, look, tip, way) in [
            ("no-ar", v3(7.5, 0.0, -26.0), v3(7.5, 1.5, -20.0), v3(7.3, 1.3, -23.0), v3(0.0, 0.0, -1.0)),
            ("de-lado", v3(7.5, 0.0, -26.0), v3(7.5, 1.5, -20.0), v3(7.9, 1.3, -23.6), v3(1.0, 0.0, 0.0)),
            ("na-parede", v3(7.2, 0.0, -20.0), v3(8.7, 1.3, -22.0), v3(8.62, 1.35, -22.0), v3(0.8, -0.05, -0.6)),
        ] {
            self.pose(at, look, true);
            self.office().without_villain();
            self.session().hud = Hud::default();
            self.office().shard = Some(Shard { at: tip, velocity: Vec3::ZERO, way, time: 0.0 });
            self.save(&format!("12-tira-{name}"))
        }
    }

    /// The villain in everything he does, three metres away (a varredura e o arremesso da tira, em `blows`), from the front and from the side.
    fn poses(&mut self) {
        let at = v3(7.5, 0.0, -26.6);
        for (name, stance, stride) in [
            ("anda", Stance::Walk, 0.4),
            ("persegue", Stance::Chase, 0.5),
            ("alcanca", Stance::Reach, 0.0),
            ("abaixa", Stance::Stoop, 0.0),
            ("ferido", Stance::Hurt, 0.0),
            ("ajoelha", Stance::Kneel, 0.0),
            ("cai", Stance::Fallen, 1.0),
            ("ergue", Stance::Raise, 0.0),
            ("golpeia", Stance::Strike, 0.0),
            ("arma", Stance::Draw, 0.0),
            ("estoca", Stance::Thrust, 0.0),
            ("erra", Stance::Missed, 0.0),
            ("levanta", Stance::Rise, 0.0),
            ("arrasta", Stance::Crawl, 0.4),
            ("derrota", Stance::Defeat, 0.0),
            ("prepara", Stance::Brace, 0.0),
            ("investe", Stance::Rush, 0.3),
            ("atordoado", Stance::Dazed, 0.0),
            ("recolhe", Stance::Coil, 0.0),
            ("mira", Stance::Aim, 0.0),
        ] {
            for (side, yaw) in [("frente", 0.0), ("lado", 100.0)] {
                self.pose(v3(7.5, 0.0, -29.3), at.add(v3(0.0, 1.0, 0.0)), true);
                self.session().hud = Hud::default();
                let o = self.office();
                (o.arrived, o.villain.active) = (true, true);
                o.villain.pose = Pose { at, yaw: radians(yaw), stance, stride, moving: stance != Stance::Reach };
                self.game.renderer.settle(&mut self.game.session.office);
                self.save(&format!("12-{name}-{side}"));
            }
        }
    }

    /// The same places with the flashlight off and on.
    fn lights(&mut self) {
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
    fn tricks(&mut self) {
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
    fn warnings(&mut self) {
        let entrance = self.office().hideouts[0].place.entrance;
        self.pose(entrance, entrance, false);
        let o = self.office();
        o.summon(o.grid.nearest_point(entrance.add(v3(0.0, 0.0, 3.0))), PI);
        o.villain.brain.start_chase(Reason::Sight);
        o.enter_hiding(0);
        self.session().hud = Hud::default();
        self.save("55-visto-entrando");
    }

    /// A arma no armário da Vigilância, os tiros nele até os joelhos, e o empurrão do pé de cabra, jogados de verdade.
    fn arms(&mut self) {
        self.pose(STASHES[ST_WATCH].stand.point(v3(1.4, 0.0, 1.3)), WEAPON_AT, true);
        self.office().without_villain();
        self.office().hold_only(Thing::Crowbar);
        self.office().open_stash(ST_WATCH);
        self.wait(50);
        self.look(WEAPON_AT);
        self.session().hud = Hud::default();
        self.save("60-arma-no-armario");
        let (him, me) = (v3(7.4, 0.0, -34.4), v3(7.4, 0.0, -38.0));
        self.pose(me, him.add(v3(0.0, 1.3, 0.0)), true);
        self.office().take_gun();
        self.office().summon(him, 0.0);
        let aim = Controls { aim: true, ..Controls::default() };
        for hit in 1..=4 {
            self.office().arms.rounds = 4;
            self.office().arms.stun_left = 0.05;
            (0..12).for_each(|_| self.session().play(TICK, aim));
            self.session().play(TICK, Controls { fire_pressed: true, ..aim });
            (0..9).for_each(|_| self.session().play(TICK, aim));
            self.session().hud = Hud::default();
            match hit {
                1 => self.save("61-acerto"),
                4 => {
                    (0..60).for_each(|_| self.session().play(TICK, aim));
                    self.session().hud = Hud::default();
                    self.save("62-de-joelhos")
                }
                _ => {}
            }
            (0..40).for_each(|_| self.session().play(TICK, aim))
        }
        self.all_saved &= self.office().arms.kneels;
        self.pose(me, him.add(v3(0.0, 1.3, 0.0)), true);
        let o = self.office();
        o.hold_only(Thing::Crowbar);
        o.summon(me.add(v3(0.0, 0.0, 1.3)), PI);
        self.look(me.add(v3(0.0, 1.3, 1.3)));
        self.office().start_swing();
        for i in 0..8 {
            self.session().hud = Hud::default();
            self.save(&format!("63-pe-de-cabra-{i}"));
            (0..6).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        // As caixas de cartuchos, onde estão.
        for (i, at) in AMMO_AT.into_iter().enumerate() {
            let from = self.office().grid.nearest_point(at.add(v3(0.0, 0.0, 1.4)));
            self.pose(from, at, true);
            self.office().without_villain();
            self.wait(20);
            self.look(at);
            self.session().hud = Hud::default();
            self.save(&format!("64-cartuchos-{i}"))
        }
    }

    /// A porta que ele arromba na última etapa, a linha no visor da divisa e a recepção que se apaga.
    fn growth(&mut self) {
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

    /// As criaturas menores: onde aparecem, como andam, como batem e como caem, jogadas de verdade.
    fn cloths(&mut self) {
        let head = v3(0.0, 1.2, 0.0);
        let mut shot = |name: &str, i: usize, me: Vec3, at: Vec3, cloth: Cloth, seconds: f32, blows: usize| {
            self.pose(me, at.add(head), true);
            self.office().without_villain();
            self.wait(20);
            let yaw = yaw_of(me.sub(at));
            let turn = if cloth.state == ClothState::Still { cloth.yaw } else { yaw };
            self.office().cloths.all[i] = Cloth { at, yaw: turn, ..cloth };
            (0..(seconds / TICK) as usize).for_each(|_| self.session().play(TICK, Controls::default()));
            for _ in 0..blows {
                self.office().hit_cloth(i, Hit::Crowbar);
                (0..12).for_each(|_| self.session().play(TICK, Controls::default()));
            }
            let there = self.office().cloths.all[i].at;
            self.look(there.add(head));
            self.session().hud = Hud::default();
            self.save(&format!("65-{name}"))
        };
        let is = |state| Cloth { state, ..Cloth::default() };
        // No Mostruário, a câmera vê os dois de lado.
        let (me, near, far) = (v3(47.5, 0.0, -20.0), v3(47.5, 0.0, -22.4), v3(47.5, 0.0, -26.0));
        shot("no-corredor", 0, v3(7.9, 0.0, -29.2), CLOTHS[0].at, is(ClothState::Awake), 0.05, 0);
        for (i, seconds) in [0.8, 1.6, 2.3].into_iter().enumerate() {
            shot(&format!("levantando-{i}"), 0, me, near, is(ClothState::Rising), seconds, 0)
        }
        let after = Cloth { is_after: true, ..is(ClothState::Awake) };
        for (i, seconds) in [0.5, 0.9, 1.3, 1.7].into_iter().enumerate() {
            shot(&format!("andando-{i}"), 0, me, far, after.clone(), seconds, 0)
        }
        for (i, time) in [0.3, 0.85, 0.95, 1.1, 1.4].into_iter().enumerate() {
            let close = me.add(v3(0.0, 0.0, -1.1));
            shot(&format!("golpe-{i}"), 0, me, close, Cloth { blow: Some(time - TICK), ..after.clone() }, TICK * 1.5, 0)
        }
        // De costas para a parede, a câmera sobe para cima de quem joga: a cabeça dela tem de caber.
        for (i, far) in [1.1, 2.0].into_iter().enumerate() {
            let wall = v3(6.4, 0.0, -29.0);
            let close = wall.add(v3(far, 0.0, 0.0));
            shot(&format!("encurralado-{i}"), 0, wall, close, Cloth { blow: Some(0.5), ..after.clone() }, TICK * 1.5, 0)
        }
        // Sem ninguém por perto, a câmera de costas para a parede é a de sempre.
        shot("parede-sem-ameaca", 0, v3(6.4, 0.0, -29.0), v3(8.4, 0.0, -29.0), is(ClothState::Away), 0.05, 0);
        shot("ferida", 0, me, near, after.clone(), 0.05, 1);
        shot("murchando", 0, me, near, after.clone(), 0.05, 3);
        shot("murcha", 0, me, near, Cloth { hits: 2, time: 9.0, ..is(ClothState::Fallen) }, 0.05, 0);
        for (i, me) in [(1, v3(47.5, 0.0, -21.5)), (2, v3(50.5, 0.0, -20.5)), (3, v3(68.0, 0.0, -26.5))] {
            let still = Cloth { yaw: radians(CLOTHS[i].yaw), ..is(ClothState::Still) };
            shot(&format!("manequim-{i}"), i, me, CLOTHS[i].at, still, 0.05, 0)
        }
        let waking = Cloth { waking: 1.0, ..is(ClothState::Awake) };
        shot("acordando", 1, v3(47.5, 0.0, -23.5), CLOTHS[1].at, waking, 0.05, 0);
        shot("arquivo-morto", 4, v3(41.0, 0.0, -73.5), CLOTHS[4].at, after.clone(), 0.05, 0);
        for i in [6, 7] {
            shot(&format!("data-center-{i}"), i, CLOTHS[i].at.add(v3(-2.5, 0.0, 1.6)), CLOTHS[i].at, after.clone(), 1.2, 0)
        }
    }

    /// Os lugares novos da partida: a escada, o servidor velho, os papéis e o computador.
    fn night(&mut self) {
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
            o.latch_again((Lock::Stuck, 2))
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
    fn night_with_him(&mut self) {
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
        for tugs in 0..TUGS {
            let set: Set = &mut |o| {
                o.finish_job(Job::Power);
                o.latch_again((Lock::Stuck, tugs));
                o.acting.now = Some(Doing { act: Act::Tug, target: Target::Reader, done: 0.6 });
            };
            shot(&format!("06-tranco-{}", tugs + 1), stand, EXIT.point(v3(0.0, 1.2, 0.0)), true, None, set)
        }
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

    /// As duas telas do fim, em alguns momentos de cada uma. A do ato vem depois da descida.
    fn endings(&mut self) {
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

    /// A planta de papel: caída no corredor, em branco, com o que se descobre e cada ala.
    fn plan(&mut self) {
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

    fn each_wing(&mut self, name: &str) {
        self.session().hud = Hud::default();
        for wing in WINGS {
            self.office().player.paper = PaperMap::held(wing);
            self.save(&format!("{name}-{}", format!("{wing:?}").to_lowercase()));
        }
        self.office().player.paper = PaperMap::default();
    }

    /// Aponta o mouse para um lugar da tela do celular, sem clicar.
    fn point_at_phone(&mut self, spot: Area) {
        let margin = Frame::of_window().middle();
        let corner = phone_corner_in_block(margin);
        let at = (corner.0 + (spot.x + spot.width * 0.6) * PHONE_ZOOM, corner.1 + (spot.z + spot.depth * 0.6) * PHONE_ZOOM);
        self.office().touch_phone(PhoneTouch { at, moved: true, click: false, margin });
    }

    /// O celular: a tela inicial, cada aplicativo, o que o teclado e o mouse escolhem e a mensagem que chega com
    /// ele na mão. E o painel com o que se anotou ao lado.
    fn phone(&mut self) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        self.session().hud = Hud::default();
        let held = |page| Handset { page, ..Handset::held(1.0) };
        self.office().player.handset = held(PhonePage::Home);
        self.save("c-inicio");
        self.office().player.handset.choice = 2;
        self.save("c-inicio-teclado-na-lanterna");
        self.office().player.handset = held(PhonePage::Home);
        self.point_at_phone(app_area(1, false));
        self.save("c-inicio-mouse-nas-mensagens");
        for (page, name) in [(PhonePage::Messages, "mensagens"), (PhonePage::Objectives, "fazer"), (PhonePage::Lamp, "lanterna")]
        {
            self.office().player.handset = held(page);
            self.save(&format!("c-{name}-vazia"));
        }
        self.office().player.handset = Handset { relight: true, ..held(PhonePage::Lamp) };
        self.save("c-lanterna-acesa");
        // Com a noite andada: outro passo, e mensagens velhas e novas.
        self.office().finish_job(Job::Network);
        self.pass_cues();
        self.session().hud = Hud::default();
        self.office().player.handset = held(PhonePage::Objectives);
        self.save("c-fazer-depois-da-rede");
        // As mensagens da noite, postas direto na lista: duas já vistas e uma que acabou de chegar.
        for (sender, text, minute) in
            [
                (name_of(FROM_THE_SYSTEM), line_of(FROM_THE_SYSTEM, 0), 0.0),
                (name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0), 1.0),
            ]
        {
            self.office().speech.read.push((sender.to_string(), text.to_string()));
            self.office().speech.read_at.push(60.0 * minute);
        }
        self.office().speech.see();
        self.office().speech.read.push((name_of(FROM_THE_TASK).to_string(), line_of(FROM_THE_TASK, 0).to_string()));
        self.office().speech.read_at.push(60.0 * 39.0);
        self.office().elapsed = 60.0 * 39.0;
        self.office().player.handset = Handset { choice: 1, ..held(PhonePage::Home) };
        self.save("c-inicio-com-mensagem-nova");
        self.office().player.handset = Handset { new_from: 2, ..held(PhonePage::Messages) };
        self.save("c-mensagens");
        self.office().player.handset.scroll = 1;
        self.save("c-mensagens-1");
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        // Diante de cada painel, com os papéis lidos: o que se anotou vai ao lado dele.
        for job in JOBS {
            let name = ["disjuntores", "cabos", "terminal", "teclado", "computador"][job.index()];
            self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
            let front = Errand::Task(job).stand(self.office());
            let aim = Errand::Task(job).aim(self.office());
            self.pose(front, aim, true);
            self.office().without_villain();
            for clue in CLUES {
                self.office().puzzles.read_clue(clue);
            }
            self.session().hud = Hud::default();
            self.office().open_panel(job);
            self.wait(2);
            for _ in 0..3 {
                if let Some(press) = self.office().known_press() {
                    self.office().press_panel(job, press);
                }
            }
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("c-painel-com-pista-{name}"));
        }
        self.office().player.handset = Handset::default();
        self.office().pack = Pack { is_open: true, ..Pack::default() };
        for find in FINDS {
            self.office().pockets.take(find);
        }
        self.save("c-trancas-bolsos");
        self.office().pack = Pack::default();
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        // A mensagem chega com ele na mão, junto de um aviso e de uma legenda.
        self.office().player.handset = Handset::held(1.0);
        self.office().post(Mail::new(name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0), About::Anything));
        self.wait(2);
        self.pass_cues();
        self.session().hud.take(&Cue::Notice("Trancada.".to_string()), 5.0);
        self.save("c-chega-na-tela-inicial");
        self.office().player.handset.page = PhonePage::Messages;
        self.save("c-chega-nas-mensagens");
        self.office().player.handset = Handset::default();
        self.save("c-guardado-com-mensagem");
    }

    /// The four panels, the papers where they lie, one of them in close and the page of the phone.
    /// Diante de um painel aberto e já erguido, numa noite nova, com ou sem os papéis lidos.
    fn at_panel(&mut self, job: Job, knows: bool) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        let front = Errand::Task(job).stand(self.office());
        let aim = Errand::Task(job).aim(self.office());
        self.pose(front, aim, true);
        self.office().without_villain();
        for clue in CLUES.into_iter().filter(|_| knows) {
            self.office().puzzles.read_clue(clue);
        }
        if knows {
            self.office().looked.seen = [true; EVIDENCES.len()];
            self.office().jot(Jot::Seen(Evidence::Intercom));
            self.office().jot(Jot::Seen(Evidence::DoorSheet))
        }
        if self.office().lacks(job).is_some() {
            self.office().finish_job(Job::Power);
            self.office().pockets.take(Find::Card)
        }
        self.office().open_panel(job);
        self.wait(30);
    }

    fn known_touch(&mut self, job: Job) {
        if let Some(press) = self.office().known_press() {
            self.office().press_panel(job, press);
        }
    }

    fn panel_photo(&mut self, name: &str, moment: &str) {
        self.pass_cues();
        self.session().hud = Hud::default();
        self.save(&format!("90-painel-{name}-{moment}"));
    }

    fn puzzles(&mut self) {
        for (i, job) in JOBS.into_iter().enumerate() {
            let name = ["disjuntores", "cabos", "terminal", "teclado", "computador"][i];
            // Sem nenhum papel lido, como quem chega cedo.
            self.at_panel(job, false);
            self.panel_photo(name, "sem-pista");
            self.at_panel(job, true);
            self.panel_photo(name, "fechado");
            // No meio, com as setas.
            for _ in 0..[7, 9, 2, 2, 1][i] {
                self.known_touch(job);
                self.wait(6);
            }
            self.office().end_room_cut();
            self.wait(20);
            self.panel_photo(name, "teclado");
            // O mesmo com o mouse, que segura ou aperta alguma coisa.
            let (part, grip) = match job {
                Job::Power => (Part::Lever(self.office().puzzles.solutions.breakers[3] as usize), 9.0),
                Job::Network => (Part::Plug(2), 12.0),
                Job::Mail => (Part::Digit(5), 4.0),
                Job::Screen => (Part::Digit(8), 4.0),
            };
            let place = panel_parts(job).into_iter().find(|(of, _)| *of == part).map(|(_, a)| a).unwrap();
            let at = (place.x + place.width * 0.5, place.z + place.depth * 0.5 + grip);
            self.office().touch_panel(Touch { at, moved: true, click: job != Job::Power, ..Default::default() });
            if job == Job::Network {
                self.wait(4);
                self.office().touch_panel(Touch { at: (128.0, 108.0), moved: true, held: true, ..Default::default() });
                self.wait(30);
            } else {
                self.wait(1);
            }
            self.panel_photo(name, "mouse");
            // O erro, com o que ele acende.
            self.at_panel(job, true);
            let answer = self.office().puzzles.solutions;
            let wrong: Vec<Part> = match job {
                Job::Power => vec![Part::Lever(answer.breakers[5] as usize)],
                Job::Network => {
                    let port = |i: usize| Part::Port((answer.cables[i] as usize + 1) % CABLES);
                    (0..CABLES).flat_map(|i| [Part::Plug(i), port(i)]).collect()
                }
                Job::Mail => [[Part::Digit(9); CODE].as_slice(), &[Part::Enter]].concat(),
                Job::Screen => vec![Part::Digit(9); CODE],
            };
            for part in wrong {
                let place = panel_parts(job).into_iter().find(|(of, _)| *of == part).map(|(_, a)| a).unwrap();
                let at = (place.x + place.width * 0.5, place.z + place.depth * 0.6);
                self.office().touch_panel(Touch { at, moved: true, click: true, ..Default::default() });
                self.office().touch_panel(Touch { at, ..Default::default() });
                self.wait(3);
            }
            self.panel_photo(name, "erro");
            // Cada alavanca e a sala que ela acende.
            if job == Job::Power {
                self.at_panel(job, true);
                for lever in self.office().puzzles.solutions.breakers {
                    self.office().puzzles.cursor = usize::from(lever);
                    self.office().press_panel(job, Press::Use);
                    self.wait(28);
                    let room = self.office().puzzles.solutions.lever_rooms[usize::from(lever)];
                    self.panel_photo(name, &format!("sala-{}", room + 1))
                }
            }
            // E o acerto, que fica um instante à vista.
            self.at_panel(job, true);
            for _ in 0..200 {
                if self.office().panel.is_none() {
                    break;
                }
                self.known_touch(job);
                self.wait(3);
            }
            self.office().end_room_cut();
            self.wait(12);
            self.panel_photo(name, "acerto");
        }
        for clue in CLUES {
            let name = format!("{clue:?}").to_lowercase();
            self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
            let front = Errand::Read(clue).stand(self.office());
            let at = self.office().clue_place(clue).at;
            self.pose(front, at, true);
            self.office().without_villain();
            self.wait(20);
            self.look(at);
            self.session().hud = Hud::default();
            self.save(&format!("91-lugar-{name}"));
            self.session().hud = Hud::default();
            self.office().read_clue(clue);
            // O tempo de ele começar a comentar.
            self.wait(60);
            self.pass_cues();
            self.save(&format!("92-papel-{name}"));
        }
    }

    /// O celular, o exame e um papel abertos em salas de lentes diferentes, em pé e agachado: nada pode sair do quadro.
    fn close_rooms(&mut self) {
        let rooms: [(&str, Vec3, Vec3); 6] = [
            ("servidores", v3(-9.9, 0.0, -45.33), v3(-11.8, 1.4, -45.1)),
            ("ti", v3(-20.0, 0.0, -24.0), v3(-25.0, 1.4, -26.0)),
            ("rh", v3(11.5, 0.0, -20.0), v3(14.0, 1.4, -19.0)),
            ("banheiro", v3(12.0, 0.0, -11.0), v3(15.0, 1.4, -9.0)),
            ("mesas", v3(-3.0, 0.0, -22.0), v3(-7.0, 1.4, -20.0)),
            ("corredor", v3(7.4, 0.0, -30.0), v3(7.4, 1.4, -40.0)),
        ];
        for (name, at, to) in rooms {
            for (posture, crouch) in [("em-pe", false), ("agachado", true)] {
                self.pose(at, to, false);
                self.office().without_villain();
                for _ in 0..40 {
                    self.office().tick(TICK, Controls { crouch, ..Controls::default() })
                }
                self.session().hud = Hud::default();
                self.office().player.handset = Handset::held(1.0);
                self.save(&format!("quadro-celular-{name}-{posture}"));
                self.office().player.handset = Handset::default();
            }
            self.office().stow(Carried { thing: Thing::Mug });
            self.office().tick(TICK, Controls { pack_pressed: true, ..Controls::default() });
            self.wait(2);
            self.office().examine(Kept::Carried(Thing::Mug), false);
            self.wait(2);
            self.session().hud = Hud::default();
            self.save(&format!("quadro-exame-{name}"));
            self.office().pack = Pack::default();
            self.office().read_clue(Clue::Email);
            self.session().hud = Hud::default();
            self.save(&format!("quadro-papel-{name}"));
            self.office().close_panel()
        }
    }

    /// O inventário e o exame de um item: as fileiras, a ficha, o cursor do mouse e os dois lados do que tem verso.
    fn inventory(&mut self) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        self.wait(20);
        for thing in [Thing::Mug, Thing::Fuse, Thing::Stapler] {
            self.office().stow(Carried { thing });
        }
        for find in [Find::StorageKey, Find::ServiceKey, Find::Card] {
            self.office().pockets.take(find)
        }
        let read = [
            Clue::Email,
            Clue::Card,
            Clue::Roster,
            Clue::Receipt,
            Clue::Tag,
            Clue::Planner,
            Clue::Badge,
        ];
        for clue in read {
            self.office().read_clue(clue);
            self.office().close_panel()
        }
        self.wait(4);
        let open = Controls { pack_pressed: true, ..Controls::default() };
        self.office().tick(TICK, open);
        let mut shot = |shots: &mut Self, name: &str| {
            shots.wait(2);
            shots.session().hud = Hud::default();
            shots.save(&format!("inv-{name}"))
        };
        shot(self, "01-mochila");
        for slot in [1, 2] {
            self.office().pack.cursor = slot;
            shot(self, &format!("01-mochila-vaga-{}", slot + 1))
        }
        // O aviso, quem fala e a mensagem têm lugar embaixo das fileiras.
        self.office().pack.cursor = 0;
        self.wait(2);
        self.session().hud = Hud::default();
        self.session().hud.take(&Cue::Notice("O que você ler pelo andar fica guardado na mochila [B].".to_string()), 5.0);
        self.save("inv-01-mochila-com-aviso");
        (self.office().pack.row, self.office().pack.column) = (Tier::Pockets, 1);
        shot(self, "02-ficha-da-chave");
        (self.office().pack.row, self.office().pack.column) = (Tier::Papers, 1);
        shot(self, "03-ficha-do-cartao");
        // O mouse: a luva dos painéis, e a vaga debaixo dela realçada sem ser a escolhida.
        let cell = cell_area(Tier::Papers, 7);
        let over = PackTouch { at: (cell.x + 12.0, cell.z + 12.0), moved: true, ..PackTouch::default() };
        self.office().touch_pack(over);
        shot(self, "04-cursor-do-mouse");
        let key = card_key_area(CardKey::Examine);
        self.office().touch_pack(PackTouch { at: (key.x + 40.0, key.z + 7.0), moved: true, ..PackTouch::default() });
        shot(self, "05-botao-realcado");
        // A chave do depósito: de frente, de perfil, o verso com a fita, e o verso de perto.
        self.office().pack.pointer = None;
        let both_sides = |shots: &mut Self, item: Kept, name: &str, shot: &mut dyn FnMut(&mut Self, &str)| {
            shots.office().examine(item, false);
            shot(shots, &format!("{name}-frente"));
            if let Some(exam) = &mut shots.office().pack.exam {
                exam.flip()
            }
            shot(shots, &format!("{name}-verso"))
        };
        both_sides(self, Kept::Pocket(Find::StorageKey), "10-chave", &mut shot);
        if let Some(exam) = &mut self.office().pack.exam {
            exam.zoom_by(4);
            exam.turn(-4, 3)
        }
        shot(self, "10-chave-verso-perto");
        if let Some(exam) = &mut self.office().pack.exam {
            (exam.yaw, exam.pitch, exam.zoom) = (60, 20, 0)
        }
        shot(self, "10-chave-girada");
        // Os papéis, cada um no formato dele.
        for (clue, name) in [
            (Clue::Card, "20-cartao"),
            (Clue::Receipt, "21-recibo"),
            (Clue::Badge, "22-cracha"),
            (Clue::Email, "23-email"),
            (Clue::WorkOrder, "26-ordem"),
        ] {
            both_sides(self, Kept::Paper(clue), name, &mut shot)
        }
        // A meio caminho de virar, com o mouse arrastando, e de perto.
        self.office().examine(Kept::Paper(Clue::Receipt), false);
        let from = (160.0, 90.0);
        self.office().touch_pack(PackTouch { at: from, moved: true, click: true, held: true, ..PackTouch::default() });
        self.wait(1);
        let dragged = (96.0, -30.0);
        self.office().touch_pack(PackTouch { at: (from.0 + 32.0, from.1 - 10.0), moved: true, held: true, dragged, ..PackTouch::default() });
        shot(self, "30-recibo-arrastado");
        self.office().examine(Kept::Paper(Clue::Card), false);
        if let Some(exam) = &mut self.office().pack.exam {
            exam.flip();
            exam.zoom_by(3);
        }
        let leave = EXAM_LEAVE;
        self.office().touch_pack(PackTouch { at: (leave.x + 10.0, leave.z + 6.0), moved: true, ..PackTouch::default() });
        shot(self, "31-cartao-verso-perto");
        self.office().pack.pointer = None;
        // O aviso e a fala passam no alto; a legenda do item fica no pé.
        self.office().examine(Kept::Paper(Clue::Email), false);
        self.wait(2);
        self.session().hud = Hud::default();
        let line = Cue::Line { who: Speaker::Player, text: "Isso não vai subir sozinho.".to_string(), seconds: 5.0, subtitle: true };
        self.session().hud.take(&line, 5.0);
        self.session().hud.take(&Cue::Notice("O que você ler pelo andar fica guardado na mochila [B].".to_string()), 5.0);
        self.save("inv-32-email-com-fala-e-aviso");
        // As coisas da mochila e dos bolsos, com o modelo delas.
        let things = THINGS.map(Kept::Carried);
        for (i, item) in things.into_iter().chain([Kept::Pocket(Find::Card)]).enumerate() {
            self.office().examine(item, false);
            shot(self, &format!("4{i}-coisa"))
        }
        both_sides(self, Kept::Pocket(Find::Card), "50-segunda-via", &mut shot);
        // Os outros papéis, de frente e de costas.
        for clue in [
            Clue::Roster,
            Clue::Tag,
            Clue::Planner,
            Clue::WorkOrder,
            Clue::Minutes,
            Clue::Legend,
        ] {
            let name = format!("6-{clue:?}").to_lowercase();
            both_sides(self, Kept::Paper(clue), &name, &mut shot)
        }
        self.office().pack = Pack::default()
    }

    /// O celular com quem joga escondido num armário, agachado e andando: o mouse sobre o botão do canto.
    fn phone_away(&mut self) {
        let held = Handset { page: PhonePage::Objectives, ..Handset::held(1.0) };
        self.pose(v3(-27.1, 0.0, -25.9), v3(-27.1, 1.5, -20.0), false);
        self.office().without_villain();
        let here = self.office().player.at;
        let near = |a: &Hideout, b: &Hideout| a.place.entrance.distance(here).total_cmp(&b.place.entrance.distance(here));
        let i = self.office().hideouts.iter().enumerate().min_by(|a, b| near(a.1, b.1)).map_or(0, |(i, _)| i);
        self.office().enter_hiding(i);
        self.wait(30);
        self.session().hud = Hud::default();
        self.office().player.handset = held;
        self.point_at_phone(PHONE_DOWN);
        self.save("c-escondido-seta");
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), false);
        self.office().without_villain();
        self.office().player.crouching = true;
        self.wait(30);
        self.session().hud = Hud::default();
        self.office().player.handset = held;
        self.point_at_phone(PHONE_DOWN);
        self.save("c-agachado-seta");
        self.office().player.handset = Handset::default()
    }

    /// Um quadro por foto (`DEPLOY_QUADROS=1`), para contar os que saem sem a figura: o item girando e de perto, o
    /// cursor andando no inventário e no celular. Só quando pedida pelo nome.
    fn flicker(&mut self) {
        if !self.wanted.iter().any(|part| part.contains("pisca")) {
            return;
        }
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        self.wait(20);
        self.office().stow(Carried { thing: Thing::Crowbar });
        self.office().pockets.take(Find::StorageKey);
        for clue in [Clue::Email, Clue::Card, Clue::Receipt] {
            self.office().read_clue(clue);
            self.office().close_panel()
        }
        self.session().hud = Hud::default();
        self.office().tick(TICK, Controls { pack_pressed: true, ..Controls::default() });
        self.office().examine(Kept::Pocket(Find::StorageKey), false);
        for _ in 0..4 {
            self.save("pisca-0-aquece")
        }
        // O mouse arrasta o item: oito pontos do bloco por quadro.
        let drag = |at: (f32, f32), click: bool| {
            let dragged = if click { (0.0, 0.0) } else { (15.0, 0.0) };
            PackTouch { at, moved: true, click, held: true, dragged, ..PackTouch::default() }
        };
        self.office().touch_pack(drag((60.0, 90.0), true));
        self.wait(1);
        for i in 0..40 {
            self.office().touch_pack(drag((60.0 + 5.0 * (i + 1) as f32, 90.0), false));
            self.wait(1);
            self.save(&format!("pisca-1-giro-{i:02}"))
        }
        for i in 0..12 {
            let wheel = if i < 6 { 1 } else { -1 };
            self.office().touch_pack(PackTouch { at: (160.0, 90.0), wheel, ..PackTouch::default() });
            self.wait(1);
            self.save(&format!("pisca-2-zoom-{i:02}"))
        }
        // O cursor passando pelas vagas e pelos botões do inventário.
        self.office().pack.exam = None;
        self.save("pisca-0-aquece");
        for i in 0..40 {
            let at = (10.0 + 7.5 * i as f32, 30.0 + 3.2 * i as f32);
            self.office().touch_pack(PackTouch { at, moved: true, ..PackTouch::default() });
            self.wait(1);
            self.save(&format!("pisca-3-mochila-{i:02}"))
        }
        self.office().pack = Pack::default();
        // E pela tela do celular, de canto a canto, em cada aplicativo.
        let margin = Frame::of_window().middle();
        let corner = phone_corner_in_block(margin);
        for (n, page) in [PhonePage::Home, PhonePage::Objectives, PhonePage::Lamp].into_iter().enumerate() {
            self.office().player.handset = Handset { page, ..Handset::held(1.0) };
            self.save("pisca-0-aquece");
            for i in 0..30 {
                let part = i as f32 / 29.0;
                let at = (corner.0 + PHONE_SCREEN.0 * PHONE_ZOOM * part, corner.1 + PHONE_SCREEN.1 * PHONE_ZOOM * (1.0 - part));
                self.office().touch_phone(PhoneTouch { at, moved: true, click: false, margin });
                self.wait(1);
                self.save(&format!("pisca-4-celular-{n}-{i:02}"))
            }
        }
        self.office().player.handset = Handset::default()
    }

    /// Achar os papéis: o que se vê de longe, o painel sem a pista, o que se procura no celular e na planta.
    fn search(&mut self) {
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

    /// The movements of the hands and of the body, picture by picture.
    fn movements(&mut self) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().visited[Z_MAIN_CORRIDOR] = true;
        self.session().hud = Hud::default();
        for (i, raise) in [0.2, 0.35, 0.5, 0.65, 0.8, 0.92].into_iter().enumerate() {
            self.office().player.battery.turn_off();
            self.office().player.handset = Handset::held(raise);
            self.save(&format!("82-celular-{i}"));
        }
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().player.handset = Handset { page: PhonePage::Messages, ..Handset::held(1.0) };
        self.save("89-notas");
        self.receive(name_of(FROM_THE_TASK), line_of(FROM_THE_TASK, 0));
        self.save("89-notas-e-mensagem");
        self.session().hud = Hud::default();
        self.office().player.handset = Handset::default();
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        for thing in THINGS {
            self.office().hold_only(thing);
            self.save(&format!("85-na-mao-{thing:?}").to_lowercase());
        }
        self.office().hold_only(Thing::Bandage);
        for (i, wrapping) in [2.4, 1.5, 0.6].into_iter().enumerate() {
            self.office().pack.wrapping = wrapping;
            self.save(&format!("86-enfaixa-{i}"));
        }
        let pack = &mut self.office().pack;
        *pack = Pack { is_open: true, cursor: 1, ..Pack::default() };
        for thing in [Thing::Crowbar, Thing::Gun, Thing::Bandage, Thing::Rounds] {
            self.office().stow(Carried { thing });
        }
        self.save("87-mochila");
        self.receive(name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0));
        self.session().hud.take(&Cue::Notice("Trancada.".to_string()), 5.0);
        self.save("87-mochila-com-mensagem");
        self.session().hud = Hud::default();
        self.office().pack = Pack { is_open: true, ..Pack::default() };
        self.office().stow(Carried { thing: Thing::Stapler });
        self.office().stow(Carried { thing: Thing::Mug });
        self.save("87-mochila-meio-vazia");
        self.office().pack = Pack::default();
        for (name, fused) in [("88-setor-antes", false), ("88-setor-com-fusivel", true)] {
            self.pose(v3(-13.5, 0.0, -9.0), v3(-13.5, 1.4, -29.0), false);
            self.session().hud = Hud::default();
            if fused {
                self.office().hold_only(Thing::Fuse);
                self.office().use_breaker(0);
                self.wait(30);
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        let desk = self.office().closed_hideouts + 4;
        for (name, i) in [("83-armario", nearest_hideout(self.office(), v3(13.4, 0.0, -14.6))), ("84-mesa", desk)] {
            let place = self.office().hideouts[i].place;
            let start = placed_yaw(place.at, place.yaw).transform_point3(v3(0.35, 0.0, 1.5));
            self.pose(start, place.at.add(v3(0.0, 1.0, 0.0)), true);
            self.session().hud = Hud::default();
            self.office().start_hiding(i);
            for part in 0..6 {
                self.save(&format!("{name}-entra-{part}"));
                self.wait(14);
            }
            self.wait(30);
            self.office().start_leaving(true);
            for part in 0..4 {
                self.wait(11);
                self.save(&format!("{name}-sai-{part}"));
            }
            self.wait(30);
        }
    }

    /// Every area of the floor, from a point every 12 m of it, to the four sides, with and without the
    /// flashlight. Only when asked for by name: `scripts/varredura-de-fundo.sh` looks in them for the
    /// background showing through.
    fn sweep(&mut self) {
        if !self.wanted.iter().any(|part| part.contains("varredura")) {
            return;
        }
        for (i, zone) in ZONES[Map::Office.zones()].iter().enumerate() {
            let a = zone.area;
            let count = (a.width.max(a.depth) / 12.0).ceil().max(1.0) as usize;
            for part in 0..count {
                let along = (part as f32 + 0.5) / count as f32;
                let (x, z) = if a.width >= a.depth { (along, 0.5) } else { (0.5, along) };
                for torch in [false, true] {
                    self.pose(v3(a.x + a.width * x, 0.0, a.z + a.depth * z), Vec3::ZERO, torch);
                    let at = self.office().player.at;
                    let stand = self.office().grid.nearest_point(at);
                    for (side, way) in
                        [v3(0.0, 0.0, -4.0), v3(4.0, 0.0, 0.0), v3(0.0, 0.0, 4.0), v3(-4.0, 0.0, 0.0)].into_iter().enumerate()
                    {
                        self.office().player.at = stand;
                        self.look(stand.add(way).add(v3(0.0, 1.6, 0.0)));
                        self.session().hud = Hud::default();
                        let state = if torch { "acesa" } else { "apagada" };
                        self.save(&format!("varredura-{i:02}-{part}-{side}-{state}"));
                    }
                }
            }
        }
    }

    /// Procura o que pisca: a cena parada, quadro depois de quadro, do lugar em que o dono viu e do meio de cada área.
    /// Só quando pedida (`cintila`), com `DEPLOY_QUADROS=1`. Falha se um pedaço da imagem pula mais do que `BLINK` e
    /// volta, e grava os dois quadros em que ele mais mudou.
    fn shimmer(&mut self) {
        const FRAMES: usize = 24;
        /// Os primeiros ainda trazem a cena anterior.
        const SETTLED: usize = 40;
        const BLINK: f32 = 5.0;
        if !self.wanted.iter().any(|part| part.contains("cintila")) {
            return;
        }
        // No fim do confronto, junto do pilar da arma (print de 27/12/2026 às 22:50).
        self.pose(v3(7.32, 0.0, -34.08), v3(7.32, 1.4, -40.0), false);
        let o = self.office();
        for job in JOBS {
            o.finish_job(job);
        }
        o.take_gun();
        o.summon(v3(7.68, 0.0, -64.21), 0.0);
        o.player.yaw = -753.0_f32.to_radians();
        self.wait(30);
        self.pass_cues();
        self.still_frames("cintila-print", SETTLED, FRAMES, BLINK);
        for (i, zone) in ZONES[Map::Office.zones()].iter().enumerate() {
            let a = zone.area;
            for (side, way) in
                [v3(0.0, 0.0, -4.0), v3(4.0, 0.0, 0.0), v3(0.0, 0.0, 4.0), v3(-4.0, 0.0, 0.0)].into_iter().enumerate()
            {
                self.pose(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5), Vec3::ZERO, true);
                let at = self.office().player.at;
                let stand = self.office().grid.nearest_point(at);
                self.office().player.at = stand;
                self.look(stand.add(way).add(v3(0.0, 1.6, 0.0)));
                self.still_frames(&format!("cintila-{i:02}-{side}"), SETTLED, FRAMES, BLINK)
            }
        }
    }

    fn still_frames(&mut self, name: &str, settled: usize, frames: usize, limit: f32) {
        if !self.wanted.iter().any(|part| name.contains(part.as_str())) {
            return;
        }
        self.session().hud = Hud::default();
        (0..settled).for_each(|_| self.game.draw());
        let mut before: Option<(Image, Vec<f32>)> = None;
        // De cada pedaço, o quanto já subiu e o quanto já desceu de um quadro para o outro. O que só vai para um lado é a
        // câmera que se acomoda; o que pisca vai e volta.
        let mut swings: Vec<(f32, f32)> = Vec::new();
        let (mut worst, mut worst_at) = (0.0, (0, 0));
        for _ in 0..frames {
            self.game.draw();
            let Some(image) = Image::from_render(self.game.renderer.screen) else {
                self.all_saved = false;
                return;
            };
            let blocks = block_lights(&image);
            swings.resize(blocks.len(), (0.0, 0.0));
            if let Some((last, known)) = &before {
                for (place, swing) in swings.iter_mut().enumerate() {
                    let step = blocks[place] - known[place];
                    *swing = (swing.0.max(step), swing.1.max(-step));
                    let blink = swing.0.min(swing.1);
                    if blink > worst {
                        let columns = image.width() / BLOCK;
                        (worst, worst_at) = (blink, (place % columns * BLOCK, place / columns * BLOCK));
                        if blink > limit {
                            last.save(&self.folder.join(format!("{name}-antes.png")));
                            image.save(&self.folder.join(format!("{name}-depois.png")));
                        }
                    }
                }
            }
            before = Some((image, blocks))
        }
        let blinks = worst > limit;
        eprintln!("{name}: maior salto {worst:.1} em {worst_at:?}{}", if blinks { ", PISCA" } else { "" });
        self.all_saved &= !blinks
    }

    /// An urgent message, with the small phone already up.
    fn receive(&mut self, sender: &str, text: &str) {
        let message = Cue::Message { sender: sender.to_string(), text: text.to_string(), urgent: true };
        self.session().hud.take(&message, 5.0);
    }

    /// Puts on the screen what the simulation has just told.
    fn pass_cues(&mut self) {
        self.session().take_cues();
    }

    /// The two printers that save, the shoulder bag and the title with "Continuar".
    fn saving(&mut self) {
        let shots = [
            ("95-salvar-deposito", v3(11.0, 0.0, -28.2), SAVE_SPOTS[0]),
            ("95-salvar-despensa", v3(13.6, 0.0, -73.4), SAVE_SPOTS[1]),
        ];
        for (name, from, stand) in shots {
            for (suffix, torch) in [("", true), ("-sem-lanterna", false)] {
                self.pose(from, stand.point(v3(0.0, 0.7, 0.3)), torch);
                self.office().without_villain();
                self.session().hud = Hud::default();
                self.save(&format!("{name}{suffix}"));
            }
        }
        self.pose(SAVE_SPOTS[1].point(v3(0.9, 0.0, 1.3)), SAVE_SPOTS[1].point(v3(0.0, 0.8, 0.3)), false);
        self.office().without_villain();
        self.session().hud = Hud::default();
        self.save("95-salvar-perto");
        // As whoever comes in sees it.
        for (name, from, stand) in [
            ("95-salvar-porta-deposito", v3(9.55, 0.0, -29.0), SAVE_SPOTS[0]),
            ("95-salvar-porta-despensa", v3(9.6, 0.0, -72.0), SAVE_SPOTS[1]),
        ] {
            self.pose(from, stand.point(v3(0.0, 0.8, 0.3)), false);
            self.office().without_villain();
            self.session().hud = Hud::default();
            self.save(name);
        }
        // From the corridor: the wall over the doors and beside them.
        let storage = v3(DOORS[1].0, 1.9, DOORS[1].1);
        for (name, door) in [("99-porta-fora", false), ("99-porta-fora-aberta", true)] {
            self.pose(storage.add(v3(-2.6, -1.9, 1.2)), storage, true);
            self.office().without_villain();
            if door {
                self.office().swing_door(1, true);
                self.wait(90);
                self.look(storage);
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        for (name, torch) in [("97-bolsa", true), ("97-bolsa-sem-lanterna", false)] {
            self.pose(BAG_AT.add(v3(-1.3, -BAG_AT.y, -1.4)), BAG_AT, torch);
            self.office().without_villain();
            self.session().hud = Hud::default();
            self.save(name);
        }
        // Com a bolsa: seis vagas.
        let o = self.office();
        o.take_find(Find::Bag);
        for thing in [Thing::Crowbar, Thing::Bandage, Thing::Fuse, Thing::Stapler, Thing::Mug] {
            o.stow(Carried { thing });
        }
        o.pack.is_open = true;
        self.save("97-bolsa-seis-vagas");
        self.office().pack = Pack::default();
        self.session().saved = Some(Snapshot::default());
        self.session().show_title();
        self.save("98-titulo-continuar");
        self.session().saved = None;
    }

    /// The villain down the corridor, far enough to test that he still reads. Last, so that no other number moves.
    fn far_away(&mut self) {
        for (name, torch) in [("90-vilao-15m", true), ("90-vilao-15m-sem-lanterna", false)] {
            self.pose(v3(7.5, 0.0, -13.0), v3(7.5, 1.4, -28.0), torch);
            self.session().hud = Hud::default();
            let o = self.office();
            (o.arrived, o.villain.active) = (true, true);
            let at = v3(7.5, 0.0, -28.0);
            o.villain.pose = Pose { at, yaw: 0.0, stance: Stance::Walk, stride: 0.4, moving: true };
            self.game.renderer.settle(&mut self.game.session.office);
            self.save(name);
        }
    }

    /// O vilão de longe, no escuro, diante de uma porta, no meio dela, de perto, com o braço erguido, andando, correndo e ao
    /// lado de quem joga. `DEPLOY_GIRO` põe a câmera noutro ângulo.
    fn standing(&mut self) {
        // A corta-fogo do corredor principal e a que sai da recepção para o norte.
        let (hall, wide) = (FIRE_DOORS, 4);
        let [shut, way] = [hall, wide].map(|i| self.office().doors[i].spot.at);
        let (calm, chase, strike) = (Stance::Walk, Stance::Chase, Stance::Reach);
        // O passo de quem está parado.
        const STILL: f32 = 0.0;
        let (near, there) = (v3(0.2, 0.0, -36.5), v3(-4.0, 0.0, -36.5));
        // O nome, quem joga, o vilão, para onde ele olha em graus, a altura olhada, a lanterna, a porta aberta, a postura e
        // o passo.
        let mut stands = vec![
            ("m-corredor-8m", v3(6.8, 0.0, -15.0), v3(7.5, 0.0, -23.0), 175.0, 1.4, true, None, calm, STILL),
            ("m-escuro", shut.add(v3(-0.7, 0.0, 4.2)), shut.add(v3(0.1, 0.0, 0.9)), 175.0, 1.7, false, None, calm, STILL),
            ("m-escuro-6m", v3(6.8, 0.0, -17.0), v3(7.5, 0.0, -23.0), 175.0, 1.4, false, None, calm, STILL),
            ("m-escuro-8m", v3(6.8, 0.0, -15.0), v3(7.5, 0.0, -23.0), 175.0, 1.4, false, None, calm, STILL),
            // Os dois lado a lado, para a escala: a câmera vem de `DEPLOY_OLHO`.
            ("m-ao-lado", v3(-2.6, 0.0, -36.3), v3(-4.0, 0.0, -36.5), 205.0, 1.2, true, None, calm, STILL),
            ("m-diante-da-porta", shut.add(v3(-0.7, 0.0, 4.8)), shut.add(v3(0.1, 0.0, 0.9)), 165.0, 1.6, true, None, calm, STILL),
            ("m-na-porta", way.add(v3(1.0, 0.0, 4.2)), way.add(v3(0.0, 0.0, -0.1)), 180.0, 1.5, true, Some(wide), calm, 0.4),
            ("m-na-porta-lado", way.add(v3(3.0, 0.0, 2.8)), way.add(v3(0.0, 0.0, 0.3)), 180.0, 1.5, true, Some(wide), calm, 1.0),
            ("m-perto", v3(7.0, 0.0, -20.6), v3(7.5, 0.0, -22.4), 172.0, 1.75, true, None, calm, STILL),
            ("m-golpe", v3(7.0, 0.0, -20.0), v3(7.5, 0.0, -22.4), 172.0, 2.1, true, None, strike, STILL),
            ("m-golpe-5m", v3(6.8, 0.0, -17.4), v3(7.5, 0.0, -22.4), 175.0, 1.7, true, None, strike, STILL),
            ("m-parede-clara", v3(8.6, 0.0, -18.0), v3(6.6, 0.0, -21.6), 205.0, 1.4, true, None, calm, STILL),
            ("m-parede-escura", v3(6.4, 0.0, -18.0), v3(8.4, 0.0, -21.6), 155.0, 1.4, true, None, calm, STILL),
            ("m-escala", v3(-1.8, 0.0, -36.5), v3(-4.0, 0.0, -36.5), 270.0, 1.5, true, None, calm, STILL),
            ("m-lado", v3(-1.6, 0.0, -37.4), v3(-4.8, 0.0, -36.7), 222.0, 1.1, true, None, calm, STILL),
            ("m-de-frente", v3(-1.5, 0.0, -36.5), v3(-4.0, 0.0, -36.5), 270.0, 1.15, true, None, calm, STILL),
            ("m-no-chao", v3(-1.9, 0.0, -36.5), v3(-4.0, 0.0, -36.5), 270.0, 0.2, true, None, calm, STILL),
            ("m-porta-perto", way.add(v3(0.5, 0.0, 3.4)), way.add(v3(0.0, 0.0, -0.1)), 180.0, 1.4, true, Some(wide), calm, 0.4),
            ("m-andando-1", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -22.4), 172.0, 1.4, true, None, calm, 0.1),
            ("m-andando-2", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -22.0), 172.0, 1.4, true, None, calm, 0.6),
            ("m-andando-3", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -21.6), 172.0, 1.4, true, None, calm, 1.1),
            ("m-correndo", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -22.4), 172.0, 1.4, true, None, chase, 0.3),
            ("m-corpo-frente", near, there, 270.0, 2.0, true, None, calm, STILL),
            ("m-corpo-perfil", near, there, 180.0, 2.0, true, None, calm, STILL),
            ("m-corpo-costas", near, there, 90.0, 2.0, true, None, calm, STILL),
            ("m-corpo-escuro-frente", near, there, 270.0, 2.0, false, None, calm, STILL),
            ("m-corpo-escuro-perfil", near, there, 180.0, 2.0, false, None, calm, STILL),
            ("m-corpo-escuro-costas", near, there, 90.0, 2.0, false, None, calm, STILL),
            ("m-ao-lado", v3(-3.4, 0.0, -36.5), v3(-4.2, 0.0, -35.2), 250.0, 1.3, true, None, calm, STILL),
        ];
        // O corte da troca de corpo, a doze poses por segundo: com `DEPLOY_ETAPA=2 DEPLOY_POSE=crescendo`, o passo é o segundo.
        let cut: Vec<String> = (0..=36).map(|i| format!("m-troca-{i:02}")).collect();
        for (i, name) in cut.iter().enumerate() {
            stands.push((name.as_str(), near, there, 270.0, 2.0, true, None, calm, i as f32 / 12.0))
        }
        for (name, player, him, yaw, height, torch, open, stance, stride) in stands {
            self.pose(player, him.add(v3(0.0, height, 0.0)), torch);
            let o = self.office();
            o.without_villain();
            if let Some(i) = open.filter(|i| !o.doors[*i].is_open) {
                o.doors[i].locked = false;
                o.use_door(i);
            }
            self.wait(40);
            self.session().hud = Hud::default();
            let o = self.office();
            o.player.flicker = 1.0;
            o.villain.active = true;
            o.arrived = true;
            // A câmera que segue só vem se ele estiver perto.
            o.villain.at = him;
            o.villain.pose = Pose { at: him, yaw: radians(yaw), stance, stride, moving: stride > STILL };
            self.game.renderer.settle(&mut self.game.session.office);
            self.save(name);
        }
    }

    /// Os gestos do corpo, e quem se esconde atrás e embaixo dos móveis. Depois de tudo, pelo mesmo motivo.
    /// Cada sala fechada, e os corredores do andar de cima: em pé em dois lugares e escondido em cada tipo de esconderijo; e um de cada fora delas.
    fn rooms(&mut self) {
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

    /// O que o HUD ainda mostra e o que tomou o lugar do que ele contava.
    fn signals(&mut self) {
        let at = v3(7.4, 0.0, -20.0);
        self.pose(at, at.add(v3(0.0, 1.2, -6.0)), true);
        let o = self.office();
        o.without_villain();
        o.stow(Carried { thing: Thing::Crowbar });
        o.stow(Carried { thing: Thing::Bandage });
        self.wait(10);
        self.session().hud = Hud::default();
        self.save("y-trocou-de-item");
    }

    /// As ações que levam tempo: cada uma em três momentos e uma largada no meio.
    fn acts(&mut self) {
        type Setup = fn(&mut Office);
        let before = |stand: Stand, back: f32| stand.point(v3(0.0, 0.0, back));
        let door = |o: &Office, i: usize, side: f32| {
            let spot = o.doors[i].spot;
            placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, 0.95 * side))
        };
        let nothing: Setup = |_| {};
        let o = self.office();
        let (pantry, west) = (-o.doors[D_PANTRY].inside, o.doors[D_FIRE_WEST].inside);
        let places: [(&str, Target, Vec3, Setup); 12] = [
            ("cracha-escada-interna", Target::Door(D_WELL), door(o, D_WELL, -1.0), |o| {
                o.finish_job(Job::Power);
                o.pockets.take(Find::FirstBadge);
                (o.doors[D_WELL].locked, o.doors[D_WELL].tried) = (true, true)
            }),
            ("cracha", Target::Door(D_FIRE_SOUTH), door(o, D_FIRE_SOUTH, 1.0), |o| {
                o.pockets.take(Find::Card);
                (o.doors[D_FIRE_SOUTH].his_lock, o.doors[D_FIRE_SOUTH].tried) = (true, true)
            }),
            ("chave", Target::Door(D_PANTRY), door(o, D_PANTRY, pantry), |o| {
                o.pockets.take(Find::PantryKey);
            }),
            ("barra", Target::Door(D_FIRE_WEST), door(o, D_FIRE_WEST, west), nothing),
            ("alavanca", Target::Breaker(0), before(SECTORS[0].breaker, 0.8), nothing),
            ("alavanca-copa", Target::Breaker(6), before(SECTORS[6].breaker, 0.8), nothing),
            ("fusivel", Target::Breaker(2), before(SECTORS[2].breaker, 0.8), |o| o.hold_only(Thing::Fuse)),
            ("gaveta", Target::Stash(ST_DRAWER), before(STASHES[ST_DRAWER].stand, 0.9), nothing),
            ("pe-de-cabra", Target::Stash(ST_SERVERS), before(STASHES[ST_SERVERS].stand, 0.95), |o| o.hold_only(Thing::Crowbar)),
            ("pe-de-cabra-vigilancia", Target::Stash(ST_WATCH), before(STASHES[ST_WATCH].stand, 0.9), |o| o.hold_only(Thing::Crowbar)),
            ("imprimir", Target::SaveSpot(0), before(SAVE_SPOTS[0], 1.1), nothing),
            ("saida", Target::Reader, before(EXIT, 0.9), |o| {
                o.finish_job(Job::Power);
                o.pockets.take(Find::Card);
                o.exit.lock = Lock::Stuck
            }),
        ];
        for (name, target, at, set) in places {
            self.pose(at, at.add(v3(0.0, 1.4, -1.0)), true);
            let o = self.office();
            o.without_villain();
            o.stashes = Default::default();
            set(o);
            // Com móvel na frente, do lugar mais perto em que se fica de pé.
            o.player.at = o.grid.nearest_point(at);
            o.start_work(target);
            for (part, until) in [0.09, 0.42, 0.9].into_iter().enumerate() {
                for _ in 0..1200 {
                    if self.office().doing().is_some_and(|now| now.done >= until) || self.office().working.is_none() {
                        break;
                    }
                    self.wait(1)
                }
                self.session().hud = Hud::default();
                self.save(&format!("x-{name}-{part}"));
            }
        }
    }

    /// Os armários e as gavetas do cenário, fechados e abertos, e a tela sem os avisos de abrir e pegar.
    fn cupboards(&mut self) {
        let find = |o: &Office, case: Case, holds: Holds| {
            o.cupboards.iter().position(|c| c.case == case && c.holds == holds).expect("há um assim")
        };
        // De pé a `back` da frente e `side` para o lado.
        let stand = |shots: &mut Self, i: usize, back: f32, side: f32| {
            let c = shots.office().cupboards[i];
            let b = c.front();
            let aim = b.lo.add(b.hi).scale(0.5);
            let at = c.before(back).add(turn_y(v3(side, 0.0, 0.0), radians(c.stand.yaw)));
            let at = shots.office().grid.nearest_point(at);
            shots.pose(at, aim, true);
            let o = shots.office();
            o.without_villain();
            aim
        };
        let take = |shots: &mut Self, name: &str, aim: Vec3| {
            shots.look(aim);
            shots.wait(20);
            shots.session().hud = Hud::default();
            shots.save(name)
        };
        let o = self.office();
        let rooms: [(&str, Vec<usize>, f32, f32); 4] = [
            ("rh", (0..o.cupboards.len()).filter(|i| o.cupboards[*i].stand.at.x == HR_FILE.at.x).collect(), 1.3, 1.0),
            ("juridico", vec![find(o, Case::File, Holds::Nothing), find(o, Case::Doors, Holds::Sheets)], 1.3, -1.0),
            ("recepcao", vec![find(o, Case::Doors, Holds::Thing(Thing::Fuse))], 1.3, 1.0),
            (
                "mesas",
                vec![find(o, Case::Pedestal, Holds::Thing(Thing::Stapler))],
                1.1,
                0.9,
            ),
        ];
        for (name, open, back, side) in rooms {
            let aim = stand(self, open[0], back, side);
            take(self, &format!("z-arm-{name}-fechado"), aim);
            for i in open {
                self.office().finish_cupboard(i)
            }
            take(self, &format!("z-arm-{name}-aberto"), aim);
        }
        // Diante de cada um, com `E`: a mão vai ao puxador e o plano próximo entra. Com a lanterna e sem ela.
        let o = self.office();
        let near: [(&str, usize, bool); 6] = [
            ("gaveta-vazia", find(o, Case::Pedestal, Holds::Nothing), true),
            ("gaveta-com-folhas", find(o, Case::Pedestal, Holds::Sheets), true),
            ("gaveta-com-grampeador", find(o, Case::Pedestal, Holds::Thing(Thing::Stapler)), true),
            ("armario-com-fusivel", find(o, Case::Doors, Holds::Thing(Thing::Fuse)), true),
            ("no-escuro-com-pilhas-no-arquivo", find(o, Case::File, Holds::Batteries), false),
            ("no-escuro-com-pilhas", find(o, Case::Doors, Holds::Batteries), false),
        ];
        for (name, i, torch) in near {
            let aim = stand(self, i, 0.6, 0.0);
            if !torch {
                self.office().player.battery.toggle()
            }
            self.look(aim);
            self.office().tick(TICK, Controls { use_pressed: true, ..Controls::default() });
            // A mão a caminho do puxador, ainda no plano da sala.
            for _ in 0..600 {
                if self.office().reaching.is_none_or(|now| now.going() > 0.85) {
                    break;
                }
                self.wait(1)
            }
            if name == "gaveta-vazia" {
                self.session().hud = Hud::default();
                self.save("z-arm-mao-no-puxador")
            }
            self.wait(50);
            // Com algo à vista em cima da mesa, o primeiro toque foi dele.
            if !self.office().shuts[i].is_open {
                self.look(aim);
                self.office().tick(TICK, Controls { use_pressed: true, ..Controls::default() });
                self.wait(70)
            }
            self.session().hud = Hud::default();
            self.save(&format!("z-arm-{name}"));
            let o = self.office();
            eprintln!("z-arm-{name}: aberto = {}, regra \"{}\", tela \"{}\"", o.shuts[i].is_open, o.prompt(), o.shown_prompt());
            // Dois passos para trás: o plano da sala volta.
            if name == "gaveta-com-grampeador" {
                o.player.at = o.grid.nearest_point(o.cupboards[i].before(2.2));
                self.look(aim);
                self.wait(20);
                self.session().hud = Hud::default();
                self.save("z-arm-afastou")
            }
        }
        // A tela diante de uma porta, de uma gaveta e de uma coisa de pegar: nenhum aviso; trancada, sim.
        let d = self.office().doors[D_STORAGE].spot;
        let door = placed_yaw(d.at, d.yaw);
        let side = if zone_of(door.transform_point3(v3(0.0, 0.0, 1.0))) == Some(Z_STORAGE) { -1.0 } else { 1.0 };
        let at = door.transform_point3(v3(0.2, 0.0, 0.9 * side));
        self.pose(at, d.at.add(v3(0.0, 1.2, 0.0)), true);
        let o = self.office();
        o.without_villain();
        o.unlock_door(D_STORAGE);
        take(self, "z-arm-sem-aviso-porta", d.at.add(v3(0.0, 1.2, 0.0)));
        eprintln!("z-arm-sem-aviso-porta: regra \"{}\", tela \"{}\"", self.office().prompt(), self.office().shown_prompt());
        self.office().set_locks();
        self.office().tick(TICK, Controls { use_pressed: true, ..Controls::default() });
        take(self, "z-arm-aviso-trancada", d.at.add(v3(0.0, 1.2, 0.0)));
        eprintln!("z-arm-aviso-trancada: tela \"{}\"", self.office().shown_prompt());
        let i = find(self.office(), Case::Pedestal, Holds::Thing(Thing::Stapler));
        let aim = stand(self, i, 0.75, 0.0);
        take(self, "z-arm-sem-aviso-gaveta", aim);
        eprintln!("z-arm-sem-aviso-gaveta: regra \"{}\", tela \"{}\"", self.office().prompt(), self.office().shown_prompt());
        self.office().finish_cupboard(i);
        take(self, "z-arm-sem-aviso-pegar", aim);
        eprintln!("z-arm-sem-aviso-pegar: regra \"{}\", tela \"{}\"", self.office().prompt(), self.office().shown_prompt());
    }

    /// As caixas de primeiros socorros, fechada e já esvaziada, e um curativo solto.
    fn first_aid(&mut self) {
        for (i, stand) in AID_BOXES.into_iter().enumerate() {
            for (name, taken) in [("fechada", false), ("aberta", true)] {
                let at = stand.point(v3(0.25, 0.0, 0.95));
                self.pose(v3(at.x, 0.0, at.z), stand.at, true);
                let o = self.office();
                o.without_villain();
                o.aid = AidBoxes::restored([taken; 2]);
                self.session().hud = Hud::default();
                self.save(&format!("s-caixa-{i}-{name}"));
            }
        }
        let loose = self.office().loose.iter().find(|l| l.thing == Thing::Bandage).expect("há um").at;
        let at = self.office().grid.nearest_point(v3(loose.x, 0.0, loose.z + 1.0));
        self.pose(at, loose, true);
        self.office().without_villain();
        self.session().hud = Hud::default();
        self.save("s-curativo-solto");
    }

    fn gestures(&mut self) {
        let (at, look) = (v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5));
        for (name, torch, raise, wrapping, hurt) in [
            ("g-lanterna", true, 0.0, 0.0, false),
            ("g-ler-meio", false, 0.5, 0.0, false),
            ("g-ler", false, 1.0, 0.0, false),
            ("g-curativo-1", false, 0.0, 2.6, true),
            ("g-curativo-2", false, 0.0, 1.9, true),
            ("g-curativo-3", false, 0.0, 1.2, true),
            ("g-curativo-lanterna", true, 0.0, 1.5, true),
            ("g-ferido", false, 0.0, 0.0, true),
            ("g-ferido-lanterna", true, 0.0, 0.0, true),
        ] {
            self.pose(at, look, torch);
            self.session().hud = Hud::default();
            self.office().player.handset = if raise > 0.0 { Handset::held(raise) } else { Handset::default() };
            if wrapping > 0.0 {
                self.office().hold_only(Thing::Bandage);
                self.office().pack.wrapping = wrapping;
                // De lado para a câmera: o gesto é na frente do corpo.
                self.office().player.yaw += PI * 0.55;
            }
            if hurt {
                let life = &mut self.office().life;
                life.hurt(life.quarters - 1);
            }
            self.save(name);
        }
        self.pose(at, look, false);
        let life = &mut self.office().life;
        life.hurt(life.quarters - 1);
        for i in 0..4 {
            for _ in 0..9 {
                self.office().tick(TICK, Controls { ahead: 1.0, ..Controls::default() });
            }
            self.session().hud = Hud::default();
            self.save(&format!("g-manca-{i}"));
        }
        let low = |o: &Office, open: bool| {
            (0..o.hideouts.len()).find(|i| o.hideouts[*i].place.low && o.hideouts[*i].place.open == open)
        };
        for (name, open) in [("g-mesa-aberta", true), ("g-mesa-fechada", false)] {
            let Some(i) = low(self.office(), open) else { continue };
            let place = self.office().hideouts[i].place;
            let start = placed_yaw(place.at, place.yaw).transform_point3(v3(0.35, 0.0, 1.5));
            self.pose(start, place.at.add(v3(0.0, 1.0, 0.0)), true);
            self.session().hud = Hud::default();
            self.office().start_hiding(i);
            for part in 0..4 {
                self.wait(14);
                self.save(&format!("{name}-entra-{part}"));
            }
            self.wait(60);
            self.session().hud = Hud::default();
            self.save(&format!("{name}-dentro"));
            self.office().start_leaving(true);
            for part in 0..2 {
                self.wait(16);
                self.save(&format!("{name}-sai-{part}"));
            }
        }
        // A cabeça virada para um item no chão, de cada lado, e para o vilão.
        let at_head = v3(7.5, 0.0, -29.3);
        for (name, item, villain) in [
            ("g-olha-nada", None, None),
            ("g-olha-esquerda", Some(v3(-1.6, 0.9, -0.6)), None),
            ("g-olha-direita", Some(v3(1.6, 0.9, -0.6)), None),
            ("g-olha-vilao", None, Some(v3(-3.0, 0.0, -2.5))),
        ] {
            self.pose(at_head, at_head.add(v3(0.0, 1.4, -6.0)), true);
            self.session().hud = Hud::default();
            let o = self.office();
            o.loose.clear();
            o.pickups.truncate(1);
            o.pickups[0].spot.at = at_head.add(item.unwrap_or(v3(0.0, 0.0, 40.0)));
            if let Some(villain) = villain {
                (o.arrived, o.villain.active) = (true, true);
                o.villain.pose.at = at_head.add(villain);
            }
            eprintln!("{name}: {:?}", o.interest(None));
            self.save(name);
        }
        // Agachado no aberto: parado e no meio de um passo.
        let low = Controls { crouch: true, ..Controls::default() };
        for (name, ahead) in [("g-agachado", 0.0), ("g-agachado-andando", 1.0)] {
            self.pose(at, look, false);
            for i in 0..90 {
                self.office().tick(TICK, Controls { ahead: if i < 60 { 0.0 } else { ahead }, ..low });
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        // Atrás de um móvel: parado e agachado a mesa esconde, de pé não.
        for (name, height) in [("g-atras-mesa", DESK_HEIGHT), ("g-atras-balcao", 0.96), ("g-atras-divisoria", 1.25)] {
            let found = self
                .office()
                .solids
                .iter()
                .find(|s| (s.hi.y - height).abs() < 0.01 && s.lo.y < 0.1 && s.hi.x - s.lo.x > 1.2 && s.hi.z - s.lo.z < 2.0);
            let Some(solid) = found.copied() else {
                eprintln!("{name}: nenhum móvel com essa altura");
                continue;
            };
            let x = (solid.lo.x + solid.hi.x) * 0.5;
            let at = v3(x, 0.0, solid.hi.z + 0.45);
            for (suffix, crouching) in [("abaixo", true), ("acima", false)] {
                self.pose(at, v3(x, 1.2, solid.lo.z - 2.0), false);
                for _ in 0..60 {
                    self.office().tick(TICK, Controls { crouch: crouching, ..Controls::default() });
                }
                self.session().hud = Hud::default();
                self.save(&format!("{name}-{suffix}"));
            }
        }
    }

    /// Os alcances da mão: pegar de cada altura e de cada lado, e a porta. De cada um, o toque,
    /// o braço a caminho, a mão encostando, o quadro em que ela fecha, logo depois e a volta.
    fn reaches(&mut self) {
        // Um móvel dessa altura com lugar para ficar de pé ao lado: onde ficar e a beirada do tampo.
        let by = |o: &Office, low: f32, high: f32| {
            let solids = o.solids.iter().filter(|s| s.lo.y < 0.1 && s.hi.y > low && s.hi.y < high && s.hi.x - s.lo.x > 0.5);
            solids.copied().find_map(|s| {
                let middle = v3((s.lo.x + s.hi.x) * 0.5, 0.0, (s.lo.z + s.hi.z) * 0.5);
                let sides = [(v3(0.0, 0.0, 1.0), s.hi.z - middle.z), (v3(0.0, 0.0, -1.0), middle.z - s.lo.z)];
                sides.into_iter().find_map(|(out, half)| {
                    let stand = middle.add(out.scale(half + 0.42));
                    let top = middle.add(out.scale(half - 0.16)).add(v3(0.0, s.hi.y, 0.0));
                    let free = flat_distance(o.grid.nearest_point(stand), stand) < 0.05
                        && line_clear(&o.solids, stand.add(v3(0.0, s.hi.y + 0.2, 0.0)), top.add(v3(0.0, 0.2, 0.0)), BLOCKS_BODY);
                    free.then_some((stand, top))
                })
            })
        };
        let open = v3(-3.0, 0.0, -34.5);
        let o = self.office();
        let desk = by(o, DESK_HEIGHT - 0.02, DESK_HEIGHT + 0.02).unwrap_or((open, open.add(v3(-0.55, DESK_HEIGHT, 0.0))));
        let tall = by(o, 1.55, 1.95).unwrap_or((open, open.add(v3(-0.45, 1.75, 0.0))));
        // O nome, onde ficar, onde está a coisa, quanto o corpo está virado para o lado dela, lanterna, agachado.
        let takes: [(&str, Vec3, Vec3, f32, bool, bool); 9] = [
            ("h-chao", open, open.add(v3(-0.5, 0.0, 0.0)), 0.0, false, false),
            ("h-chao-lanterna", open, open.add(v3(-0.5, 0.0, 0.1)), 0.0, true, false),
            ("h-chao-agachado", open, open.add(v3(-0.5, 0.0, 0.0)), 0.0, false, true),
            ("h-mesa", desk.0, desk.1, 0.0, false, false),
            ("h-alto", tall.0, tall.1, 0.0, false, false),
            ("h-esquerda", desk.0, desk.1, 1.1, false, false),
            ("h-direita", desk.0, desk.1, -1.1, false, false),
            ("h-direita-lanterna", desk.0, desk.1, -1.1, true, false),
            ("h-atras", open, open.add(v3(-0.8, 0.0, 0.0)), 2.9, false, false),
        ];
        for (name, at, thing, turned, torch, crouch) in takes {
            self.pose(at, thing, torch);
            let o = self.office();
            o.without_villain();
            o.pickups.clear();
            o.loose = vec![LooseSpot { thing: Thing::Stapler, at: thing, yaw: 30.0, thrown: true }];
            (o.player.at, o.player.pitch) = (at, 0.0);
            o.player.yaw = yaw_of(v3(thing.x - at.x, 0.0, thing.z - at.z)) + turned;
            Shots::work_light(o);
            let c = Controls { crouch, ..Controls::default() };
            for _ in 0..if crouch { 40 } else { 2 } {
                o.tick(TICK, c)
            }
            eprintln!("{name}: alvo {:?}", o.near_target());
            o.tick(TICK, Controls { use_pressed: true, ..c });
            self.reach_frames(name, c)
        }
        // A porta: andando, correndo, de cada lado, fechando atrás de si e trancada.
        let o = self.office();
        let free = (0..o.doors.len())
            .find(|i| !o.doors[*i].locked && !o.doors[*i].spot.has_blinds && bolt_of(*i) == Bolt::Free && ROOM_DOORS.contains(i))
            .unwrap_or(0);
        // O nome, a porta, o lado, correndo, fechando, trancada, de lanterna.
        let doors: [(&str, usize, f32, bool, bool, bool, bool); 8] = [
            ("h-abrir-andando", free, 1.0, false, false, false, false),
            ("h-abrir-do-outro-lado", free, -1.0, false, false, false, false),
            ("h-abrir-lanterna", free, 1.0, false, false, false, true),
            ("h-abrir-correndo", free, 1.0, true, false, false, false),
            ("h-abrir-correndo-do-outro-lado", free, -1.0, true, false, false, false),
            ("h-fechar", free, 1.0, false, true, false, false),
            ("h-fechar-correndo", free, 1.0, true, true, false, false),
            ("h-trancada", D_PANTRY, 1.0, false, false, true, false),
        ];
        for (name, i, side, run, shut, locked, torch) in doors {
            self.pose(open, open.add(v3(-1.0, 1.4, 0.0)), torch);
            let o = self.office();
            o.without_villain();
            let spot = o.doors[i].spot;
            let side = if locked { -o.doors[i].inside } else { side };
            (o.doors[i].locked, o.doors[i].is_open, o.doors[i].angle) =
                (locked, shut, if shut { spot.open_degrees } else { 0.0 });
            o.solids[o.doors[i].solid].layer = if shut { 0 } else { ON_DOORS };
            // Fechando, ele acabou de passar: está do lado para onde a folha abre, de costas para o vão.
            let leaf = -spot.open_degrees.signum();
            let (z, x) = if shut { (0.5 * leaf, -0.2) } else { (if run { 1.5 } else { 1.05 } * side, 0.15) };
            o.player.at = placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z));
            let toward = v3(spot.at.x - o.player.at.x, 0.0, spot.at.z - o.player.at.z);
            o.player.yaw = yaw_of(if shut { toward.scale(-1.0) } else { toward });
            o.player.pitch = 0.0;
            Shots::work_light(o);
            let c = Controls { ahead: 1.0, run, ..Controls::default() };
            for _ in 0..if shut {
                1
            } else if run {
                16
            } else {
                8
            } {
                o.tick(TICK, c)
            }
            eprintln!("{name}: alvo {:?}, porta {i}", o.near_target());
            o.tick(TICK, Controls { use_pressed: true, ..c });
            self.reach_frames(name, c)
        }
    }

    /// Uma luz de trabalho por cima de quem joga, só para a foto: no escuro do jogo não se veria a mão encostar.
    fn work_light(o: &mut Office) {
        let at = o.player.at.add(v3(0.0, 2.5, 0.0));
        o.fixed_lights.push(Light { at, color: v3(1.0, 0.9, 0.75).scale(2.2), reach: 6.0, layers: L_OPEN | L_MOVING, decay: 1.0 })
    }

    /// Seis momentos do alcance que acabou de começar.
    fn reach_frames(&mut self, name: &str, c: Controls) {
        type Moment = fn(&Fetching) -> bool;
        let moments: [Moment; 6] = [
            |now| now.seconds > 0.0,
            |now| now.going() >= 0.5,
            |now| now.seconds + 1.5 * TICK >= now.grab,
            |now| now.has_grabbed(),
            |now| now.coming() >= 0.22,
            |now| now.coming() >= 0.5,
        ];
        for (part, is_time) in moments.into_iter().enumerate() {
            for _ in 0..240 {
                if self.office().reaching.is_none_or(|now| is_time(&now)) {
                    break;
                }
                self.office().tick(TICK, c)
            }
            self.session().hud = Hud::default();
            self.save(&format!("{name}-{part}"));
        }
    }

    fn menus(&mut self) {
        self.session().screen = Screen::Paused;
        self.save("30-pausa");
        self.session().in_options = true;
        self.save("31-opcoes");
        self.session().in_options = false;
    }
}

/// Plays in the place of a person for a while, and takes note of every picture.
pub struct Pilot {
    scene: Scenario,
    left: f32,
    bot: Bot,
    goal: usize,
    /// How long each picture took to be made, without the wait for the next.
    times: Vec<Duration>,
    round: MarketRound,
}

#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Title,
    Pause,
    /// Standing at the desk where the game begins.
    Still,
    /// Around the floor with the flashlight on and the villain after them.
    Chased,
    /// The same with the gun in the hand and all the blood there can be.
    Fight,
    /// De um andar ao outro, sem parar, com ele atrás.
    Stairs,
    /// Por todas as salas do mercado, sozinho, com a lanterna acesa.
    Market,
}

const CLIMB: [Vec3; 5] =
    [v3(18.9, 0.0, -13.9), v3(74.0, 0.0, -14.5), v3(40.0, 0.0, -14.5), v3(74.0, 0.0, -14.5), v3(12.0, 0.0, -14.0)];

fn begin_climb(s: &mut Session) {
    begin_round(s);
    s.office.player.at = v3(12.0, 0.0, -14.0);
    s.office.summon(v3(7.5, 0.0, -20.0), 0.0);
}

const ROUND: [Vec3; 4] = [v3(4.5, 0.0, -25.5), v3(7.4, 0.0, -28.5), v3(7.4, 0.0, -10.0), v3(4.8, 0.0, -11.5)];

/// The same to the north: the glass rooms, the canteen and the corridors.
const NORTH_ROUND: [Vec3; 5] =
    [v3(-13.5, 0.0, -58.0), v3(-13.8, 0.0, -66.0), v3(-13.8, 0.0, -58.0), v3(7.5, 0.0, -58.0), v3(3.0, 0.0, -71.0)];

/// O lado de cada pedaço em que a imagem é dividida para se achar o que pisca.
const BLOCK: usize = 32;

/// A luz média de cada pedaço da imagem, de 0 a 255.
fn block_lights(image: &Image) -> Vec<f32> {
    let (columns, rows) = (image.width() / BLOCK, image.height() / BLOCK);
    let mut sums = vec![0_u32; columns * rows];
    for (y, line) in image.pixels().chunks(image.width()).take(rows * BLOCK).enumerate() {
        for (x, [r, g, b, _]) in line.iter().take(columns * BLOCK).enumerate() {
            sums[y / BLOCK * columns + x / BLOCK] += u32::from(*r) + u32::from(*g) + u32::from(*b)
        }
    }
    sums.into_iter().map(|sum| sum as f32 / (3 * BLOCK * BLOCK) as f32).collect()
}

/// A new attempt with the flashlight on and the villain already on the floor.
fn begin_round(s: &mut Session) {
    s.start_attempt();
    s.office.player.battery.toggle();
    s.office.summon(v3(-9.0, 0.0, -21.8), 0.0);
}

fn begin_market(s: &mut Session) {
    s.start_attempt();
    s.office.player.battery.toggle()
}

fn begin_fight(s: &mut Session) {
    begin_round(s);
    let o = &mut s.office;
    o.take_gun();
    let near = o.player.at.add(v3(0.0, 1.2, 0.0));
    while o.arms.specks.len() < MAX_SPECKS {
        o.arms.streak = 0;
        o.shoot_him(near);
    }
}

impl Pilot {
    /// None when the time is over.
    pub fn input(&mut self, s: &mut Session, delta: f32) -> Option<Input> {
        self.left -= delta;
        if self.left <= 0.0 {
            return None;
        }
        if matches!(self.scene, Scenario::Chased | Scenario::Fight | Scenario::Stairs) {
            let round: &[Vec3] = if self.scene == Scenario::Stairs { &CLIMB } else { &ROUND };
            if s.screen != Screen::Playing {
                match self.scene {
                    Scenario::Fight => begin_fight(s),
                    Scenario::Stairs => begin_climb(s),
                    _ => begin_round(s),
                }
                self.goal = 0;
            }
            if Bot::is_at(&s.office, round[self.goal]) {
                self.goal = (self.goal + 1) % round.len();
            }
            let controls = self.bot.walk_to(&s.office, round[self.goal], false, delta);
            return Some(Input { controls, ..Input::default() });
        }
        if self.scene == Scenario::Market {
            if s.screen != Screen::Playing {
                begin_market(s)
            }
            // A medição é da imagem, e no escuro ela seria outra.
            s.office.player.battery.charge = s.office.player.tuning.battery_seconds;
            return Some(Input { controls: self.round.step(&s.office, delta), ..Input::default() });
        }
        Some(Input::default())
    }

    pub fn note(&mut self, took: Duration) {
        self.times.push(took);
    }
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

impl Game {
    /// False when one of them could not be saved.
    pub fn shots(&mut self, folder: &Path, wanted: &[String]) -> bool {
        let mut shots = Shots { game: self, folder, wanted, all_saved: true };
        if shots.office().map == Map::Market {
            shots.market();
            shots.pry_places();
            shots.market_steps();
            shots.change_of_place();
            return shots.all_saved;
        }
        shots.floor();
        shots.cameras();
        shots.walls();
        shots.villain();
        shots.poses();
        shots.lights();
        shots.tricks();
        shots.warnings();
        shots.arms();
        shots.cloths();
        shots.growth();
        shots.night();
        shots.night_with_him();
        shots.endings();
        shots.plan();
        shots.phone();
        shots.movements();
        shots.puzzles();
        shots.inventory();
        shots.close_rooms();
        shots.flicker();
        shots.phone_away();
        shots.search();
        shots.menus();
        shots.far_away();
        shots.gestures();
        shots.first_aid();
        shots.reaches();
        shots.rooms();
        shots.saving();
        shots.locks();
        shots.pry_places();
        shots.bandage_stacks();
        shots.badge_doors();
        shots.evidence();
        shots.finishing();
        shots.sweep();
        shots.shimmer();
        shots.acts();
        shots.signals();
        shots.cupboards();
        shots.strikes();
        shots.blows();
        shots.strips();
        shots.standing();
        shots.stairs();
        shots.first_act();
        shots.old_machine();
        shots.act_scenes();
        shots.descent();
        shots.all_saved
    }

    /// Plays a scene in the same loop as the real game. False when there is no such scene.
    pub fn measure(&mut self, name: &str, frame_limit: u32, seconds: f32) -> bool {
        let scene = match name {
            "titulo" => Scenario::Title,
            "pausa" => Scenario::Pause,
            "parado" => Scenario::Still,
            "celular" | "mochila" => Scenario::Still,
            "vilao" => Scenario::Chased,
            "confronto" => Scenario::Fight,
            "escada" => Scenario::Stairs,
            "mercado" if self.session.first == Map::Market => Scenario::Market,
            _ => {
                eprintln!("deploy: as cenas são titulo, pausa, parado, celular, mochila, vilao, confronto, escada e, com DEPLOY_ATO=2, mercado");
                return false;
            }
        };
        if frame_limit == 0 || !(seconds > 0.0 && seconds.is_finite()) {
            eprintln!("deploy: os quadros por segundo e a duração precisam ser maiores que zero");
            return false;
        }
        self.session.settings.frame_limit = frame_limit;
        match scene {
            Scenario::Title => {}
            Scenario::Pause | Scenario::Still => self.session.start_attempt(),
            Scenario::Chased => begin_round(&mut self.session),
            Scenario::Fight => begin_fight(&mut self.session),
            Scenario::Stairs => begin_climb(&mut self.session),
            Scenario::Market => {
                begin_market(&mut self.session);
                self.session.office.open_market()
            }
        }
        if scene == Scenario::Pause {
            self.session.go(Screen::Paused);
        }
        let o = &mut self.session.office;
        if name == "celular" {
            o.take_phone_out()
        }
        if name == "mochila" {
            o.pack.is_open = true;
            for thing in [Thing::Crowbar, Thing::Gun, Thing::Bandage, Thing::Rounds] {
                o.stow(Carried { thing });
            }
        }
        let mut pilot = Pilot { scene, left: seconds, bot: Bot::default(), round: MarketRound::default(), goal: 0, times: Vec::with_capacity(8192) };
        self.run(Some(&mut pilot));
        let mut times = pilot.times;
        times.sort();
        if times.is_empty() {
            eprintln!("0 quadros: a duração é curta demais para medir");
            return true;
        }
        let at = |part: f64| milliseconds(times[((times.len() - 1) as f64 * part) as usize]);
        eprintln!("{} quadros: mediana {:.1} ms, 99% {:.1} ms, pior {:.1} ms", times.len(), at(0.5), at(0.99), at(1.0));
        true
    }

    /// Walks through both halves of the floor with the simulation running, as fast as the machine can.
    pub fn bench(&mut self) {
        self.bench_round("mesas", &ROUND);
        self.bench_round("norte", &NORTH_ROUND)
    }

    fn bench_round(&mut self, name: &str, round: &[Vec3]) {
        begin_round(&mut self.session);
        if name == "norte" {
            self.session.office.player.at = round[round.len() - 1];
            self.session.office.summon(v3(-13.5, 0.0, -66.0), PI);
        }
        let mut bot = Bot::default();
        let mut slowest = Duration::ZERO;
        let mut thinking = Duration::ZERO;
        let (mut frames, mut meshes) = (0, 0);
        let began = Instant::now();
        for &goal in round {
            for _ in 0..1500 {
                let o = &mut self.session.office;
                if Bot::is_at(o, goal) || !o.running {
                    break;
                }
                let start = Instant::now();
                let controls = bot.walk_to(o, goal, false, TICK);
                o.tick(TICK, controls);
                thinking += start.elapsed();
                o.cues.clear();
                self.draw();
                self.present();
                slowest = slowest.max(start.elapsed());
                meshes += self.renderer.drawn;
                frames += 1;
            }
        }
        let seconds = began.elapsed().as_secs_f64();
        eprintln!(
            "{name}: {frames} quadros em {seconds:.2} s: média {:.1} FPS, pior quadro {:.1} ms, {} malhas por quadro, simulação {:.0} µs por passo",
            f64::from(frames) / seconds,
            milliseconds(slowest),
            meshes / frames.max(1) as usize,
            milliseconds(thinking) * 1000.0 / f64::from(frames.max(1))
        );
    }
}
