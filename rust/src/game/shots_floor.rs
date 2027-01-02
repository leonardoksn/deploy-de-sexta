//! O andar do escritório: a volta por ele, os enquadramentos, as paredes, o acabamento e os menus.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    pub(super) fn floor(&mut self) {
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
        // The food machine of the kitchen, from where one would buy and from the side.
        for (name, from) in [("17-maquina-de-comida", v3(6.0, 0.0, -76.4)), ("17-maquina-de-comida-de-lado", v3(6.6, 0.0, -73.8))] {
            self.pose(from, v3(8.6, 1.0, -76.7), true);
            self.session().hud = Hud::default();
            self.save(name)
        }
        self.glass_doors()
    }

    /// The villain behind a door of glass, shut and open, and a box of ammunition from close.
    pub(super) fn glass_doors(&mut self) {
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

    /// Os planos encenados do Bevy (`bevy/src/planos.rs`): dois lugares de cada área.
    pub(super) fn cameras(&mut self) {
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

    /// De frente para cada parede de cada sala, encostado e a um passo: a luz não pode aparecer onde não chega.
    pub(super) fn walls(&mut self) {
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

    /// O acabamento: as vistas que o usuário reprovou, cada coisa presa à parede e cada porta aberta.
    pub(super) fn finishing(&mut self) {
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

    pub(super) fn menus(&mut self) {
        self.session().screen = Screen::Paused;
        self.save("30-pausa");
        self.session().in_options = true;
        self.save("31-opcoes");
        self.session().in_options = false;
    }
}
