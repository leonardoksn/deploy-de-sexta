//! A passagem por uma porta de sala de paredes opacas, como nos terrores de sobrevivência do PS1: escurece, ouve-se a
//! porta, e a imagem volta já do outro lado, com a câmera do mesmo lado de quem joga. Enquanto dura, o jogo
//! para; depois há um respiro em que o gerente não pega ninguém. Aqui estão as regras; quem as aplica é
//! `partida.rs`, e a câmera é a de `terceira.rs`.

use bevy::prelude::Resource;
use nucleo::prelude as jogo;
use std::ops::{Add, Sub};

/// Escurecer, ficar no escuro e clarear. No fim do primeiro, quem joga muda de lado.
pub const DARKEN: f32 = 0.22;
pub const BLACK: f32 = 0.18;
pub const BRIGHTEN: f32 = 0.25;
pub const TOTAL: f32 = DARKEN + BLACK + BRIGHTEN;
/// Depois de clarear, quanto tempo o gerente leva para poder pegar alguém.
pub const GRACE: f32 = 1.2;

/// A que distância da parede, andando para a porta aberta, a passagem começa.
const NEAR_DOOR: f32 = 0.7;
const DOOR_HALF: f32 = 0.75;
/// Quanto a lente fica longe das paredes da sala.
const WALL_GAP: f32 = 0.3;

/// A sala fechada em que o ponto está.
pub fn room_of(at: jogo::Vec3) -> Option<usize> {
    jogo::zone_of(at).filter(|zone| jogo::ZONES[*zone].is_room)
}

/// Do referencial da porta para o do andar: `x` ao longo dela, `z` através.
pub(crate) fn beside(door: &jogo::Door, x: f32, z: f32) -> jogo::Vec3 {
    door.spot.at.add(jogo::turn_y(jogo::v3(x, 0.0, z), jogo::radians(door.spot.yaw)))
}

/// Se entrar e sair daqui passa pelo escuro: só as salas de paredes opacas. Onde há parede de vidro já se vê
/// o que há dentro, e o corte não faria sentido.
pub fn has_passage(zone: usize) -> bool {
    jogo::ZONES[zone].is_room && !jogo::has_glass(zone)
}

/// A porta que quem joga está atravessando, se ela dá para uma sala de paredes opacas.
pub fn crossing(o: &jogo::Office) -> Option<usize> {
    let p = &o.player;
    if p.spot.is_some() || p.passage.is_some() {
        return None;
    }
    o.doors.iter().position(|door| {
        let here = door.local(p.at);
        let toward = door.local(door.spot.at.add(p.velocity)).z * here.z.signum();
        door.is_open
            && here.x.abs() < DOOR_HALF
            && here.z.abs() < NEAR_DOOR
            && toward < -0.3
            && [-0.8, 0.8].iter().any(|z| room_of(beside(door, 0.0, *z)).is_some_and(has_passage))
    })
}

/// Onde e para onde olhando se chega do outro lado. Com o gerente na sala, é para ele que se olha.
pub fn landing(o: &jogo::Office, door: usize) -> (jogo::Vec3, f32) {
    let door = &o.doors[door];
    let across = -door.side_of(o.player.at);
    let spots = [1.6, 1.3, 1.9, 1.0].into_iter().flat_map(|far| [0.0, 0.45, -0.45].map(|x| beside(door, x, across * far)));
    let free = |at: &jogo::Vec3| jogo::flat_distance(o.grid.nearest_point(*at), *at) < 0.1;
    let d = &o.villain;
    let apart = |at: &jogo::Vec3| !d.active || jogo::flat_distance(d.at, *at) > 1.1;
    let at = spots
        .clone()
        .find(|at| free(at) && apart(at))
        .or_else(|| spots.clone().find(free))
        .unwrap_or_else(|| beside(door, 0.0, across * 0.9));
    let inward = beside(door, 0.0, across).sub(door.spot.at);
    let sees_him = d.active && !jogo::is_in_well(at) && room_of(at).is_some() && room_of(d.at) == room_of(at);
    let yaw = jogo::yaw_of(if sees_him { d.at.sub(at) } else { inward });
    (at, yaw)
}

/// Que parte do caminho de `head` até `eye` a lente percorre sem passar para o outro lado de uma porta: dentro
/// de uma sala, não sai dela; fora, não entra em nenhuma.
pub fn same_side(head: jogo::Vec3, eye: jogo::Vec3) -> f32 {
    let (from, to) = ([head.x, head.z], [eye.x, eye.z]);
    let bounds = |zone: usize| {
        let a = jogo::ZONES[zone].area;
        ([a.x, a.z], [a.x + a.width, a.z + a.depth])
    };
    if let Some(room) = room_of(head) {
        let (low, high) = bounds(room);
        return (0..2).fold(1.0_f32, |free, i| {
            let way = to[i] - from[i];
            let wall = if way > 0.0 { high[i] - WALL_GAP } else { low[i] + WALL_GAP };
            if way.abs() < 1e-4 { free } else { free.min(((wall - from[i]) / way).max(0.0)) }
        });
    }
    (0..jogo::ZONES.len()).filter(|zone| jogo::ZONES[*zone].is_room).fold(1.0_f32, |free, room| {
        let (low, high) = bounds(room);
        let (mut enter, mut leave) = (0.0_f32, 1.0_f32);
        for i in 0..2 {
            let way = to[i] - from[i];
            if way.abs() < 1e-4 {
                if from[i] <= low[i] || from[i] >= high[i] {
                    return free;
                }
                continue;
            }
            let (a, b) = ((low[i] - from[i]) / way, (high[i] - from[i]) / way);
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
        }
        if enter < leave { free.min((enter - WALL_GAP / jogo::flat_distance(head, eye)).max(0.0)) } else { free }
    })
}

/// O que a passagem pede a cada quadro.
#[derive(Debug, PartialEq)]
pub enum Beat {
    /// Nada a fazer: o jogo segue.
    Play,
    /// O jogo fica parado.
    Hold,
    /// Parado e no escuro: é a hora de mudar quem joga de lado.
    Move(usize),
    /// Acabou de clarear: começa o respiro.
    Arrive,
}

#[derive(Resource, Default)]
pub struct Passage {
    running: Option<(usize, f32)>,
    /// Quantas vezes já se mudou de lado: a câmera corta quando isto muda.
    pub moves: u64,
}

impl Passage {
    pub fn begin(&mut self, door: usize) {
        self.running = Some((door, 0.0))
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn cancel(&mut self) {
        self.running = None
    }

    pub fn step(&mut self, delta: f32) -> Beat {
        let Some((door, before)) = self.running else { return Beat::Play };
        // Um quadro que demorou não pula o escuro.
        let now = before + delta.min(0.05);
        self.running = Some((door, now));
        if before < DARKEN && now >= DARKEN {
            self.moves += 1;
            return Beat::Move(door);
        }
        if now >= TOTAL {
            self.running = None;
            return Beat::Arrive;
        }
        Beat::Hold
    }

    /// De 0, a imagem inteira, a 1, tudo preto.
    pub fn darkness(&self) -> f32 {
        self.running.map_or(0.0, |(_, t)| (t / DARKEN).min((TOTAL - t) / BRIGHTEN).clamp(0.0, 1.0))
    }
}

/// Põe quem joga do outro lado.
pub fn carry(o: &mut jogo::Office, door: usize) {
    let (at, yaw) = landing(o, door);
    let p = &mut o.player;
    (p.at, p.yaw, p.pitch, p.velocity) = (at, yaw, 0.0, jogo::Vec3::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn office() -> jogo::Office {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        jogo::Office::new(&plan, 7)
    }

    /// A porta de um lado da qual há sala, e esse lado.
    fn room_doors(o: &jogo::Office) -> Vec<(usize, f32)> {
        let all = (0..o.doors.len()).flat_map(|i| [(i, -1.0), (i, 1.0)]);
        all.filter(|(i, side)| room_of(beside(&o.doors[*i], 0.0, side * 0.8)).is_some()).collect()
    }

    /// Das portas de sala, as que passam pelo escuro.
    fn dark_doors(o: &jogo::Office) -> Vec<(usize, f32)> {
        let cut = |(i, side): &(usize, f32)| room_of(beside(&o.doors[*i], 0.0, side * 0.8)).is_some_and(has_passage);
        room_doors(o).into_iter().filter(cut).collect()
    }

    /// Encostado na porta aberta, do lado `side`, andando para ela.
    fn walk_at(o: &mut jogo::Office, door: usize, side: f32) {
        o.doors[door].is_open = true;
        o.player.at = beside(&o.doors[door], 0.0, side * 0.6);
        o.player.velocity = beside(&o.doors[door], 0.0, -side * 2.0).sub(o.doors[door].spot.at);
    }

    #[test]
    fn going_in_and_out_of_every_room_lands_on_the_other_side() {
        let mut o = office();
        let doors = dark_doors(&o);
        assert!(doors.len() >= 7, "{doors:?}");
        for (door, room_side) in doors {
            for side in [room_side, -room_side] {
                walk_at(&mut o, door, side);
                assert_eq!(crossing(&o), Some(door), "porta {door} lado {side}");
                carry(&mut o, door);
                assert_eq!(o.doors[door].side_of(o.player.at), -side, "porta {door}");
                assert!(jogo::flat_distance(o.grid.nearest_point(o.player.at), o.player.at) < 0.1, "porta {door}");
                assert_eq!(crossing(&o), None, "porta {door}: voltaria sozinho");
            }
        }
    }

    #[test]
    fn only_rooms_of_opaque_walls_go_through_the_dark() {
        let of = |wanted: bool| {
            let rooms = (0..jogo::ZONES.len()).filter(|i| jogo::ZONES[*i].is_room);
            rooms.filter(|i| has_passage(*i) == wanted).map(|i| jogo::ZONES[i].name).collect::<Vec<_>>()
        };
        eprintln!("com transição: {:?}\nsem transição: {:?}", of(true), of(false));
        assert!(of(true).contains(&"RH") && of(true).contains(&"SERVIDORES"));
        assert!(of(false).contains(&"SALA 1") && of(false).contains(&"SALA 3"));
        let mut o = office();
        for (door, side) in room_doors(&o) {
            let glass = [-0.8, 0.8].iter().all(|z| !room_of(beside(&o.doors[door], 0.0, *z)).is_some_and(has_passage));
            walk_at(&mut o, door, side);
            assert_eq!(crossing(&o).is_none(), glass, "porta {door}")
        }
    }

    #[test]
    fn a_shut_door_or_walking_away_does_not_start_it() {
        let mut o = office();
        let (door, side) = dark_doors(&o)[0];
        walk_at(&mut o, door, side);
        o.doors[door].is_open = false;
        assert_eq!(crossing(&o), None);
        walk_at(&mut o, door, side);
        o.player.velocity = beside(&o.doors[door], 0.0, side * 2.0).sub(o.doors[door].spot.at);
        assert_eq!(crossing(&o), None);
    }

    #[test]
    fn it_darkens_moves_once_in_the_dark_and_ends_within_the_time() {
        let mut passage = Passage::default();
        passage.begin(3);
        let (mut moved, mut frames) = (0, 0);
        loop {
            frames += 1;
            match passage.step(STEP) {
                Beat::Move(door) => {
                    assert_eq!((door, passage.darkness()), (3, 1.0));
                    moved += 1
                }
                Beat::Arrive => break,
                beat => assert_eq!(beat, Beat::Hold),
            }
        }
        assert_eq!((moved, passage.moves, passage.darkness()), (1, 1, 0.0));
        assert!((0.5..=0.8).contains(&(frames as f32 * STEP)), "{frames}");
        assert_eq!(passage.step(STEP), Beat::Play)
    }

    #[test]
    fn inside_the_camera_stays_in_the_room_and_sees_him() {
        let mut o = office();
        for (door, side) in room_doors(&o) {
            walk_at(&mut o, door, -side);
            o.summon(beside(&o.doors[door], 0.0, side * 4.0), 0.0);
            carry(&mut o, door);
            let room = room_of(o.player.at).expect("chegou à sala");
            let (p, ahead) = (o.player.at, jogo::forward_of(o.player.yaw));
            let behind = p.sub(jogo::v3(ahead.x * 3.9, 0.0, ahead.z * 3.9));
            let free = same_side(p, behind);
            let eye = jogo::v3(p.x + (behind.x - p.x) * free, 0.0, p.z + (behind.z - p.z) * free);
            assert_eq!(room_of(eye), Some(room), "porta {door}");
            if room_of(o.villain.at) == Some(room) {
                let to_him = o.villain.at.sub(p);
                assert!(to_him.x * ahead.x + to_him.z * ahead.z > 0.0, "porta {door}: de costas para ele")
            }
        }
    }

    #[test]
    fn outside_the_camera_does_not_go_into_a_room() {
        let mut o = office();
        for (door, side) in room_doors(&o) {
            let head = beside(&o.doors[door], 0.0, -side * 1.3);
            if room_of(head).is_some() {
                continue;
            }
            let behind = beside(&o.doors[door], 0.0, side * 2.0);
            let free = same_side(head, behind);
            let eye = jogo::v3(head.x + (behind.x - head.x) * free, 0.0, head.z + (behind.z - head.z) * free);
            assert_eq!(room_of(eye), None, "porta {door}")
        }
        o.without_villain()
    }

    #[test]
    fn during_the_respite_he_does_not_strike_and_after_it_he_does() {
        let mut o = office();
        o.begin();
        let at = o.player.at;
        o.summon(at.add(jogo::v3(0.5, 0.0, 0.0)), 0.0);
        o.villain.brain.mood = jogo::Mood::Chase;
        o.villain.brain.state_time = 1.0;
        o.grace = GRACE;
        assert!(!o.may_warn() && !o.claw_hits());
        o.grace = 0.0;
        assert!(o.may_warn())
    }
}
