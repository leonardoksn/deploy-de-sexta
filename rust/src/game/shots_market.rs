//! O mercado, e o que é dos dois lugares (o pé de cabra e a troca de um para o outro).

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    pub(super) fn market(&mut self) {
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
    pub(super) fn market_steps(&mut self) {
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

    /// Cada sala do mercado e cada parada da ronda, sem lanterna e com ela.
    /// Cada lugar que o pé de cabra força, de perto e de longe, como quem chega sem ter tentado.
    pub(super) fn pry_places(&mut self) {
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

    /// Carrega uma noite salva no escritório e depois começa outra no mercado: tudo o que está montado troca duas vezes.
    pub(super) fn change_of_place(&mut self) {
        let office = Plan::of(Map::Office, self.session().plan.font.clone());
        self.session().saved = Some(Office::new(&office, 7).snapshot());
        self.session().load();
        self.look(v3(0.0, 1.2, -20.0));
        self.save("troca-1-escritorio");
        self.pose(MARKET_START, MARKET_START_LOOK, false);
        self.session().hud = Hud::default();
        self.save("troca-2-mercado")
    }
}
