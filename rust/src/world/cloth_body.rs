//! O corpo reserva das criaturas menores, para quando falta o arquivo delas, feito por código: um pano preto em pé de 1,65 m, de ombros estreitos, máscara
//! clara com a fenda fechada, um braço comprido de um lado só e a barra que arrasta. Os do jogo são arquivos com
//! esqueleto: veja `role_of`, em `bevy/src/personagens.rs`. Quando eles existem, nada daqui é desenhado.

use crate::prelude::*;

const TALL: f32 = 1.65;
/// De baixo para cima: altura, meia largura e meia profundidade de cada dobra do pano.
const RINGS: [(f32, f32, f32); 11] = [
    (0.0, 0.36, 0.33),
    (0.05, 0.31, 0.28),
    (0.3, 0.25, 0.22),
    (0.65, 0.22, 0.18),
    (1.0, 0.21, 0.16),
    (1.22, 0.22, 0.14),
    (1.33, 0.17, 0.12),
    (1.38, 0.1, 0.11),
    (1.48, 0.115, 0.13),
    (1.58, 0.1, 0.115),
    (TALL, 0.03, 0.04),
];
const SIDES: usize = 14;
const SHOULDER: Vec3 = Vec3 { x: 0.19, y: 1.25, z: -0.02 };

fn dark(tint: f32) -> Look {
    Look { tint: v3(tint, tint, tint * 1.05), ..stuff(T_TROUSERS, WHITE, 1.5) }
}

impl Mesh {
    /// O pano, com as dobras que descem e a barra irregular.
    pub fn cloth_body(&mut self) {
        let look = dark(0.55);
        let first = self.vertex_count();
        for (k, (y, wide, deep)) in RINGS.into_iter().enumerate() {
            for s in 0..=SIDES {
                let turn = s as f32 / SIDES as f32 * TAU;
                // As dobras somem nos ombros e na cabeça.
                let loose = (1.0 - y / 1.25).max(0.0);
                let fold = 1.0 + 0.16 * loose * (turn * 5.0 + k as f32 * 0.35).sin() + 0.07 * loose * (turn * 9.0).cos();
                let hem = if k == 0 { 0.02 * (turn * 3.0).sin().abs() } else { 0.0 };
                let at = v3(turn.sin() * wide * fold, y + hem, turn.cos() * deep * fold);
                let normal = v3(turn.sin() / wide, 0.25, turn.cos() / deep).normalize_or_zero();
                self.put(at, normal, Vec2::new(s as f32 / SIDES as f32 * 0.99, y / TALL * 0.99), WHITE, look)
            }
        }
        let row = SIDES + 1;
        for k in 0..RINGS.len() - 1 {
            for s in 0..SIDES {
                let (a, b) = (k * row + s, (k + 1) * row + s);
                self.triangles(first, &[a, a + 1, b, b, a + 1, b + 1])
            }
        }
    }

    /// A máscara, lisa, com a fenda fechada: um risco escuro que não acende.
    pub fn cloth_mask(&mut self) {
        let here = Transform::IDENTITY;
        let pale = Look { tint: v3(0.62, 0.6, 0.55), ..stuff(T_PLAIN, WHITE, 1.0) };
        self.soft(here, v3(0.155, 0.235, 0.05), v3(0.0, 1.49, -0.125), 0.022, pale);
        self.soft(here, v3(0.09, 0.06, 0.04), v3(0.0, 1.375, -0.12), 0.015, pale);
        self.box_of(here, v3(0.007, 0.165, 0.006), v3(0.0, 1.5, -0.151), dark(0.12))
    }

    /// O braço, do ombro na origem para baixo: passa do joelho, e acaba em três dedos.
    pub fn cloth_arm(&mut self) {
        let here = Transform::IDENTITY;
        let sleeve = [(0.0, 0.0, 0.0), (0.03, -0.32, 0.0), (0.02, -0.5, -0.02)];
        self.wire(here, &sleeve, 0.055, 7, dark(0.5));
        let bone = Look { tint: v3(0.36, 0.33, 0.3), ..stuff(T_PLAIN, WHITE, 1.0) };
        self.wire(here, &[(0.02, -0.46, -0.02), (0.02, -0.78, -0.05)], 0.024, 6, bone);
        for x in [-0.025, 0.0, 0.025] {
            self.wire(here, &[(0.02 + x * 0.6, -0.76, -0.05), (0.02 + x * 1.6, -0.97, -0.09)], 0.009, 5, bone)
        }
    }

    /// No chão: só pano, sem nada dentro, e a máscara virada para o lado.
    pub fn cloth_heap(&mut self) {
        let look = dark(0.55);
        let first = self.vertex_count();
        const OUT: usize = 5;
        for k in 0..=OUT {
            let far = k as f32 / OUT as f32;
            for s in 0..=SIDES {
                let turn = s as f32 / SIDES as f32 * TAU;
                let edge = 1.0 + 0.22 * (turn * 3.0 + 0.7).sin() + 0.1 * (turn * 7.0).sin();
                let ridge = (1.0 - far) * 0.09 + 0.045 * (1.0 - far * far) * (turn * 4.0 + far * 6.0).sin().abs();
                let at = v3(turn.sin() * 0.42 * far * edge, 0.012 + ridge, turn.cos() * 0.78 * far * edge);
                let normal = v3(turn.sin() * 0.4, 1.0, turn.cos() * 0.4).normalize_or_zero();
                self.put(at, normal, Vec2::new(s as f32 / SIDES as f32 * 0.99, far * 0.99), WHITE, look)
            }
        }
        let row = SIDES + 1;
        for k in 0..OUT {
            for s in 0..SIDES {
                let (a, b) = (k * row + s, (k + 1) * row + s);
                self.triangles(first, &[a, b, a + 1, b, b + 1, a + 1])
            }
        }
        let pale = Look { tint: v3(0.62, 0.6, 0.55), ..stuff(T_PLAIN, WHITE, 1.0) };
        let fallen = placed(v3(0.05, 0.075, -0.62), v3(-78.0, 24.0, 0.0));
        self.soft(fallen, v3(0.155, 0.235, 0.05), Vec3::ZERO, 0.022, pale);
        self.box_of(fallen, v3(0.007, 0.165, 0.006), v3(0.0, 0.01, -0.027), dark(0.12))
    }
}

/// O pano caído. O resto aparece de pé.
const FLAT: f32 = 0.9;

/// Onde vai cada parte do corpo provisório: o pano, a máscara e o braço, ou só o monte no chão.
pub fn cloth_parts(figure: ClothFigure) -> Vec<(ClothPart, Transform)> {
    use ClothAct::*;
    let root = placed_yaw(figure.at, figure.yaw * 180.0 / PI);
    // Quanto ainda há dentro do pano: ao cair ele murcha, e ao se levantar se enche.
    let full = match figure.act {
        Falls => 1.0 - figure.part,
        Rises => figure.part,
        Lies | Stirs => 0.0,
        _ => 1.0,
    };
    if full <= 1.0 - FLAT {
        return vec![(ClothPart::Heap, root)];
    }
    let lean = match figure.act {
        Drags => 7.0 + 3.0 * (figure.part * 4.0).sin(),
        Raises => -6.0 * figure.part,
        Strikes => 20.0 * (1.0 - figure.part),
        Reels => -22.0 * (1.0 - figure.part),
        _ => 0.0,
    };
    let sway = if figure.act == Drags { 4.0 * (figure.part * 2.7).sin() } else { 0.0 };
    let wide = 1.0 + (1.0 - full) * 0.35;
    // Para a frente é -z, e o corpo tomba em volta da barra.
    let body = root
        .mul(placed(Vec3::ZERO, v3(-lean, 0.0, sway)))
        .mul(Transform { x: Vec3::X.scale(wide), y: Vec3::Y.scale(full), z: Vec3::Z.scale(wide), translation: Vec3::ZERO });
    let raised = match figure.act {
        Raises => 165.0 * (figure.part * 1.4).min(1.0),
        Strikes => 165.0 * (1.0 - figure.part * 5.0).max(0.12) - 20.0,
        Reels => -25.0,
        Drags => 8.0 * (figure.part * 2.7).cos(),
        _ => 0.0,
    };
    let arm = body.mul(placed(SHOULDER, v3(raised, 0.0, 4.0)));
    vec![(ClothPart::Body, body), (ClothPart::Mask, body), (ClothPart::Arm, arm)]
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ClothPart {
    Body,
    Mask,
    Arm,
    Heap,
}

impl ClothPart {
    pub const ALL: [ClothPart; 4] = [ClothPart::Body, ClothPart::Mask, ClothPart::Arm, ClothPart::Heap];

    pub fn build(self, m: &mut Mesh) {
        match self {
            ClothPart::Body => m.cloth_body(),
            ClothPart::Mask => m.cloth_mask(),
            ClothPart::Arm => m.cloth_arm(),
            ClothPart::Heap => m.cloth_heap(),
        }
    }
}
