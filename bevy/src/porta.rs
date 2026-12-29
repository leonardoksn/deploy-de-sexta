//! De que lado de uma porta cada coisa está. Entrar e sair de uma sala é só andar: a porta abre como as outras, sem corte
//! escuro e sem o jogo parar. O que muda é a câmera, que tem de ficar do mesmo lado das paredes que quem joga.

use nucleo::prelude as jogo;
use std::ops::Add;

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

/// As salas de paredes opacas, que têm um plano fixo só delas. Onde há parede de vidro já se vê o que há dentro, e a
/// câmera segue quem joga.
pub fn is_closed(zone: usize) -> bool {
    jogo::ZONES[zone].is_room && !jogo::has_glass(zone)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn office() -> jogo::Office {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        jogo::Office::new(&plan, 7)
    }

    /// A porta de um lado da qual há sala, e esse lado.
    fn room_doors(o: &jogo::Office) -> Vec<(usize, f32)> {
        let all = (0..o.doors.len()).flat_map(|i| [(i, -1.0), (i, 1.0)]);
        all.filter(|(i, side)| room_of(beside(&o.doors[*i], 0.0, side * 0.8)).is_some()).collect()
    }

    #[test]
    fn inside_the_camera_stays_in_the_room() {
        let o = office();
        for (door, side) in room_doors(&o) {
            let p = beside(&o.doors[door], 0.0, side * 0.9);
            let room = room_of(p).expect("dentro da sala");
            let behind = beside(&o.doors[door], 0.0, -side * 3.0);
            let free = same_side(p, behind);
            let eye = jogo::v3(p.x + (behind.x - p.x) * free, 0.0, p.z + (behind.z - p.z) * free);
            assert_eq!(room_of(eye), Some(room), "porta {door}")
        }
    }

    #[test]
    fn outside_the_camera_does_not_go_into_a_room() {
        let o = office();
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
    }

    #[test]
    fn only_rooms_of_opaque_walls_have_a_shot_of_their_own() {
        let of = |wanted: bool| {
            let rooms = (0..jogo::ZONES.len()).filter(|i| jogo::ZONES[*i].is_room);
            rooms.filter(|i| is_closed(*i) == wanted).map(|i| jogo::ZONES[i].name).collect::<Vec<_>>()
        };
        assert!(of(true).contains(&"RH") && of(true).contains(&"SERVIDORES"));
        assert!(of(false).contains(&"SALA 1") && of(false).contains(&"SALA 3"))
    }
}
