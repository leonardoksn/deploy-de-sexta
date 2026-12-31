//! Portas, trancas e o que se abre, se pega ou se salva no andar.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    /// As trancas: cada porta antes e depois, o que se lê ao tentar, as coisas de arremessar, as gavetas, os armários, o crachá saindo e os atalhos.
    pub(super) fn locks(&mut self) {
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
    pub(super) fn badge_doors(&mut self) {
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

    /// The two printers that save, the shoulder bag and the title with "Continuar".
    pub(super) fn saving(&mut self) {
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

    /// As ações que levam tempo: cada uma em três momentos e uma largada no meio.
    pub(super) fn acts(&mut self) {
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
    pub(super) fn cupboards(&mut self) {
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
    pub(super) fn first_aid(&mut self) {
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
}
