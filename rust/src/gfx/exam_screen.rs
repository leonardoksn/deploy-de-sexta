//! O item diante dos olhos: o modelo dele girado na memória por `turntable.rs`, mandado à placa como uma figura
//! (que vai pelo rebaixamento de `coarse.rs`, como os painéis), e embaixo o nome, o que se vê do lado à vista e os
//! comandos. Aqui também se pintam as figurinhas do inventário, uma para cada coisa e para cada formato de papel.

use super::coarse::{figure, lowered};
use super::early::{Early, make_behind, with_letters};
use super::interface::{Anchor, Interface, SUBTITLE_WIDTH, ink, notice_ink};
use super::objects::{FINGERTIP, HAND_SIZE, paint_hand};
use super::pen::{Face, Leaf, Letters, tint};
use super::scrap::{Said, Scrap};
use super::rl::{self, Color, Owner, Rect, Texture};
use super::sheets::{Easel, painted};
use super::turntable::Model;
use crate::prelude::*;

/// Pontos da figura para cada ponto do bloco: o rebaixamento tira a média.
const FINE: usize = 3;
/// Onde a página do caderno aparece.
pub(super) const LEAF: Area = Area { x: 40.0, z: 0.0, width: 240.0, depth: 210.0 };
/// O lado em que se pinta uma figurinha.
const ICON: usize = 132;

type Pixels = Vec<[u8; 4]>;
/// A pintura de vários itens, cada uma feita por trás.
type Painted = Vec<(Kept, Early<Option<Pixels>>)>;

/// Tudo o que cabe numa vaga do inventário.
fn every_item() -> impl Iterator<Item = Kept> {
    let things = THINGS.map(Kept::Carried).into_iter().chain(FINDS.map(Kept::Pocket)).chain([Kept::Disc(0), Kept::Notebook]);
    CLUES.map(Kept::Paper).into_iter().chain(things)
}

/// Uma folha pintada dos dois lados: leva vários quadros. O modelo de uma coisa cabe num só.
fn is_sheet(item: Kept) -> bool {
    matches!(item, Kept::Paper(_) | Kept::Sheet(_) | Kept::Pocket(Find::Card | Find::Plan | Find::FirstBadge))
}

/// O item nesta posição, na grade em que a tela o mostra.
fn shot_of(model: &Model, exam: &Exam) -> Pixels {
    let size = (STAGE.width as usize * FINE, STAGE.depth as usize * FINE);
    let pixels = model.shot((exam.yaw as f32, exam.pitch as f32), exam.scale(), size);
    lowered(&pixels, size.0, (STAGE.width as usize, STAGE.depth as usize))
}

/// A figurinha de um item: a de um papel é só o formato dele.
fn icon_of(letters: &Letters, item: Kept) -> Pixels {
    match item {
        Kept::Paper(clue) => {
            let mut e = Easel::on(letters, (ICON, ICON), 7);
            paper_icon(&mut e, clue);
            bytes(&e.leaf)
        }
        Kept::Notebook => {
            let mut e = Easel::on(letters, (ICON, ICON), 7);
            notebook_icon(&mut e);
            bytes(&e.leaf)
        }
        // O modelo dele, comprido e fino, vira um risco numa vaga pequena: a figurinha é desenhada mais grossa.
        Kept::Carried(Thing::Crowbar) => {
            let mut e = Easel::on(letters, (ICON, ICON), 7);
            crowbar_icon(&mut e);
            bytes(&e.leaf)
        }
        // De três quartos, sem depender do que as respostas da partida escrevem nele.
        _ => model_of(letters, item, &Solutions::draw(1)).shot((25.0, 12.0), 1.0, (ICON, ICON)),
    }
}

/// O que já foi pintado para o inventário e o exame, e fica guardado entre um quadro e outro.
#[derive(Default)]
pub struct ExamArt {
    icons: Vec<(Kept, Texture)>,
    /// As figurinhas, pintadas por trás desde o começo.
    painted_icons: Painted,
    /// Como cada papel e cada crachá aparece ao abrir, já na grade, para as respostas desta partida.
    fronts: Option<(Solutions, Painted)>,
    hand: Option<Texture>,
    /// O modelo do item que se examina, que custa pintar.
    model: Option<(Loaded, Solutions, Early<Option<Model>>)>,
    /// A figura na placa, e de que posição ela é.
    shown: Option<(Pose, Texture)>,
}

/// Um item e, se é a arma, as balas que tem.
type Loaded = (Kept, usize);
/// O item, de que lado e a que distância está, e as balas.
type Pose = (Kept, i32, i32, i32, usize);

fn to_rect(a: Area) -> Rect {
    Rect { x: a.x, y: a.z, width: a.width, height: a.depth }
}

pub(super) fn bytes(leaf: &Leaf) -> Vec<[u8; 4]> {
    leaf.pixels.iter().map(|p| p.map(|level| (level * 255.0 + 0.5) as u8)).collect()
}

/// Como uma coisa da mochila fica de frente: o modelo dela é feito pousado no chão.
fn base_of(thing: Thing) -> Transform {
    let turned = |x: f32, y: f32, z: f32| {
        Transform::from_rotation_z(radians(z))
            .mul(Transform::from_rotation_y(radians(y)))
            .mul(Transform::from_rotation_x(radians(x)))
    };
    match thing {
        // Deitada: o lado de cima vem para a frente, e o comprimento fica de lado a lado.
        Thing::Key => turned(90.0, 0.0, 90.0),
        Thing::Crowbar => turned(-90.0, 0.0, -24.0),
        Thing::Gun => turned(90.0, 0.0, -90.0),
        Thing::Stapler => turned(0.0, -90.0, 0.0),
        _ => Transform::IDENTITY,
    }
}

/// A fita crepe colada atrás do chaveiro.
fn key_tape(letters: &Letters) -> Leaf {
    let mut e = Easel::on(letters, (176, 88), 31);
    e.slab((88.0, 44.0), (176.0, 88.0), 0.0, 0.0, tint(0xd9c98e, 1.0));
    for y in [14.0, 40.0, 68.0] {
        e.fill(0.0, y, 176.0, 2.0, tint(0x8a7a4a, 0.25))
    }
    e.center(Face::Hand, "DEP.", (88.0, 46.0), 170.0, 64.0, tint(0x14204a, 1.0));
    e.leaf
}

/// As duas faces do crachá que o ponto imprime: a segunda via, com o cabeçote no fim. A foto saiu queimada.
fn pass_faces(letters: &Letters) -> (Leaf, Leaf, Vec<String>) {
    let size = (300, 460);
    let mut e = Easel::on(letters, size, 41);
    use Face::Type;
    e.slab((150.0, 240.0), (280.0, 430.0), 22.0, 0.0, tint(0xcfd2cc, 1.0));
    e.slab((150.0, 50.0), (64.0, 14.0), 7.0, 0.0, tint(0x181818, 1.0));
    e.fill(10.0, 78.0, 280.0, 56.0, tint(0x24396e, 1.0));
    e.center(Type, &names().company_long.to_uppercase(), (150.0, 108.0), 260.0, 32.0, tint(0xe6e8e2, 1.0));
    // Só a silhueta: onde devia haver rosto, a impressora queimou.
    e.slab((150.0, 236.0), (136.0, 156.0), 3.0, 0.0, tint(0x7a827f, 1.0));
    e.slab((150.0, 298.0), (112.0, 36.0), 16.0, 0.0, tint(0x1b1a1c, 1.0));
    e.slab((150.0, 232.0), (54.0, 82.0), 26.0, 0.0, tint(0x131214, 1.0));
    for i in 0..9 {
        let x = 90.0 + 15.0 * i as f32;
        e.fill(x, 158.0, [2.0, 5.0, 3.0][i % 3], 156.0, tint(0xdfe2dc, 0.28))
    }
    e.low_res((82, 158), (136, 156), 6);
    e.center(Type, &names().player, (150.0, 344.0), 250.0, 38.0, tint(0x24211f, 1.0));
    e.center(Type, "Desenvolvimento", (150.0, 382.0), 250.0, 26.0, tint(0x4a4640, 1.0));
    e.center(Type, "SEGUNDA VIA", (150.0, 424.0), 250.0, 30.0, tint(0xa81d18, 1.0));
    e.age(0.9);
    let mut back = Easel::on(letters, size, 43);
    back.behind(&e.leaf, tint(0xc6c9c3, 1.0));
    back.fill(10.0, 84.0, 280.0, 44.0, tint(0x1c1a18, 1.0));
    for i in 0..13 {
        let wide = [220.0, 190.0, 232.0, 150.0][i % 4];
        back.fill(34.0, 170.0 + 17.0 * i as f32, wide, 3.0, tint(0x4a4640, 0.7))
    }
    back.age(1.0);
    e.faults.extend(back.faults);
    (e.leaf, back.leaf, e.faults)
}

/// Um papel do mercado, dos dois lados: o título em cima, as linhas embaixo.
fn market_sheet(letters: &Letters, sheet: MarketSheet) -> (Leaf, Leaf, Vec<String>) {
    let size = (420, 460);
    let paper = match sheet {
        MarketSheet::KeyHooks | MarketSheet::TimeCards { .. } => 0xd8c99a,
        MarketSheet::FiscalNote => 0xd9b9a4,
        _ => 0xd6d3c6,
    };
    let mut e = Easel::on(letters, size, 61);
    e.slab((210.0, 230.0), (400.0, 440.0), 3.0, 0.0, tint(paper, 1.0));
    let ink = tint(0x24211f, 1.0);
    for (i, line) in sheet.lines().iter().enumerate().filter(|(_, line)| !line.is_empty()) {
        // O que se escreveu à mão no quadro e no caixa, e o resto batido.
        let is_hand = i > 0 && matches!(sheet, MarketSheet::BoardNotice | MarketSheet::LaneNotice | MarketSheet::FiscalNote);
        let face = if is_hand { Face::Hand } else { Face::Type };
        let size = if i == 0 { 30.0 } else if is_hand { 44.0 } else { 28.0 };
        e.center(face, line, (210.0, 60.0 + 52.0 * i as f32), 360.0, size, ink)
    }
    e.fill(40.0, 86.0, 340.0, 2.0, tint(0x4a4640, 0.6));
    e.age(0.9);
    let mut back = Easel::on(letters, size, 63);
    back.behind(&e.leaf, tint(paper, 1.0));
    back.age(1.0);
    e.faults.extend(back.faults);
    (e.leaf, back.leaf, e.faults)
}

/// A arma diante dos olhos: com o tambor para fora, contam-se as balas.
fn gun_open(rounds: usize) -> Model {
    let mut mesh = Mesh::default();
    mesh.gun(HERE, rounds, true);
    let mut model = Model::of_mesh(&mesh, Transform::IDENTITY);
    model.settle();
    model
}

/// O modelo de um item, de frente para quem olha.
fn model_of(letters: &Letters, item: Kept, s: &Solutions) -> Model {
    let key = |with_tape: bool| {
        let base = base_of(Thing::Key);
        let mut mesh = Mesh::default();
        mesh.thing_of(Thing::Key);
        let mut model = Model::of_mesh(&mesh, base);
        if with_tape {
            // Debaixo do chaveiro, com as letras ao longo dele: lê-se com a chave virada.
            let fob = placed(v3(-0.03, -0.0008, 0.12), v3(0.0, 25.0, 0.0));
            let at = |p: Vec3| base.transform_vector3(fob.transform_point3(p));
            let way = |v: Vec3| base.transform_vector3(fob.transform_vector3(v));
            let skin = model.add_skin(key_tape(letters));
            model.plate(at(Vec3::ZERO), way(v3(0.0, 0.0, -0.064)), way(v3(0.032, 0.0, 0.0)), skin, false)
        }
        model.settle();
        model
    };
    match item {
        Kept::Paper(clue) => {
            let (front, back, _) = painted(letters, clue, s);
            Model::sheet(front, back)
        }
        Kept::Sheet(sheet) => {
            let (front, back, _) = market_sheet(letters, sheet);
            Model::sheet(front, back)
        }
        Kept::Carried(Thing::Key) | Kept::Pocket(Find::ServiceKey | Find::PantryKey) => key(false),
        Kept::Pocket(Find::StorageKey) => key(true),
        Kept::Pocket(Find::Bag) => {
            let mut mesh = Mesh::default();
            mesh.shoulder_bag();
            let mut model = Model::of_mesh(&mesh, base_of(Thing::Mug));
            model.settle();
            model
        }
        Kept::Pocket(find @ (Find::Adapter | Find::Drive)) => {
            let mut mesh = Mesh::default();
            if find == Find::Drive { mesh.usb_drive() } else { mesh.usb_adapter() }
            let mut model = Model::of_mesh(&mesh, base_of(Thing::Key));
            model.settle();
            model
        }
        Kept::Disc(_) => {
            let mut mesh = Mesh::default();
            mesh.backup_disc();
            let mut model = Model::of_mesh(&mesh, base_of(Thing::Mug));
            model.settle();
            model
        }
        Kept::Pocket(Find::FirstBadge) => {
            let (front, back, _) = painted(letters, Clue::Badge, s);
            Model::sheet(front, back)
        }
        Kept::Carried(thing) => {
            let mut mesh = Mesh::default();
            mesh.thing_of(thing);
            let mut model = Model::of_mesh(&mesh, base_of(thing));
            model.settle();
            model
        }
        // Pinta-se como página, em `draw_exam`; aqui só a capa, que ninguém vira.
        Kept::Pocket(Find::Card | Find::Plan) | Kept::Notebook => {
            let (front, back, _) = pass_faces(letters);
            Model::sheet(front, back)
        }
    }
}

/// O pé de cabra atravessado na vaga: o gancho em cima e a unha achatada embaixo.
fn crowbar_icon(e: &mut Easel) {
    let bar = [(22.0, 112.0), (34.0, 104.0), (88.0, 44.0), (96.0, 27.0), (108.0, 22.0), (116.0, 30.0), (114.0, 44.0)];
    e.stroke(&bar, 19.0, tint(0x0c0a08, 1.0), 1.0);
    e.stroke(&bar, 12.0, tint(0x9e2a20, 1.0), 1.0);
    e.stroke(&[(36.0, 99.0), (86.0, 43.0), (95.0, 25.0), (107.0, 19.0)], 3.0, tint(0xd8695a, 1.0), 1.0);
    // As pontas, gastas até o ferro.
    e.stroke(&[(22.0, 112.0), (32.0, 105.0)], 12.0, tint(0xaeb2b4, 1.0), 1.0);
    e.stroke(&[(115.0, 36.0), (114.0, 45.0)], 12.0, tint(0xaeb2b4, 1.0), 1.0)
}

/// O caderno fechado: capa preta, espiral e uma etiqueta.
fn notebook_icon(e: &mut Easel) {
    e.slab((68.0, 68.0), (88.0, 112.0), 5.0, -4.0, tint(0x050505, 1.0));
    e.slab((72.0, 70.0), (78.0, 102.0), 2.0, -4.0, tint(0xcfc6a8, 1.0));
    e.slab((66.0, 66.0), (80.0, 104.0), 4.0, -4.0, tint(0x23262b, 1.0));
    e.slab((70.0, 46.0), (46.0, 20.0), 1.0, -4.0, tint(0xcfc6a8, 1.0));
    e.stroke(&[(54.0, 48.0), (66.0, 44.0), (84.0, 45.0)], 4.0, tint(0x1d2f7d, 1.0), 1.0);
    for i in 0..8 {
        e.slab((27.0 + 0.9 * i as f32, 24.0 + 12.4 * i as f32), (15.0, 5.0), 2.0, -4.0, tint(0x9a9c9c, 1.0))
    }
}

/// A figurinha de um papel, no formato dele. O que está escrito são só riscos.
fn paper_icon(e: &mut Easel, clue: Clue) {
    let dark = tint(0x0c0a08, 1.0);
    let grey = tint(0x4a4640, 1.0);
    let pen = tint(0x1d2f7d, 1.0);
    let red = tint(0xa81d18, 1.0);
    // Uma folha com o contorno escuro, para se destacar do fundo da vaga.
    let sheet = |e: &mut Easel, at: (f32, f32), (w, h): (f32, f32), turn: f32, color: u32| {
        e.slab(at, (w + 8.0, h + 8.0), 3.0, turn, dark);
        e.slab(at, (w, h), 0.0, turn, tint(color, 1.0))
    };
    let rows = |e: &mut Easel, (x, y): (f32, f32), wide: f32, count: usize, color| {
        for i in 0..count {
            e.fill(x, y + 11.0 * i as f32, wide * [1.0, 0.8, 0.92, 0.6][i % 4], 5.0, color)
        }
    };
    let m = (66.0, 66.0);
    match clue {
        Clue::Email => {
            sheet(e, m, (76.0, 106.0), 0.0, 0xdedbcf);
            rows(e, (38.0, 24.0), 44.0, 2, grey);
            e.fill(38.0, 46.0, 56.0, 3.0, grey);
            rows(e, (38.0, 56.0), 56.0, 3, grey);
            e.stroke(&[(40.0, 100.0), (58.0, 96.0), (74.0, 102.0), (92.0, 97.0)], 5.0, pen, 1.0)
        }
        Clue::Card => {
            sheet(e, m, (104.0, 76.0), -3.0, 0xb8505c);
            for (y, w, color) in [(84.0, 50.0, 0xe6d3a0), (68.0, 36.0, 0x6a3420), (54.0, 22.0, 0xe6d3a0)] {
                e.slab((66.0, y), (w, 15.0), 3.0, 0.0, tint(color, 1.0))
            }
            e.fill(64.0, 36.0, 5.0, 12.0, tint(0x8fb0b8, 1.0));
            e.disc((66.0, 32.0), 5.0, tint(0xf0b030, 1.0))
        }
        Clue::Roster => {
            sheet(e, m, (116.0, 84.0), 0.0, 0xc9cbbd);
            e.fill(8.0, 24.0, 116.0, 16.0, tint(0x2c4a4c, 1.0));
            for i in 0..4 {
                e.fill(12.0, 52.0 + 14.0 * i as f32, 108.0, 2.0, grey);
                e.fill(36.0 + [40.0, 8.0, 62.0, 24.0][i], 44.0 + 14.0 * i as f32, 16.0, 9.0, tint(0xe0b81c, 1.0))
            }
            for (x, y) in [(13.0, 29.0), (119.0, 29.0), (13.0, 103.0), (119.0, 103.0)] {
                e.disc((x, y), 5.0, red)
            }
        }
        Clue::Receipt => {
            sheet(e, m, (60.0, 110.0), 2.0, 0xdcc985);
            e.fill(46.0, 22.0, 40.0, 6.0, red);
            rows(e, (44.0, 40.0), 44.0, 3, grey);
            e.stroke(&[(52.0, 96.0), (62.0, 88.0), (70.0, 98.0), (84.0, 90.0)], 4.0, pen, 1.0)
        }
        Clue::Tag => {
            sheet(e, m, (118.0, 62.0), 0.0, 0x2f3234);
            for i in 0..4 {
                let x = 24.0 + 21.0 * i as f32;
                e.slab((x, 56.0), (15.0, 14.0), 2.0, 0.0, tint(0x080808, 1.0));
                e.slab((x, 76.0), (17.0, 11.0), 0.0, [2.0, -3.0, 1.0, -2.0][i], tint(0xd8cc9c, 1.0))
            }
            e.slab((110.0, 66.0), (22.0, 40.0), 2.0, 0.0, tint(0xd3d6d2, 1.0));
            for i in 0..4 {
                e.fill(102.0 + 4.5 * i as f32, 54.0, 2.0, 16.0, dark)
            }
        }
        Clue::Planner => {
            sheet(e, m, (118.0, 88.0), 0.0, 0x4a1c18);
            for x in [38.0, 94.0] {
                e.slab((x, 66.0), (50.0, 78.0), 2.0, 0.0, tint(0xded3b0, 1.0))
            }
            rows(e, (18.0, 36.0), 40.0, 3, pen);
            for (i, color) in [0xb32018, 0xd9a516, 0x2450b8, 0xf2f0e8].into_iter().enumerate() {
                let y = 34.0 + 17.0 * i as f32;
                e.slab((78.0, y + 4.0), (10.0, 12.0), 1.0, 0.0, grey);
                e.slab((78.0, y + 4.0), (7.0, 9.0), 1.0, 0.0, tint(color, 1.0));
                e.fill(88.0, y + 2.0, 26.0, 4.0, pen)
            }
            for i in 0..6 {
                e.disc((66.0, 32.0 + 13.5 * i as f32), 4.0, tint(0x9a9c9c, 1.0))
            }
        }
        Clue::Badge => {
            e.slab((66.0, 14.0), (20.0, 22.0), 4.0, 0.0, dark);
            e.slab((66.0, 14.0), (12.0, 14.0), 3.0, 0.0, tint(0x7e8284, 1.0));
            sheet(e, (66.0, 74.0), (70.0, 96.0), 0.0, 0xcfd2cc);
            e.fill(31.0, 30.0, 70.0, 16.0, tint(0x24396e, 1.0));
            e.slab((66.0, 72.0), (38.0, 42.0), 1.0, 0.0, tint(0x7d8c94, 1.0));
            e.slab((66.0, 68.0), (18.0, 22.0), 8.0, 0.0, tint(0xbd8e6e, 1.0));
            e.slab((66.0, 86.0), (30.0, 12.0), 5.0, 0.0, tint(0x2a3140, 1.0));
            rows(e, (42.0, 102.0), 48.0, 2, grey)
        }
        Clue::WorkOrder => {
            e.slab((72.0, 68.0), (84.0, 110.0), 3.0, 5.0, dark);
            e.slab((72.0, 68.0), (76.0, 102.0), 0.0, 5.0, tint(0xd2bd62, 1.0));
            sheet(e, (62.0, 66.0), (76.0, 104.0), -1.0, 0xcf8f92);
            for (y, h) in [(18.0, 14.0), (36.0, 38.0), (78.0, 34.0)] {
                e.frame(28.0, y, 68.0, h, 2.0, tint(0x5a2430, 1.0))
            }
            rows(e, (32.0, 42.0), 58.0, 3, pen);
            rows(e, (32.0, 84.0), 58.0, 2, pen)
        }
        Clue::Minutes => {
            sheet(e, m, (120.0, 88.0), 0.0, 0x8b8f90);
            e.slab(m, (110.0, 78.0), 1.0, 0.0, tint(0xe3e8e6, 1.0));
            e.stroke(&[(18.0, 40.0), (46.0, 38.0), (70.0, 41.0)], 6.0, red, 1.0);
            for i in 0..4 {
                e.fill(20.0, 52.0 + 12.0 * i as f32, 18.0, 5.0, grey);
                e.fill(46.0, 52.0 + 12.0 * i as f32, [50.0, 38.0, 58.0, 44.0][i], 6.0, dark)
            }
        }
        Clue::Legend => {
            sheet(e, m, (112.0, 82.0), 0.0, 0x9a9a88);
            e.slab(m, (102.0, 72.0), 1.0, 0.0, tint(0xc9b670, 1.0));
            for i in 0..6 {
                let (x, y) = (20.0 + 50.0 * (i % 2) as f32, 36.0 + 21.0 * (i / 2) as f32);
                e.frame(x, y, 44.0, 17.0, 2.0, dark);
                e.fill(x + 2.0, y + 2.0, 11.0, 13.0, tint(0x8c241c, 1.0));
                e.fill(x + 17.0, y + 6.0, 22.0, 5.0, dark)
            }
        }
        Clue::Install => {
            sheet(e, m, (112.0, 86.0), 0.0, 0xc8bd98);
            e.fill(20.0, 32.0, 52.0, 8.0, dark);
            rows(e, (20.0, 48.0), 92.0, 5, grey);
            for (x, y) in [(14.0, 27.0), (118.0, 27.0), (14.0, 105.0), (118.0, 105.0)] {
                e.slab((x, y), (20.0, 10.0), 0.0, if (x > 66.0) == (y > 66.0) { -42.0 } else { 42.0 }, tint(0xd9c98e, 1.0))
            }
        }
        Clue::Photo => {
            sheet(e, m, (114.0, 90.0), -2.0, 0xd9d3bd);
            e.slab((66.0, 64.0), (102.0, 74.0), 0.0, -2.0, tint(0x4a463a, 1.0));
            e.slab((50.0, 66.0), (38.0, 56.0), 2.0, -2.0, tint(0xa69e84, 1.0));
            e.slab((50.0, 54.0), (28.0, 18.0), 2.0, -2.0, tint(0x0c130d, 1.0));
            e.slab((95.0, 52.0), (28.0, 36.0), 0.0, -2.0, tint(0xe4dec6, 1.0));
            e.slab((94.0, 38.0), (28.0, 8.0), 0.0, -2.0, tint(0x7c241d, 1.0))
        }
    }
}

/// O que vai escrito numa página do caderno.
pub(super) fn page_of(lines: &[Written], number: usize) -> Scrap {
    let said = lines.iter().map(|line| match line {
        Written::Title(title) => Said::Title(title.to_string()),
        Written::Fact(hour, text) => Said::Text(format!("{hour}  {text}")),
    });
    let said = said.chain([Said::Foot(number.to_string())]).collect();
    Scrap { width: LEAF.width, height: LEAF.depth, said }
}

impl ExamArt {
    /// Adianta o que se sabe que vai ser aberto. Vale a cada quadro: só trabalha quando as respostas mudam.
    pub(super) fn prepare(&mut self, s: &Solutions) {
        if self.painted_icons.is_empty() {
            let icon = |item: Kept| (item, Early::new(move || with_letters(|letters| icon_of(letters, item))));
            self.painted_icons = every_item().map(icon).collect();
            make_behind(self.painted_icons.iter().map(|(_, icon)| icon.clone()))
        }
        if self.fronts.as_ref().is_none_or(|(of, _)| of != s) {
            let s = *s;
            let front = |item: Kept| {
                let paint = move |letters: &Letters| shot_of(&model_of(letters, item, &s), &Exam::of(item, false));
                (item, Early::new(move || with_letters(paint)))
            };
            let all: Vec<_> = every_item().filter(|item| is_sheet(*item)).map(front).collect();
            make_behind(all.iter().map(|(_, front)| front.clone()));
            self.fronts = Some((s, all))
        }
    }

    fn icon(&mut self, item: Kept) -> Option<Texture> {
        // Os discos só mudam no que está escrito.
        let item = if let Kept::Disc(_) = item { Kept::Disc(0) } else { item };
        if let Some((_, texture)) = self.icons.iter().find(|(of, _)| *of == item) {
            return Some(*texture);
        }
        let painted = self.painted_icons.iter().find(|(of, _)| *of == item)?.1.get().as_ref()?;
        let texture = rl::owned_by(Owner::Paper(4), || figure(painted, ICON));
        self.icons.push((item, texture));
        Some(texture)
    }

    fn hand(&mut self) -> Texture {
        *self.hand.get_or_insert_with(|| {
            let (pixels, width) = paint_hand();
            rl::owned_by(Owner::Paper(4), || figure(&pixels, width))
        })
    }

    /// A figura do item na posição em que ele está agora.
    fn picture(&mut self, exam: &Exam, s: &Solutions, rounds: usize) -> Option<Texture> {
        // Só a arma muda com as balas que tem.
        let rounds = if exam.item == Kept::Carried(Thing::Gun) { rounds } else { 0 };
        let pose = (exam.item, exam.yaw, exam.pitch, exam.zoom, rounds);
        let is_same = self.model.as_ref().is_some_and(|(item, by, _)| *item == (exam.item, rounds) && by == s);
        if is_same && let Some((_, texture)) = self.shown.as_ref().filter(|(of, _)| *of == pose) {
            return Some(*texture);
        }
        if !is_same {
            let (item, s) = (exam.item, *s);
            let model = match item {
                Kept::Carried(Thing::Gun) => Early::new(move || Some(gun_open(rounds))),
                _ => Early::new(move || with_letters(|letters| model_of(letters, item, &s))),
            };
            if is_sheet(item) {
                // De frente ela já está pintada: o modelo só faz falta para virar.
                make_behind([model.clone()])
            }
            self.model = Some(((item, rounds), s, model))
        }
        // Virado antes de o verso secar, o papel fica como está por mais uns quadros: não vale parar o jogo.
        let is_wet = is_same && self.model.as_ref().is_some_and(|(.., model)| !model.is_ready());
        if is_wet && let Some((_, texture)) = self.shown.as_ref().filter(|(of, _)| of.0 == exam.item) {
            return Some(*texture);
        }
        let first = Exam::of(exam.item, false);
        let is_first = pose == (first.item, first.yaw, first.pitch, first.zoom, rounds);
        let fronts = self.fronts.as_ref().filter(|(of, _)| is_first && of == s);
        let front = fronts.and_then(|(_, all)| all.iter().find(|(of, _)| *of == exam.item));
        let mut pixels = match front {
            Some((_, front)) => front.get().clone()?,
            None => shot_of(self.model.as_ref()?.2.get().as_ref()?, exam),
        };
        rl::release(Owner::Paper(3));
        let texture = rl::owned_by(Owner::Paper(3), || rl::grid_texture_from(&mut pixels, STAGE.width as usize));
        self.shown = Some((pose, texture));
        Some(texture)
    }
}

pub(super) const PALE: Color = Color { r: 219, g: 219, b: 204, a: 255 };
pub(super) const GREY: Color = Color { r: 153, g: 153, b: 143, a: 255 };
pub(super) const YELLOW: Color = Color { r: 242, g: 193, b: 78, a: 255 };
/// A largura da legenda do item, no pé da tela.
const LEGEND_WIDTH: f32 = 312.0;


impl Interface {
    /// Uma moldura em relevo, como as das janelas de época: a luz vem de cima e da esquerda.
    pub(super) fn bevel(&self, a: Area, face: Color, raised: bool) {
        let (light, shade) = (ink(0.6, 0.65, 0.63, 1.0), ink(0.01, 0.015, 0.025, 1.0));
        let (first, last) = if raised { (light, shade) } else { (shade, ink(0.27, 0.32, 0.36, 1.0)) };
        self.fill(a.x, a.z, a.width, a.depth, face);
        self.fill(a.x, a.z, a.width, 1.0, first);
        self.fill(a.x, a.z, 1.0, a.depth, first);
        self.fill(a.x, a.z + a.depth - 1.0, a.width, 1.0, last);
        self.fill(a.x + a.width - 1.0, a.z, 1.0, a.depth, last)
    }

    /// Um botão com o nome no meio; debaixo do cursor ele acende.
    pub(super) fn button(&self, a: Area, label: &str, lit: bool) {
        self.bevel(a, if lit { ink(0.24, 0.4, 0.62, 1.0) } else { ink(0.13, 0.22, 0.36, 1.0) }, true);
        self.text(label, a.x + a.width * 0.5, a.z + 1.0, 0.0, Anchor::Middle, 1.0, if lit { YELLOW } else { PALE });
    }

    /// A figurinha de um item, num quadrado com este canto e este lado.
    pub(super) fn draw_icon(&self, item: Kept, x: f32, y: f32, side: f32, light: f32) {
        let Some(texture) = self.exam.borrow_mut().icon(item) else { return };
        let whole = Rect { x: 0.0, y: 0.0, width: texture.width as f32, height: texture.height as f32 };
        rl::draw_texture(texture, whole, Rect { x, y, width: side, height: side }, ink(light, light, light, 1.0))
    }

    /// A luva dos painéis, com a ponta do dedo no lugar do mouse.
    pub(super) fn draw_glove(&self, at: Option<(f32, f32)>) {
        let Some((x, y)) = at else { return };
        let hand = self.exam.borrow_mut().hand();
        let whole = Rect { x: 0.0, y: 0.0, width: hand.width as f32, height: hand.height as f32 };
        let to = Rect { x: x - FINGERTIP.0, y: y - FINGERTIP.1, width: HAND_SIZE.0, height: HAND_SIZE.1 };
        rl::draw_texture(hand, whole, Rect { x: to.x + 2.0, y: to.y + 2.5, ..to }, ink(0.0, 0.0, 0.0, 0.45));
        rl::draw_texture(hand, whole, to, ink(1.0, 1.0, 1.0, 1.0))
    }

    /// A página aberta do caderno, escrita à mão. O número dela fica no pé, como em qualquer caderno.
    fn draw_notebook(&self, o: &Office, page: usize) {
        let pages = o.notebook_pages();
        let page = page.min(pages.len() - 1);
        let Some(paper) = self.bench.borrow_mut().paper(page_of(&pages[page], page + 1)) else { return };
        let whole = Rect { x: 0.0, y: 0.0, width: paper.width as f32, height: paper.height as f32 };
        let light = if o.player.battery.is_on { 1.0 } else { 0.82 };
        rl::draw_texture(paper, whole, to_rect(LEAF), ink(light, light, light, 1.0))
    }

    /// O item diante dos olhos, por cima do andar escurecido, que continua.
    pub(super) fn draw_exam(&self, o: &Office, h: &Hud, exam: &Exam) {
        self.cover(ink(0.012, 0.016, 0.02, 0.9));
        let (left, wide) = (-self.frame.middle().0, self.frame.width);
        self.in_middle(|| {
            let s = &o.puzzles.solutions;
            if exam.item == Kept::Notebook {
                self.draw_notebook(o, exam.page)
            } else if let Some(texture) = self.exam.borrow_mut().picture(exam, s, o.arms.rounds) {
                let whole = Rect { x: 0.0, y: 0.0, width: texture.width as f32, height: texture.height as f32 };
                let light = if o.player.battery.is_on { 1.0 } else { 0.82 };
                rl::draw_texture(texture, whole, to_rect(STAGE), ink(light, light, light, 1.0))
            }
            // De lado, uma folha é só o fio dela.
            let is_flat = matches!(exam.item, Kept::Paper(_) | Kept::Sheet(_) | Kept::Pocket(Find::Card | Find::FirstBadge));
            if is_flat && exam.yaw % 180 == 90 {
                let tall = STAGE.depth * 0.8 * exam.scale().min(1.2) * radians(exam.pitch as f32).cos();
                self.fill(159.0, STAGE.z + (STAGE.depth - tall) * 0.5, 1.0, tall, ink(0.7, 0.68, 0.6, 1.0))
            }
            // O nome e a frase do lado à vista: uma legenda pequena no pé, sem painel, encostada embaixo.
            let told = o.exam_told(exam);
            let foot = LEGEND_FOOT - self.font.layout(&self.words(&told), LEGEND_WIDTH, true).height;
            self.text(&exam.item.name(s), 160.0, foot - LINE_HEIGHT, 0.0, Anchor::Middle, 1.0, ink(0.78, 0.64, 0.3, 1.0));
            self.text(&told, 160.0, foot, LEGEND_WIDTH, Anchor::Middle, 1.0, GREY);
            // O único comando à vista: pequeno, no canto, e aceso só debaixo do cursor.
            let leave = if exam.hover { YELLOW } else { ink(0.42, 0.44, 0.42, 1.0) };
            self.text("Esc", EXAM_LEAVE.x + EXAM_LEAVE.width * 0.5, EXAM_LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, leave);
            // O aviso e o que ele comenta ao pegar passam no alto, longe da legenda, numa faixa escura para se
            // lerem por cima do item.
            let mut y = EXAM_LEAVE.z + EXAM_LEAVE.depth + 4.0;
            let mut say = |text: &str, color: Color, cover: f32| {
                let tall = self.font.layout(&self.words(text), SUBTITLE_WIDTH, true).height;
                self.fill(left, y - 3.0, wide, tall + 6.0, ink(0.0, 0.0, 0.0, 0.93 * cover));
                self.text(text, 160.0, y, SUBTITLE_WIDTH, Anchor::Middle, 1.0, color);
                y += tall + 6.0
            };
            if h.notice_left > 0.0 {
                say(&h.notice, notice_ink(h), h.notice_left.min(0.5) * 2.0)
            }
            if h.subtitle_left > 0.0 {
                say(&h.subtitle, ink(0.95, 0.72, 0.6, 1.0), 1.0)
            }
            self.draw_glove(o.pack.pointer)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn market_every_line_of_every_sheet_is_written_and_fits() {
        let letters = Letters::read().expect("as letras fazem parte do programa");
        let quest = Quest::draw(3);
        for i in 0..SHEETS {
            let (.., faults) = market_sheet(&letters, quest.sheet(i));
            assert!(faults.is_empty(), "{:?}: {faults:?}", quest.sheet(i))
        }
    }

    fn covered(pixels: &[[u8; 4]]) -> usize {
        pixels.iter().filter(|p| p[3] > 0).count()
    }

    #[test]
    fn exam_every_item_has_a_model_an_icon_and_words_that_fit() {
        let letters = Letters::read().expect("as letras fazem parte do programa");
        let s = Solutions::draw(2);
        let things = THINGS.map(Kept::Carried);
        let pockets = FINDS.map(Kept::Pocket);
        let papers = CLUES.map(Kept::Paper);
        for item in things.into_iter().chain(pockets).chain(papers) {
            let model = model_of(&letters, item, &s);
            for yaw in [0.0, 180.0] {
                assert!(covered(&model.shot((yaw, 0.0), 1.0, (160, 120))) > 150, "{item:?} a {yaw}: não se vê")
            }
            assert!(!item.name(&s).is_empty() && item.told(false) != item.told(true), "{item:?}")
        }
        for clue in CLUES {
            let mut e = Easel::on(&letters, (ICON, ICON), 7);
            paper_icon(&mut e, clue);
            assert!(covered(&bytes(&e.leaf)) > 3000, "{clue:?}: a figurinha está vazia")
        }
        let (_, _, faults) = pass_faces(&letters);
        assert!(faults.is_empty(), "{faults:?}")
    }

    #[test]
    fn exam_the_tape_of_the_storage_key_is_only_seen_from_behind() {
        let letters = Letters::read().expect("as letras fazem parte do programa");
        let model = model_of(&letters, Kept::Pocket(Find::StorageKey), &Solutions::draw(1));
        // A fita é clara e amarelada; o chaveiro, vermelho; a chave, de latão.
        let tape = |yaw: f32| {
            let shot = model.shot((yaw, 0.0), 1.0, (240, 180));
            shot.iter().filter(|p| p[3] > 0 && p[0] > 170 && p[1] > 150 && p[2] > 90 && p[2] < 200).count()
        };
        assert!(tape(180.0) > 150 && tape(0.0) < 20, "{} {}", tape(180.0), tape(0.0))
    }
}
