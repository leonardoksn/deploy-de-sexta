//! Os planos fixos do mercado: um por sala, por trecho de corredor e por corredor entre gôndolas. Lá não há câmera que
//! segue. Como nas salas do escritório, o olho é escolhido pelo que vê do pedaço de chão que é dele.

use crate::planos::{HALF_FRAME, Still, crowded, is_free, near, perimeter, sees};
use nucleo::prelude as jogo;
use std::ops::{Add, Sub};

/// Passando tanto da borda, quem joga já está na sala do lado: quem para no vão não fica trocando de plano.
const PAST: f32 = 0.35;
/// Onde não há linhas próprias, nenhum pedaço é maior do que isto em nenhuma direção.
const SPAN: f32 = 8.5;
/// As alturas em que a lente pode ficar. O teto está a 4,2, e as gôndolas têm 1,9.
const HEIGHTS: [f32; 2] = [2.8, 3.5];

/// O cosseno do ângulo até onde uma coisa ainda aparece no quadro.
const IN_FRAME: f32 = 0.78;

/// A sala cujo plano vale: a em que se está, ou a de antes enquanto não se passou da divisa.
pub fn room_at(held: Option<usize>, at: jogo::Vec3) -> Option<usize> {
    held.filter(|zone| touches(jogo::ZONES[*zone].area, at)).or_else(|| jogo::zone_of(at))
}

fn even(from: f32, long: f32) -> Vec<f32> {
    let count = (long / SPAN).ceil().max(1.0);
    (0..=count as usize).map(|i| from + long * i as f32 / count).collect()
}

/// As faixas de um pedaço: de onde a onde vão no eixo z, e as linhas em x que as cortam.
type Band = (f32, f32, Vec<f32>);

/// Os pedaços de uma sala, um por plano. Onde há fileiras altas, a divisa cai no meio delas, e cada corredor entre duas
/// tem o seu.
pub fn pieces(zone: usize) -> Vec<jogo::Area> {
    let a = jogo::ZONES[zone].area;
    let bands: Vec<Band> = match zone {
        jogo::Z_SALES_FLOOR => {
            let aisles: Vec<f32> = [18.0].into_iter().chain((0..10).map(|i| 30.15 + 4.2 * i as f32)).chain([72.0]).collect();
            let wide = even(a.x, a.width);
            vec![(26.0, 30.6, wide.clone()), (30.6, 41.0, aisles.clone()), (41.0, 51.6, aisles), (51.6, 59.0, wide)]
        }
        jogo::Z_STOCK_ROOM => {
            let aisles: Vec<f32> = [72.0].into_iter().chain((0..4).map(|i| 77.2 + 5.0 * i as f32)).chain([96.0]).collect();
            let wide = even(a.x, a.width);
            vec![
                (0.0, 3.6, wide.clone()),
                (3.6, 16.0, aisles.clone()),
                (16.0, 21.0, wide.clone()),
                (21.0, 33.4, aisles),
                (33.4, 40.0, wide),
            ]
        }
        jogo::Z_FROZEN | jogo::Z_CHILLED => {
            // A primeira estante fica a 2 m da parede numa, e a 3 na outra.
            let first = if zone == jogo::Z_FROZEN { 18.7 } else { 41.7 };
            let aisles: Vec<f32> =
                [a.x].into_iter().chain((0..4).map(|i| first + 3.6 * i as f32)).chain([a.x + a.width]).collect();
            // Entre as duas fileiras há uma travessia.
            let second = if zone == jogo::Z_FROZEN { 8.2 } else { 9.0 };
            vec![(0.0, 5.5, aisles.clone()), (5.5, second, even(a.x, a.width)), (second, 14.0, aisles)]
        }
        _ => even(a.z, a.depth).windows(2).map(|z| (z[0], z[1], even(a.x, a.width))).collect(),
    };
    let cells = bands.iter().flat_map(|(from, to, lines)| {
        lines.windows(2).map(move |x| jogo::Area { x: x[0], z: *from, width: x[1] - x[0], depth: to - from })
    });
    cells.collect()
}

pub fn views(o: &jogo::Office, zone: usize) -> Vec<(jogo::Area, Still)> {
    pieces(zone).into_iter().map(|area| (area, view(o, area))).collect()
}

/// Os lugares do pedaço em que se fica de pé.
fn spots(o: &jogo::Office, area: jogo::Area) -> Vec<jogo::Vec3> {
    let along = |from: f32, long: f32| {
        let count = (long / 0.8).round().max(2.0) as usize;
        (0..count).map(move |i| from + long * (i as f32 + 0.5) / count as f32)
    };
    let all = along(area.x, area.width).flat_map(|x| along(area.z, area.depth).map(move |z| jogo::v3(x, 0.0, z)));
    all.filter(|at| jogo::flat_distance(o.grid.nearest_point(*at), *at) < 0.15).collect()
}

fn touches(area: jogo::Area, at: jogo::Vec3) -> bool {
    at.x > area.x - PAST && at.x < area.x + area.width + PAST && at.z > area.z - PAST && at.z < area.z + area.depth + PAST
}

fn view(o: &jogo::Office, area: jogo::Area) -> Still {
    let corners = [jogo::v3(area.x, 0.0, area.z), jogo::v3(area.x + area.width, 0.0, area.z + area.depth)];
    let solids = near(o, corners.into_iter());
    let spots = spots(o, area);
    let count = spots.len().max(1) as f32;
    let middle = corners[0].lerp(corners[1], 0.5);
    // Quem entra por uma porta não pode aparecer bem embaixo da lente.
    let doors: Vec<jogo::Vec3> = jogo::MARKET_WAYS.iter().map(|way| way.at).filter(|at| touches(area, *at)).collect();
    // O que diz que sala é esta tem de caber no quadro de quem olha o meio dela.
    let own: Vec<jogo::Vec3> = jogo::OWN_THINGS
        .iter()
        .map(|own| own.at.add(jogo::turn_y(jogo::v3(0.0, 0.0, own.depth + 0.15), own.yaw.to_radians())))
        .filter(|at| area.holds(*at))
        .map(|at| jogo::Vec3 { y: at.y.max(1.2), ..at })
        .collect();
    let shown = |eye: jogo::Vec3| {
        let ahead = jogo::Vec3 { y: 1.0, ..middle }.sub(eye).normalize_or_zero();
        let is_in = |at: &&jogo::Vec3| at.sub(eye).normalize_or_zero().dot(ahead) > IN_FRAME && sees(&solids, eye, **at);
        own.iter().filter(is_in).count() as f32 / own.len().max(1) as f32
    };
    let score = |eye: jogo::Vec3| {
        let on_door = doors.iter().map(|at| (2.8 - jogo::flat_distance(eye, *at)).max(0.0)).fold(0.0, f32::max);
        let part =
            |height: f32| spots.iter().filter(|at| sees(&solids, eye, jogo::Vec3 { y: height, ..**at })).count() as f32 / count;
        let under = spots.iter().filter(|at| jogo::flat_distance(eye, **at) < 1.8).count() as f32 / count;
        45.0 * shown(eye) + 100.0 * part(1.4) + 60.0 * part(0.6) - 45.0 * under - 25.0 * on_door
            + 3.0 * jogo::flat_distance(eye, middle).min(6.0)
            - 200.0 * crowded(&solids, eye, jogo::Vec3 { y: 1.0, ..middle })
    };
    let eyes =
        [0.5, 1.2].into_iter().flat_map(|inset| HEIGHTS.into_iter().flat_map(move |height| perimeter(area, height, inset)));
    let best = eyes.filter(|eye| is_free(&solids, *eye)).map(|eye| (score(eye), eye)).max_by(|a, b| a.0.total_cmp(&b.0));
    let eye = best.map_or(jogo::Vec3 { y: HEIGHTS[0], ..middle }, |(_, eye)| eye);
    let far = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
        .map(|(i, k)| jogo::flat_distance(eye, jogo::v3(area.x + area.width * i, 0.0, area.z + area.depth * k)));
    Still { eye, look: None, reach: far.into_iter().fold(0.0, f32::max), keep: None, door: None, half: HALF_FRAME }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn market() -> jogo::Office {
        jogo::Office::new(&jogo::Plan::market(jogo::Font { glyphs: Vec::new() }), 1)
    }

    #[test]
    fn the_pieces_cover_each_room_of_the_market_without_overlap() {
        for zone in jogo::Map::Market.zones() {
            let a = jogo::ZONES[zone].area;
            let sum: f32 = pieces(zone).iter().map(|p| p.width * p.depth).sum();
            assert!((sum - a.width * a.depth).abs() < 0.1, "{}", jogo::ZONES[zone].name);
            for p in pieces(zone) {
                assert!(
                    p.x >= a.x - 0.01
                        && p.z >= a.z - 0.01
                        && p.x + p.width <= a.x + a.width + 0.01
                        && p.z + p.depth <= a.z + a.depth + 0.01
                )
            }
        }
    }

    /// De cada lugar em que se pisa, o plano que vale vê o corpo: no geral quase sempre, e nenhum pedaço fica cego.
    #[test]
    fn from_almost_anywhere_in_the_market_the_shot_sees_who_plays() {
        let o = market();
        let (mut seen, mut all) = (0, 0);
        for zone in jogo::Map::Market.zones() {
            for (area, still) in views(&o, zone) {
                assert_eq!(jogo::zone_of(still.eye), Some(zone), "{}", jogo::ZONES[zone].name);
                assert!(is_free(&o.solids, still.eye), "{} {area:?}", jogo::ZONES[zone].name);
                let spots = spots(&o, area);
                let here = spots.iter().filter(|at| sees(&o.solids, still.eye, jogo::Vec3 { y: 1.4, ..**at })).count();
                assert!(here * 10 >= spots.len() * 8, "{} {area:?}: vê {here} de {}", jogo::ZONES[zone].name, spots.len());
                seen += here;
                all += spots.len()
            }
        }
        assert!(seen * 100 >= all * 95, "{seen} de {all}")
    }

    #[test]
    fn whoever_stops_in_a_doorway_keeps_the_same_shot() {
        let door = jogo::v3(10.0, 0.0, 46.5);
        let (inside, outside) = (door.add(jogo::v3(-0.2, 0.0, 0.0)), door.add(jogo::v3(0.2, 0.0, 0.0)));
        let first = room_at(None, inside);
        assert_eq!(first, Some(jogo::Z_OFFICE_STAIRS));
        assert_eq!(room_at(first, outside), first);
        let second = room_at(first, door.add(jogo::v3(0.5, 0.0, 0.0)));
        assert_eq!(second, Some(jogo::Z_STAFF_CORRIDOR));
        assert_eq!(room_at(second, inside), second)
    }

    /// Bem em cima da divisa entre dois pedaços vale um dos dois, e não o primeiro da sala.
    #[test]
    fn on_the_line_between_two_pieces_one_of_them_is_shown() {
        let mut o = market();
        for x in [24.0, 23.9, 24.1] {
            o.player.at = jogo::v3(x, 0.0, 7.0);
            let still = crate::planos::Fixed::default().step(&o, 0.1).expect("há um plano");
            assert!(sees(&o.solids, still.eye, jogo::Vec3 { y: 1.4, ..o.player.at }), "{x}: {:?}", still.eye)
        }
    }

    #[test]
    #[ignore = "mede tempo"]
    fn how_long_the_shots_of_a_room_take() {
        let o = market();
        for zone in jogo::Map::Market.zones() {
            let start = std::time::Instant::now();
            let count = (0..5).map(|_| views(&o, zone).len()).sum::<usize>() / 5;
            println!("{}: {count} planos em {:.1} ms", jogo::ZONES[zone].name, start.elapsed().as_secs_f64() * 200.0)
        }
    }
}
