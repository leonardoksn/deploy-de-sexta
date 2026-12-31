//! O ato 2 no celular: o passo de agora e o mapa do mercado. O mapa sai das mesmas tabelas que levantam as paredes
//! (`ZONES` e `MARKET_WAYS`); mudou o lugar, mudou o mapa. Como se pinta está em `gfx/phone.rs`.

use crate::prelude::*;

/// Onde o desenho cabe na tela do aparelho, e quantos pontos vale um metro.
pub const MAP_CORNER: (i32, i32) = (4, 40);
pub const MAP_SCALE: f32 = 1.5;

/// O que muda a figura do mapa, já em pontos da tela.
#[derive(Clone, PartialEq, Debug)]
pub struct MarketMap {
    /// Cada sala, e se já se entrou nela.
    pub rooms: Vec<((i32, i32, i32, i32), bool)>,
    /// A que está escolhida, na ordem de `rooms`.
    pub chosen: usize,
    pub gaps: Vec<(i32, i32, i32, i32)>,
    /// As portas que se tentou e continuam trancadas.
    pub locked: Vec<(i32, i32)>,
    pub save: Option<(i32, i32)>,
    pub me: (i32, i32),
}

fn dot(at: Vec3) -> (i32, i32) {
    (MAP_CORNER.0 + (at.x * MAP_SCALE).round() as i32, MAP_CORNER.1 + (at.z * MAP_SCALE).round() as i32)
}

fn touches(way: &Way, zone: usize) -> bool {
    let step = if way.vertical { v3(0.5, 0.0, 0.0) } else { v3(0.0, 0.0, 0.5) };
    [way.at.add(step), way.at.sub(step)].into_iter().any(|p| zone_of(p) == Some(zone))
}

/// As salas do mapa. Aquelas a que nada leva não aparecem.
pub fn mapped_zones() -> Vec<usize> {
    let leads = |zone: usize| MARKET_WAYS.iter().any(|w| w.asks != Asks::Never && touches(w, zone));
    Map::Market.zones().filter(|zone| *zone == Z_OFFICE_STAIRS || leads(*zone)).collect()
}

/// Como o nome se escreve no aparelho.
fn map_name(zone: usize) -> String {
    let name = ZONES[zone].name;
    if name.chars().count() <= 3 { name.to_string() } else { capital(&name.to_lowercase()) }
}

/// O que se anotou de uma porta que não cedeu.
pub(crate) fn lock_note(way: &Way) -> &'static str {
    if way.at == CONTROL_DOOR {
        return "Porta com corrente.";
    }
    match way.asks {
        Asks::PrepKey => "Trancada: Preparos.",
        Asks::ColdKey => "Trancada: Frio.",
        Asks::Rod => "Grade de haste.",
        Asks::LaneBoard => "Grade sem luz.",
        Asks::ColdBoard => "Porta sem luz.",
        Asks::Order | Asks::Release => "Leitor de crachá.",
        Asks::Badge => "Sem maçaneta por fora.",
        Asks::Authorize => "Portão preso.",
        _ if way.at == DOCK_GATE => "Portão preso.",
        _ => "Trancada à chave.",
    }
}

impl Office {
    /// As salas na ordem em que as setas passam: primeiro a de agora.
    fn map_order(&self) -> Vec<usize> {
        let mut all = mapped_zones();
        if let Some(i) = zone_of(self.player.at).and_then(|here| all.iter().position(|zone| *zone == here)) {
            all.rotate_left(i)
        }
        all
    }

    /// Uma entrada por sala: o nome, e o que se sabe dela.
    pub(crate) fn map_entries(&self) -> Vec<Entry> {
        let one = |(i, zone): (usize, usize)| {
            let mut told = Vec::new();
            if zone == Z_MONITORS && self.visited[zone] {
                told.push("Dá para salvar aqui.")
            }
            let doors = market_door_ways().zip(&self.doors);
            for (way, _) in doors.filter(|(way, door)| door.tried && door.locked && touches(way, zone)) {
                let note = lock_note(way);
                if !told.contains(&note) {
                    told.push(note)
                }
            }
            // Por último: só as duas primeiras linhas cabem na tela.
            if i == 0 {
                told.push("Estou aqui.")
            }
            Entry { heading: map_name(zone), text: told.join("\n"), ..Entry::default() }
        };
        self.map_order().into_iter().enumerate().map(one).collect()
    }

    pub fn market_map(&self) -> MarketMap {
        let zones = mapped_zones();
        let box_of = |a: Area| {
            let (from, to) = (dot(v3(a.x, 0.0, a.z)), dot(v3(a.x + a.width, 0.0, a.z + a.depth)));
            (from.0, from.1, to.0 - from.0 + 1, to.1 - from.1 + 1)
        };
        let order = self.map_order();
        let chosen = order.get(self.player.handset.scroll).or(order.last()).copied();
        let gap = |w: &Way| {
            let long = ((w.width * MAP_SCALE) as i32).max(2);
            let (x, y) = dot(w.at);
            if w.vertical { (x, y - long / 2, 1, long) } else { (x - long / 2, y, long, 1) }
        };
        let tried = market_door_ways().zip(&self.doors).filter(|(_, door)| door.tried && door.locked);
        MarketMap {
            rooms: zones.iter().map(|zone| (box_of(ZONES[*zone].area), self.visited[*zone])).collect(),
            chosen: chosen.and_then(|zone| zones.iter().position(|z| *z == zone)).unwrap_or(0),
            gaps: MARKET_WAYS.iter().filter(|w| w.asks != Asks::Never).map(gap).collect(),
            locked: tried.map(|(way, _)| dot(way.at)).collect(),
            save: self.visited[Z_MONITORS].then(|| dot(MARKET_SAVE_SPOT.at)),
            me: dot(self.player.at),
        }
    }

    /// O passo de agora, sem dizer mais do que os papéis e as portas já dizem.
    pub(crate) fn market_objective(&self) -> &'static str {
        let q = &self.quest;
        let has = |marco: MarketMarco| q.marcos.has(marco);
        if !has(MarketMarco::PrepKey) {
            return if has(MarketMarco::TimeCards) { "Achar o armário de quem não bateu a saída." } else { "Achar a chave Preparos." };
        }
        if !has(MarketMarco::Order) {
            return match () {
                () if q.printing > 0.0 => "Esperar a guia, no caixa central.",
                () if !has(MarketMarco::Lanes) => "Dar luz aos caixas, no quadro da cozinha do restaurante.",
                () if has(MarketMarco::FiscalKey) => "Registrar o pedido, no caixa central.",
                () if !has(MarketMarco::FiscalNote) && !has(MarketMarco::Rod) => "Pedir acesso à sala do rack, no caixa central.",
                () if !has(MarketMarco::Rod) => "Achar a haste das grades, na padaria.",
                () => "Buscar a chave do fiscal, no chaveiro.",
            };
        }
        if !has(MarketMarco::ColdKey) {
            return "Achar a chave Frio, no monitoramento.";
        }
        if !has(MarketMarco::ManagerKeys) {
            return "Achar o gerente. Não há registro de saída dele.";
        }
        if !has(MarketMarco::Badge) {
            return "Achar o crachá do gerente, na câmara de congelados.";
        }
        if !has(MarketMarco::Authorized) {
            return "Autorizar o pedido, na gerência.";
        }
        if !has(MarketMarco::Released) {
            return "Liberar o acesso, no recebimento.";
        }
        if !has(MarketMarco::SecondDrive) { "Ler o segundo pendrive, na sala do rack." } else { "Sair pelas docas." }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn market() -> Office {
        static PLAN: std::sync::OnceLock<Plan> = std::sync::OnceLock::new();
        let mut o = Office::new(PLAN.get_or_init(|| Plan::market(Font { glyphs: Vec::new() })), 3);
        o.begin();
        o
    }

    #[test]
    fn market_map_shows_every_room_one_can_reach_and_fits_the_screen() {
        let zones = mapped_zones();
        for hidden in ["LOTÉRICA", "ÓTICA", "COMERCIAL"] {
            assert!(!zones.iter().any(|zone| ZONES[*zone].name == hidden), "{hidden}")
        }
        let map = market().market_map();
        assert_eq!(map.rooms.len(), zones.len());
        for ((x, y, wide, tall), _) in &map.rooms {
            assert!(*x >= 2 && x + wide <= PHONE_SCREEN.0 as i32 - 2, "{x} {wide}");
            assert!(*y >= MAP_CORNER.1 && y + tall <= 152, "{y} {tall}")
        }
    }

    #[test]
    fn market_map_starts_where_one_is_and_keeps_the_door_that_did_not_open() {
        let mut o = market();
        let here = zone_of(o.player.at).expect("começa numa sala");
        assert_eq!(o.map_entries()[0].heading, map_name(here));
        assert!(o.market_map().locked.is_empty());
        let i = market_door(31.0, 17.0);
        o.player.at = v3(31.0, 0.0, 15.8);
        o.use_door(i);
        assert_eq!(o.market_map().locked.len(), 1);
        assert!(o.map_entries()[0].text.contains("Preparos"));
        o.take_market_find(MarketFind::PrepKey);
        o.use_door(i);
        assert!(o.market_map().locked.is_empty())
    }

    #[test]
    fn market_map_opens_with_its_key_and_only_there() {
        let press = || Controls { plan_pressed: true, ..Controls::default() };
        let mut o = market();
        o.tick(TICK, press());
        assert!(o.player.handset.is_out && o.player.handset.page == PhonePage::Map);
        o.tick(TICK, press());
        assert!(!o.player.handset.is_out);
        assert_eq!(phone_choices(PhonePage::Home, true).len(), 4);
        assert_eq!(phone_choices(PhonePage::Home, false).len(), 3)
    }

    #[test]
    fn market_the_printer_saves_and_the_way_to_it_is_free() {
        let mut o = market();
        o.open_market();
        let before = MARKET_SAVE_SPOT.point(v3(0.0, 0.0, 1.15));
        assert_eq!(zone_of(before), Some(Z_MONITORS));
        assert!(flat_distance(o.grid.nearest_point(before), before) < 0.3);
        assert!(!o.path(MARKET_START, before).is_empty());
        o.player.at = o.grid.nearest_point(before);
        let look = Bot::look_at(&o, MARKET_SAVE_SPOT.at.add(Vec3::Y));
        o.tick(TICK, look);
        assert_eq!(o.target(), Some(Target::SaveSpot(MARKET_SAVE)));
        assert!(o.can_save())
    }
}
