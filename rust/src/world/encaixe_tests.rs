use crate::prelude::*;
use std::collections::HashMap;

/// Os modelos em mosaico, feitos uma vez só.
struct Scene {
    cells: HashMap<(i32, i32), Vec<(usize, Triangle)>>,
}

const CELL: f32 = 2.0;
/// O que não é de um móvel: paredes, chão, quadros.
const SHELL: usize = usize::MAX;

impl Scene {
    fn of(plan: &Plan) -> Scene {
        let built = in_parallel(plan.models.len(), |i| plan.models[i].mesh(PLAIN));
        let mut scene = Scene { cells: HashMap::new() };
        for c in &plan.chunks {
            scene.take(SHELL, &c.mesh, None)
        }
        for (i, p) in plan.pieces.iter().enumerate() {
            scene.take(i, &built[p.model], Some(&p.at))
        }
        scene
    }

    fn take(&mut self, owner: usize, mesh: &Mesh, place: Option<&Transform>) {
        for t in mesh.indices.chunks(3) {
            let t = [t[0], t[1], t[2]].map(|i| {
                let p = mesh.vertices[i as usize].at;
                place.map_or(p, |place| place.transform_point3(p))
            });
            let range = |axis: fn(Vec3) -> f32| {
                let side = t.map(|p| (axis(p) / CELL).floor() as i32);
                side.into_iter().min().unwrap()..=side.into_iter().max().unwrap()
            };
            for x in range(|p| p.x) {
                for z in range(|p| p.z) {
                    self.cells.entry((x, z)).or_default().push((owner, t))
                }
            }
        }
    }

    /// O que há numa caixa em volta de um ponto, menos o próprio dono.
    fn around(&self, at: Vec3, reach: f32, but: usize) -> Vec<Triangle> {
        let mut all = Vec::new();
        let cell = |c: f32| (c / CELL).floor() as i32;
        for x in cell(at.x - reach)..=cell(at.x + reach) {
            for z in cell(at.z - reach)..=cell(at.z + reach) {
                let here = self.cells.get(&(x, z)).into_iter().flatten();
                all.extend(here.filter(|(owner, _)| *owner != but || but == SHELL).map(|(_, t)| *t))
            }
        }
        all
    }
}

fn scene() -> &'static Scene {
    static SCENE: std::sync::OnceLock<Scene> = std::sync::OnceLock::new();
    SCENE.get_or_init(|| Scene::of(empty_plan()))
}

/// Quanto falta de um ponto até o que há atrás dele, olhando de `ahead` à frente.
fn gap_behind(all: &[Triangle], at: Vec3, out: Vec3, ahead: f32) -> Option<f32> {
    let far = 0.6;
    first_hit(all, at.add(out.scale(ahead)), at.sub(out.scale(far))).map(|t| t * (ahead + far) - ahead)
}

fn out_of(yaw: f32) -> Vec3 {
    turn_y(Vec3::Z, radians(yaw))
}

const TOUCH: f32 = 0.025;

#[test]
fn every_paper_on_a_wall_touches_what_is_behind_it() {
    let o = Office::new(empty_plan(), 7);
    for clue in CLUES {
        let place = o.clue_place(clue);
        let around = scene().around(place.at, 0.5, SHELL);
        let gaps = place.gaps(clue_size(clue), &around);
        if place.flat {
            let below = first_hit(&around, place.at.add(v3(0.0, 0.05, 0.0)), place.at.sub(v3(0.0, 0.3, 0.0)));
            assert!(below.is_some_and(|t| t * 0.35 - 0.05 < TOUCH), "{clue:?} não está sobre a mesa");
            continue;
        }
        // Preso ao menos pela borda de cima.
        assert!(
            gaps[..3].iter().all(|g| g.is_some_and(|g| (-0.005..TOUCH).contains(&g))),
            "{clue:?} solto: {gaps:?} {:?}",
            place.at
        );
        assert!(gaps[3..].iter().flatten().all(|g| *g > -0.005), "{clue:?} entra no que há atrás: {gaps:?}");
    }
}

#[test]
fn what_hangs_on_a_wall_touches_it() {
    let plan = empty_plan();
    let names =
        ["telefone", "disjuntor", "interruptores", "quadro geral", "painel de rede", "relógio de ponto", "armário de parede"];
    let mut seen = 0;
    let mut loose = Vec::new();
    for (i, p) in plan.pieces.iter().enumerate() {
        let name = plan.models[p.model].name;
        if !names.contains(&name) {
            continue;
        }
        seen += 1;
        let mesh = plan.models[p.model].mesh(PLAIN);
        let out = p.at.transform_vector3(Vec3::Z);
        let height = if name == "armário de parede" { 0.3 } else { 1.4 };
        let back = p.at.transform_point3(v3(0.0, height, mesh.lo.z));
        let gap = gap_behind(&scene().around(back, 0.7, i), back, out, 0.1);
        if !gap.is_some_and(|g| g.abs() < TOUCH) {
            loose.push(format!("{name} em {:?}: {gap:?}", p.at.translation))
        }
    }
    assert!(seen >= PHONES.len() + SECTORS.len() + 4, "{seen}");
    assert!(loose.is_empty(), "soltos no ar: {loose:#?}");
}

#[test]
fn nothing_on_a_wall_covers_another() {
    let hung = &empty_plan().hung;
    for (i, a) in hung.iter().enumerate() {
        for b in &hung[..i] {
            let apart =
                a.lo.x > b.hi.x || b.lo.x > a.hi.x || a.lo.y > b.hi.y || b.lo.y > a.hi.y || a.lo.z > b.hi.z || b.lo.z > a.hi.z;
            assert!(apart, "um sobre o outro: {:?} a {:?} e {:?} a {:?}", a.lo, a.hi, b.lo, b.hi)
        }
    }
}

/// Quadros, espelhos, telas e plaquinhas: os quatro cantos têm algo logo atrás.
#[test]
fn every_flat_panel_has_something_behind_it() {
    let mut loose = Vec::new();
    for (stand, width, height) in &empty_plan().panels {
        let out = out_of(stand.yaw);
        for (x, y) in [(-0.46, -0.46), (0.46, -0.46), (-0.46, 0.46), (0.46, 0.46)] {
            let p = stand.point(v3(x * width, y * height, 0.0)).sub(out.scale(0.0005));
            let gap = gap_behind(&scene().around(p, 0.7, SHELL), p, out, 0.0);
            if !gap.is_some_and(|g| g < 0.05) {
                loose.push(format!("{width}x{height} em {:?}, para {}: {gap:?}", stand.at, stand.yaw));
                break;
            }
        }
    }
    assert!(loose.is_empty(), "soltos no ar: {loose:#?}");
}

/// Quem lê "leitor" numa porta vê o leitor dela: toda porta de crachá tem um de cada lado, que acende com a energia, e
/// nenhuma outra fala em leitor.
#[test]
fn every_badge_door_shows_its_reader_and_no_other_door_talks_of_one() {
    let mut o = quiet_office(1);
    o.powered = false;
    let lights = |o: &Office| -> Vec<Vec3> {
        o.lock_parts().iter().filter(|(part, ..)| *part == LockPart::ReaderLight).map(|(_, at, _)| at.translation).collect()
    };
    let drawn = |plan: &Plan, at: Vec3| {
        plan.pieces.iter().any(|p| plan.models[p.model].name == "leitor" && p.at.transform_point3(v3(READER_X, 0.0, 0.1)).distance(at) < 0.01)
    };
    let plan = empty_plan();
    for power in [false, true] {
        if power {
            o.finish_job(Job::Power)
        }
        assert_eq!(o.has_power(), power);
        let lit = lights(&o);
        for i in 0..o.doors.len() {
            let spot = o.doors[i].spot;
            let places = reader_places(&spot).map(|place| place.transform_point3(v3(READER_X, 0.0, 0.1)));
            let has_readers = places.iter().all(|at| drawn(plan, *at));
            assert!(has_readers || !matches!(bolt_of(i), Bolt::Badge(_)), "a porta {i} não tem leitor");
            let is_lit = places.iter().all(|at| lit.iter().any(|light| flat_distance(*light, *at) < 0.1));
            assert_eq!(is_lit, power && has_readers, "a luz do leitor da porta {i}");
            o.doors[i].locked = true;
            o.doors[i].tried = true;
            let said = o.locked_line(i).map_or("", |line| line_of(PLAYER_FINDS_IT_LOCKED, line));
            let words = format!("{} {said}", o.door_prompt(i)).to_lowercase();
            assert!(has_readers || !words.contains("leitor") && !words.contains("crachá"), "a porta {i} diz {words}")
        }
    }
}

/// Os leitores encostam na parede, livres do batente.
#[test]
fn the_reader_of_each_electronic_door_is_fixed_to_the_wall() {
    let plan = empty_plan();
    for door in READER_DOORS {
        for place in reader_places(&plan.doors[door]) {
            let back = place.transform_point3(v3(READER_X, 1.2, 0.1));
            let gap = wall_behind(back, place.transform_vector3(Vec3::Z)).map(|b| b.gap);
            assert!(gap.is_some_and(|g| g.abs() < 0.01), "leitor solto em {back:?}: {gap:?}");
        }
    }
}

/// Todo móvel encosta no chão, no forro, numa parede ou em outro móvel.
#[test]
fn nothing_floats() {
    let plan = empty_plan();
    let built = in_parallel(plan.models.len(), |i| plan.models[i].mesh(FINE));
    let mut loose = Vec::new();
    for (i, p) in plan.pieces.iter().enumerate() {
        let mesh = &built[p.model];
        let points: Vec<Vec3> = mesh.vertices.iter().map(|v| p.at.transform_point3(v.at)).collect();
        if points.iter().any(|q| q.y < TOUCH || q.y > HEIGHT - TOUCH) {
            continue;
        }
        let around = scene().around(p.at.translation, 3.2, i);
        let ways = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().flat_map(|axis| [axis, axis.scale(-1.0)]);
        let ways: Vec<Vec3> = ways.map(|w| w.scale(TOUCH)).collect();
        let touches = points
            .iter()
            .step_by(1 + points.len() / 400)
            .any(|q| ways.iter().any(|w| first_hit(&around, *q, q.add(*w)).is_some()));
        if !touches {
            loose.push(format!("{} em {:?}", plan.models[p.model].name, p.at.translation))
        }
    }
    assert!(loose.is_empty(), "soltos no ar: {loose:#?}");
}

#[test]
fn loose_things_rest_on_something_and_out_of_the_walls() {
    let plan = empty_plan();
    let mut wrong = Vec::new();
    let mut all: Vec<(String, Vec3)> = plan.loose.iter().map(|l| (l.thing.name().to_string(), l.at)).collect();
    all.extend(plan.items.iter().map(|i| ("pilhas".to_string(), i.at)));
    all.extend(AMMO_BOXES.map(|at| ("munição".to_string(), at)));
    all.extend((0..ROOMS_FOR_PIECES as u8).map(|room| (format!("chave na sala {}", room + 2), key_on_table(room))));
    for (name, at) in all {
        let around = scene().around(at, 0.3, SHELL);
        let gap = first_hit(&around, at.add(v3(0.0, 0.06, 0.0)), at.sub(v3(0.0, 0.3, 0.0))).map(|t| t * 0.36 - 0.06);
        if !gap.is_some_and(|g| g.abs() < 0.03) {
            wrong.push(format!("{name} em {at:?}: {gap:?}"))
        }
        let inside = |s: &&Solid| s.layer & (ON_WORLD) != 0 && s.contains(at.add(v3(0.0, 0.1, 0.0)));
        if let Some(s) = plan.solids.iter().find(inside) {
            wrong.push(format!("{name} dentro de {:?} a {:?}", s.lo, s.hi))
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Nada pende das luminárias mortas nem do forro além de fios.
#[test]
fn no_sheet_hangs_from_the_ceiling() {
    let plan = empty_plan();
    for model in plan.models.iter().filter(|m| ["luminária morta", "forro caído"].contains(&m.name)) {
        let mesh = model.mesh(FINE);
        for t in mesh.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize].at);
            let area = b.sub(a).cross(c.sub(a)).length() * 0.5;
            assert!(area < 0.01 || a.y.min(b.y).min(c.y) > -0.12, "{}: uma chapa pende a {}", model.name, a.y);
        }
    }
}

/// A tinta de duas cores: em toda parede, pilar e pilarete a divisa fica na mesma altura, dos dois lados e
/// nos cantos; e o vidro fosco só está nas paredes de vidro fosco.
#[test]
fn the_paint_of_the_walls_is_one_rule() {
    let plan = empty_plan();
    let mut painted = 0;
    let meshes: Vec<(Mesh, Transform)> = plan
        .pieces
        .iter()
        .filter(|p| plan.models[p.model].name == "pilar")
        .map(|p| (plan.models[p.model].mesh(PLAIN), p.at))
        .collect();
    let shell = plan.chunks.iter().map(|c| (&c.mesh, HERE));
    for (mesh, place) in shell.chain(meshes.iter().map(|(m, at)| (m, *at))) {
        for v in mesh.vertices.iter().filter(|v| v.kind as u32 % 100 == T_WALL && v.normal.y.abs() < 0.1) {
            let y = place.transform_point3(v.at).y;
            let off = v.uv.y - (1.0 - y / HEIGHT);
            assert!((off - off.round()).abs() < 0.03, "tinta a {off} em {:?}", v.at);
            painted += 1
        }
        for v in mesh.vertices.iter().filter(|v| v.kind as u32 % 100 == T_FROSTED) {
            let on_frosted = WALLS.iter().any(|&(vertical, line, from, to, kind)| {
                let (across, along) = if vertical { (v.at.x, v.at.z) } else { (v.at.z, v.at.x) };
                kind == Kind::Frosted && (across - line).abs() < WALL + 0.01 && along > from - 0.01 && along < to + 0.01
            });
            assert!(on_frosted, "vidro fosco fora de parede fosca em {:?}", v.at)
        }
    }
    assert!(painted > 1000, "{painted}");
}

/// Aberta, nenhuma folha atravessa parede, vidro, móvel, coisa presa à parede nem outra folha.
#[test]
fn no_open_door_goes_through_anything() {
    let plan = empty_plan();
    let leaf = |i: usize| hinged(plan.doors[i].at, plan.doors[i].yaw, DOOR_WIDTH * -0.5, 0.0, plan.doors[i].open_degrees);
    let mut wrong = Vec::new();
    for (i, door) in plan.doors.iter().enumerate() {
        assert!((65.0..=96.0).contains(&door.open_degrees.abs()), "porta {i}: {}", door.open_degrees);
        assert!(door.open_degrees * -DOORS[i].3 > 0.0, "porta {i} abre para o lado oposto ao do desenho");
        let place = leaf(i);
        let around = scene().around(door.at, 1.6, SHELL);
        // Da mão da dobradiça até a ponta, nas duas faces.
        for y in [0.15_f32, 0.45, 0.7, 0.9, 1.3, 1.7, 2.1, 2.5] {
            for z in [-0.024_f32, 0.0, 0.024] {
                let [from, to] = [0.2, DOOR_WIDTH - 0.016].map(|x| place.transform_point3(v3(x, y, z)));
                if let Some(t) = first_hit(&around, from, to) {
                    wrong.push(format!("porta {i} em {:?} bate a {y} m, em {:?}", door.at, from.lerp(to, t)))
                }
                for s in plan.solids.iter().filter(|s| s.layer & (ON_WORLD) != 0) {
                    if (0..=20).any(|k| s.contains(from.lerp(to, k as f32 / 20.0))) {
                        wrong.push(format!("porta {i} entra em {:?} a {:?}", s.lo, s.hi))
                    }
                }
            }
        }
        for j in 0..i {
            let (a, b) =
                (plan.doors[i].open_prints(plan.doors[i].open_degrees), plan.doors[j].open_prints(plan.doors[j].open_degrees));
            if a.iter().any(|a| b.iter().any(|b| a.touches(b))) {
                wrong.push(format!("as folhas {i} e {j} se cruzam"))
            }
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Quem olha para baixo ou para cima, em qualquer ponto do andar, vê piso e forro.
#[test]
fn there_is_ground_and_ceiling_everywhere() {
    let mut holes = Vec::new();
    // A escada tem o chão em degraus: quem confere é `stairs_tests.rs`.
    for zone in ZONES[Map::Office.zones()].iter().filter(|zone| !is_in_well(v3(zone.area.x + 1.0, 0.0, zone.area.z + 1.0))) {
        let a = &zone.area;
        for i in 0..(a.width * 2.0) as usize {
            for j in 0..(a.depth * 2.0) as usize {
                let at = v3(a.x + 0.27 + i as f32 * 0.5, 0.0, a.z + 0.27 + j as f32 * 0.5);
                let around = scene().around(at, 0.1, SHELL);
                let hits =
                    |from: f32, to: f32| first_hit(&around, at.add(v3(0.0, from, 0.0)), at.add(v3(0.0, to, 0.0))).is_some();
                if !hits(0.05, -0.1) && !hits(STAGE_HEIGHT + 0.05, 0.0) || !hits(HEIGHT - 0.05, HEIGHT + 0.1) {
                    holes.push((zone.name, at))
                }
            }
        }
    }
    assert!(holes.is_empty(), "{} buracos: {:?}", holes.len(), &holes[..holes.len().min(8)]);
}
