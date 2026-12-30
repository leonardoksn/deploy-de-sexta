//! A folha: tudo cabe no papel, nada cai em cima de nada e o que se escreve sai com letra que existe.

use super::paper::*;
use super::pen::{Face, Letters};
use super::*;
use crate::prelude::*;

fn letters() -> Letters {
    Letters::read().expect("as letras fazem parte do programa")
}

fn inside(out: Area, a: Area) -> bool {
    a.x >= out.x - 0.5
        && a.z >= out.z - 0.5
        && a.x + a.width <= out.x + out.width + 0.5
        && a.z + a.depth <= out.z + out.depth + 0.5
}

fn apart(a: Area, b: Area) -> bool {
    a.x + a.width <= b.x || b.x + b.width <= a.x || a.z + a.depth <= b.z || b.z + b.depth <= a.z
}

#[test]
fn paper_every_sign_it_writes_exists_in_its_face() {
    let letters = letters();
    let mut hand: String = WINGS.iter().map(|wing| wing.title()).collect();
    hand.extend(JOBS.map(job_text));
    hand.push_str("eu?salvarsaídafogoarma!");
    assert!(hand.chars().all(|sign| letters.has(Face::Hand, sign)), "{hand}");
    for zone in Map::Office.zones() {
        for label in map_labels(zone) {
            assert!(label.chars().filter(|sign| *sign != '\n').all(|sign| letters.has(Face::Type, sign)), "{label}");
        }
    }
}

#[test]
fn paper_the_walls_of_every_wing_stay_inside_the_drawing() {
    let letters = letters();
    for wing in WINGS {
        let layout = PlanLayout::of(&letters, wing);
        assert!(layout.walls.len() > 8, "{wing:?}");
        for ((ax, ay), (bx, by), _) in &layout.walls {
            let line = Area { x: ax.min(*bx), z: ay.min(*by), width: (ax - bx).abs(), depth: (ay - by).abs() };
            assert!(inside(DRAWING, line), "{wing:?}: {line:?}");
        }
    }
}

#[test]
fn paper_no_name_or_note_covers_another_nor_leaves_the_sheet() {
    let letters = letters();
    for wing in WINGS {
        let layout = PlanLayout::of(&letters, wing);
        let mut all: Vec<(String, Area)> = layout.names.iter().map(|name| (name.text.clone(), name.place)).collect();
        for job in JOBS {
            if let Some(label) = layout.jobs[job.index()] {
                all.push((job_text(job).to_string(), label.text));
                assert!(inside(WRITING, label.ring), "{wing:?}: o laço de {job:?} sai do papel: {:?}", label.ring);
            }
        }
        for (i, (text, a)) in all.iter().enumerate() {
            assert!(inside(WRITING, *a), "{wing:?}: {text} sai do papel: {a:?}");
            for (other, b) in &all[i + 1..] {
                assert!(apart(*a, *b), "{wing:?}: {text} em cima de {other}");
            }
        }
    }
}

/// As pistas citam as salas pelo número: todas têm de aparecer em alguma ala.
#[test]
fn paper_every_numbered_room_has_its_number_on_a_wing() {
    let letters = letters();
    let named: Vec<usize> =
        WINGS.iter().flat_map(|wing| PlanLayout::of(&letters, *wing).names.into_iter().map(|name| name.zone)).collect();
    for zone in (0..GROUND_ZONES).filter(|zone| !map_labels(*zone).is_empty()) {
        assert!(named.contains(&zone), "{} sem nome", ZONES[zone].name);
    }
}

/// O nome de cada sala do andar de cima se lê por inteiro na página do pedaço dela, antes mesmo de se ir lá.
#[test]
fn paper_every_room_upstairs_has_its_whole_name_on_its_page() {
    let letters = letters();
    let pages = [Wing::UpperSouth, Wing::UpperCentre, Wing::UpperNorth].map(|wing| PlanLayout::of(&letters, wing));
    let mut short = Vec::new();
    for zone in (GROUND_ZONES..OFFICE_ZONES).filter(|zone| ZONES[*zone].area.x >= 30.0 && !map_labels(*zone).is_empty()) {
        let name = pages.iter().flat_map(|page| &page.names).find(|name| name.zone == zone).map(|name| &name.text);
        let whole = |text: &str| text.replace('\n', " ").trim_end_matches('.').to_string();
        if name.is_none_or(|text| whole(text) != whole(&map_labels(zone)[0])) {
            short.push((ZONES[zone].name, name.cloned()))
        }
    }
    assert!(short.is_empty(), "{short:?}");
}

#[test]
fn paper_every_job_is_on_the_whole_floor_and_on_one_wing() {
    let letters = letters();
    let floor = PlanLayout::of(&letters, Wing::Floor);
    for job in JOBS {
        assert!(floor.jobs[job.index()].is_some(), "{job:?}");
        let wing = Wing::of(job.stand().at);
        assert!(PlanLayout::of(&letters, wing).jobs[job.index()].is_some(), "{job:?} em {wing:?}");
    }
}

/// Da folha para o andar e de volta, em cada página.
#[test]
fn paper_goes_from_the_floor_to_the_sheet_and_back() {
    for wing in WINGS {
        let view = PlanView::of(wing);
        let at = v3(-12.5, 0.0, -70.25);
        assert!(view.to_floor(view.to_sheet(at)).distance(at) < 0.01, "{wing:?}");
    }
    // O norte fica em cima em todas.
    let (south, north) = (v3(0.0, 0.0, -10.0), v3(0.0, 0.0, -20.0));
    for wing in WINGS {
        let view = PlanView::of(wing);
        assert!(view.to_sheet(north).1 < view.to_sheet(south).1, "{wing:?}")
    }
}

/// O papel cabe na imagem, em qualquer forma de janela.
#[test]
fn paper_the_sheet_fits_every_window() {
    for (width, height) in [(960.0, 720.0), (1280.0, 720.0), (1920.0, 1080.0), (3440.0, 1440.0)] {
        let frame = Frame::of(width, height);
        let place = sheet_place(frame);
        let unit = place.width / PLAN_SHEET.0;
        let paper = Area { x: place.x + 62.0 * unit, z: place.z + 34.0 * unit, width: 1160.0 * unit, depth: 730.0 * unit };
        assert!(inside(Area { x: 0.0, z: 0.0, width: frame.width, depth: frame.height - 13.0 }, paper), "{frame:?}: {paper:?}");
    }
}

/// Quanto custa pintar. Só conta: `cargo test --release paper_what_it_costs -- --ignored --nocapture`.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn paper_what_it_costs_to_paint_stays_short() {
    let mut o = Office::new(empty_plan(), 3);
    o.begin();
    o.visited = [true; ZONES.len()];
    let notes = o.plan_notes();
    let mut sheet = PaperSheet::default();
    for step in ["primeira", "outra ala"] {
        let clock = std::time::Instant::now();
        sheet.write(&o, (Wing::Floor, notes.clone()));
        let written = clock.elapsed();
        let (pixels, _) = sheet.light((600.0, 300.0), 1280).expect("a folha está escrita");
        println!("{step}: escrever {written:?}, iluminar {:?}, {} pontos", clock.elapsed() - written, pixels.len());
        assert!(clock.elapsed().as_secs_f32() < 5.0);
    }
}
