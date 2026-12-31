//! O item que se examina, desenhado na memória: os triângulos do modelo dele, girados e postos em perspectiva, com
//! luz nos cantos e a pintura das faces que têm uma. O que sai daqui é uma figura como as outras, que vai à placa
//! pelo rebaixamento de `coarse.rs`. Não depende de motor: vale igual nas duas versões.

use super::pen::Leaf;
use crate::prelude::*;

/// Um triângulo, com a cor e o lugar na pintura de cada canto.
#[derive(Clone, Copy)]
struct Facet {
    at: [Vec3; 3],
    normal: [Vec3; 3],
    uv: [(f32, f32); 3],
    /// Como se vê, e não como a luz conta.
    color: [Vec3; 3],
    /// A pintura que o cobre, em `skins`.
    skin: Option<usize>,
    /// Só se vê de frente: uma folha, que tem outra pintura atrás.
    one_sided: bool,
}

/// O que gira diante dos olhos.
#[derive(Default)]
pub struct Model {
    facets: Vec<Facet>,
    skins: Vec<Leaf>,
    /// A maior distância de um canto ao meio.
    reach: f32,
    /// A distância do meio que toca a beirada da imagem. Numa folha é a metade da altura: de frente ela enche a
    /// imagem, para ser lida, e inclinada pode passar um pouco dela.
    fit: f32,
}

/// De onde a luz vem, para quem olha: de cima, da esquerda e da frente.
const LIGHT: Vec3 = v3(-0.42, 0.62, 0.66);
/// Quantas vezes o alcance do modelo fica o olho: de longe, a perspectiva é pouca.
const AWAY: f32 = 4.2;
/// Quantas linhas da imagem se pintam de cada vez.
const BAND: usize = 32;

fn seen(linear: Vec3) -> Vec3 {
    let up = |level: f32| level.clamp(0.0, 1.0).powf(1.0 / 2.2);
    v3(up(linear.x), up(linear.y), up(linear.z))
}

fn skin_of_gun() -> Leaf {
    let mut leaf = Leaf::new(256, 256);
    for (i, pixel) in leaf.pixels.iter_mut().enumerate() {
        let c = revolver_skin((i % 256) as f32 / 256.0, (i / 256) as f32 / 256.0);
        *pixel = [c.x, c.y, c.z, 1.0]
    }
    leaf
}

impl Model {
    /// Os triângulos de uma malha do andar, virados por `base` para ficarem de frente. Falta `settle`, depois de
    /// acrescentar o que mais ele tiver. Das texturas do andar, só vem a do revólver: as outras coisas são de cor lisa.
    pub fn of_mesh(mesh: &Mesh, base: Transform) -> Model {
        let corner = |i: u16| {
            let c = mesh.vertices[i as usize];
            (base.transform_vector3(c.at), base.transform_vector3(c.normal), seen(c.color.add(c.glow.scale(0.6))))
        };
        let of_gun = |i: u16| mesh.vertices[i as usize].kind == T_REVOLVER as f32;
        let skins = if mesh.indices.first().is_some_and(|i| of_gun(*i)) { vec![skin_of_gun()] } else { Vec::new() };
        let facets = mesh.indices.as_chunks::<3>().0.iter().map(|three| {
            let place = |i: u16| (mesh.vertices[i as usize].uv.x, mesh.vertices[i as usize].uv.y);
            let (a, b, c) = (corner(three[0]), corner(three[1]), corner(three[2]));
            Facet {
                at: [a.0, b.0, c.0],
                normal: [a.1, b.1, c.1],
                uv: three.map(place),
                color: [a.2, b.2, c.2],
                skin: (!skins.is_empty() && of_gun(three[0])).then_some(0),
                one_sided: false,
            }
        });
        Model { facets: facets.collect(), skins, reach: 0.0, fit: 0.0 }
    }

    /// Uma folha de duas faces: a frente olha para quem vê, e o verso se lê depois de virada.
    pub fn sheet(front: Leaf, back: Leaf) -> Model {
        let wide = front.width as f32 / front.height as f32;
        let mut model = Model { skins: vec![front, back], ..Model::default() };
        model.plate(Vec3::ZERO, v3(wide, 0.0, 0.0), v3(0.0, 1.0, 0.0), 0, true);
        model.plate(Vec3::ZERO, v3(-wide, 0.0, 0.0), v3(0.0, 1.0, 0.0), 1, true);
        model.settle();
        model.fit = 0.48;
        model
    }

    pub fn add_skin(&mut self, skin: Leaf) -> usize {
        self.skins.push(skin);
        self.skins.len() - 1
    }

    /// Uma chapa pintada: `across` e `up` vão de uma beirada à outra, e ela olha para `across × up`.
    pub fn plate(&mut self, middle: Vec3, across: Vec3, up: Vec3, skin: usize, one_sided: bool) {
        let normal = across.cross(up).normalize_or_zero();
        let corner = |x: f32, y: f32| (middle.add(across.scale(x - 0.5)).add(up.scale(0.5 - y)), (x, y));
        let corners = [corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)];
        for three in [[0, 3, 2], [0, 2, 1]] {
            self.facets.push(Facet {
                at: three.map(|i| corners[i].0),
                normal: [normal; 3],
                uv: three.map(|i| corners[i].1),
                color: [v3(1.0, 1.0, 1.0); 3],
                skin: Some(skin),
                one_sided,
            })
        }
    }

    /// Com tudo no lugar: o meio do modelo vai para a origem, e mede-se até onde ele chega.
    pub fn settle(&mut self) {
        let corners = || self.facets.iter().flat_map(|f| f.at);
        let (mut lo, mut hi) = (v3(f32::MAX, f32::MAX, f32::MAX), v3(f32::MIN, f32::MIN, f32::MIN));
        for p in corners() {
            lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z))
        }
        let middle = lo.add(hi).scale(0.5);
        for facet in &mut self.facets {
            facet.at = facet.at.map(|p| p.sub(middle))
        }
        self.reach = self.facets.iter().flat_map(|f| f.at).map(Vec3::length).fold(0.0001, f32::max);
        self.fit = self.reach
    }

    /// A figura do modelo girado `yaw` graus em volta e inclinado `pitch`, `scale` vezes o tamanho em que ele cabe
    /// numa imagem de `width` por `height`: uma coisa, inteira e de qualquer lado; uma folha, de frente.
    pub fn shot(&self, (yaw, pitch): (f32, f32), scale: f32, (width, height): (usize, usize)) -> Vec<[u8; 4]> {
        let turn = Transform::from_rotation_x(radians(pitch)).mul(Transform::from_rotation_y(radians(yaw)));
        let light = LIGHT.normalize_or_zero();
        let eye = self.reach * AWAY;
        // O que está a essa distância, no plano do meio, toca a beirada mais curta da imagem.
        let focal = width.min(height) as f32 * 0.47 * scale * eye / self.fit;
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        // Os triângulos à vista, já no lugar.
        let seen = self.facets.iter().filter_map(|facet| {
            let at = facet.at.map(|p| turn.transform_point3(p));
            // Um sobre a distância: é o que anda em linha reta na imagem.
            let near = at.map(|p| 1.0 / (eye - p.z).max(self.reach * 0.2));
            let on = [0, 1, 2].map(|i| (cx + at[i].x * focal * near[i], cy - at[i].y * focal * near[i]));
            let area = (on[1].0 - on[0].0) * (on[2].1 - on[0].1) - (on[2].0 - on[0].0) * (on[1].1 - on[0].1);
            // De frente, os cantos andam contra o relógio no modelo: na imagem, que cresce para baixo, a favor.
            if area.abs() < 0.0001 || (facet.one_sided && area > 0.0) {
                return None;
            }
            let faces_eye = area < 0.0;
            let lit = [0, 1, 2].map(|i| {
                let normal = turn.transform_vector3(facet.normal[i]).normalize_or_zero();
                let toward = normal.dot(light);
                // O lado de dentro de uma casca aberta fica na sombra.
                let level = if faces_eye { 0.4 + 0.72 * toward.max(0.0) } else { 0.3 + 0.2 * toward.abs() };
                facet.color[i].scale(level)
            });
            let skin = facet.skin.map(|i| &self.skins[i]);
            let lo = (on.iter().map(|p| p.0).fold(f32::MAX, f32::min), on.iter().map(|p| p.1).fold(f32::MAX, f32::min));
            let hi = (on.iter().map(|p| p.0).fold(f32::MIN, f32::max), on.iter().map(|p| p.1).fold(f32::MIN, f32::max));
            let columns = lo.0.floor().max(0.0) as usize..(hi.0.ceil().max(0.0) as usize).min(width);
            let rows = lo.1.floor().max(0.0) as usize..(hi.1.ceil().max(0.0) as usize).min(height);
            Some((facet, skin, near, on, area, lit, columns, rows))
        });
        let seen: Vec<_> = seen.collect();
        let edge = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        // Cada faixa da imagem não depende das outras.
        let paint = |band: usize| {
            let top = band * BAND;
            let tall = BAND.min(height - top);
            let mut pixels = vec![[0_u8; 4]; width * tall];
            let mut depth = vec![0.0_f32; width * tall];
            for (facet, skin, near, on, area, lit, columns, rows) in &seen {
                for row in rows.start.max(top)..rows.end.min(top + tall) {
                    for column in columns.clone() {
                        let p = (column as f32 + 0.5, row as f32 + 0.5);
                        let part = [edge(on[1], on[2], p) / area, edge(on[2], on[0], p) / area, edge(on[0], on[1], p) / area];
                        if part.iter().any(|w| *w < -0.0005) {
                            continue;
                        }
                        let closeness = part[0] * near[0] + part[1] * near[1] + part[2] * near[2];
                        let i = (row - top) * width + column;
                        if closeness <= depth[i] {
                            continue;
                        }
                        // Certo em perspectiva: cada canto pesa pelo quanto está perto.
                        let weight = [0, 1, 2].map(|k| part[k] * near[k] / closeness);
                        let mix = |of: [f32; 3]| of[0] * weight[0] + of[1] * weight[1] + of[2] * weight[2];
                        let mut color = [mix(lit.map(|c| c.x)), mix(lit.map(|c| c.y)), mix(lit.map(|c| c.z))];
                        if let Some(skin) = skin {
                            let (u, v) = (mix(facet.uv.map(|uv| uv.0)), mix(facet.uv.map(|uv| uv.1)));
                            let x = ((u * skin.width as f32) as usize).min(skin.width - 1);
                            let y = ((v * skin.height as f32) as usize).min(skin.height - 1);
                            let paint = skin.pixels[y * skin.width + x];
                            if paint[3] < 0.5 {
                                continue;
                            }
                            color = [color[0] * paint[0], color[1] * paint[1], color[2] * paint[2]]
                        }
                        depth[i] = closeness;
                        pixels[i] = [color[0], color[1], color[2], 1.0].map(|level| (level.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
                    }
                }
            }
            pixels
        };
        in_parallel(height.div_ceil(BAND), paint).concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(color: [f32; 4]) -> Leaf {
        let mut leaf = Leaf::new(8, 8);
        leaf.pixels.fill(color);
        leaf
    }

    fn covered(pixels: &[[u8; 4]]) -> usize {
        pixels.iter().filter(|p| p[3] > 0).count()
    }

    #[test]
    fn turntable_a_sheet_shows_one_face_at_a_time_and_fills_the_picture_from_the_front() {
        let model = Model::sheet(square([1.0, 0.0, 0.0, 1.0]), square([0.0, 0.0, 1.0, 1.0]));
        let (wide, tall) = (120, 90);
        let middle = |yaw: f32| model.shot((yaw, 0.0), 1.0, (wide, tall))[tall / 2 * wide + wide / 2];
        let (front, back) = (middle(0.0), middle(180.0));
        assert!(front[0] > 150 && front[2] == 0 && back[2] > 150 && back[0] == 0, "{front:?} {back:?}");
        // De frente ela vai quase de cima a baixo, sem tocar as beiradas.
        let shot = model.shot((0.0, 0.0), 1.0, (wide, tall));
        let rows: Vec<usize> = (0..tall).filter(|y| shot[y * wide + wide / 2][3] > 0).collect();
        assert!(rows.len() > tall * 9 / 10 && rows[0] > 0 && rows[rows.len() - 1] < tall - 1, "{}", rows.len());
        // De lado, quase some; mais perto, cobre mais.
        assert!(covered(&model.shot((85.0, 0.0), 1.0, (wide, tall))) < covered(&model.shot((0.0, 0.0), 1.0, (wide, tall))) / 4);
        assert!(covered(&model.shot((0.0, 0.0), 1.6, (wide, tall))) > covered(&model.shot((0.0, 0.0), 1.0, (wide, tall))))
    }

    #[test]
    fn turntable_the_revolver_wears_its_skin() {
        let mut mesh = Mesh::default();
        mesh.revolver_atlas(HERE, [true; 6], 1.0);
        let mut model = Model::of_mesh(&mesh, Transform::from_rotation_y(radians(-90.0)));
        model.settle();
        let shot = model.shot((115.0, 14.0), 1.0, (200, 150));
        let count = |test: fn(&[u8; 4]) -> bool| shot.iter().filter(|p| p[3] > 0 && test(p)).count();
        // O latão das balas e a madeira do cabo têm cor; nada fica branco.
        assert!(count(|p| p[0] > p[2].saturating_add(30)) > 200);
        assert_eq!(count(|p| p[..3].iter().all(|c| *c > 245)), 0)
    }

    #[test]
    fn turntable_every_thing_of_the_pack_has_a_model_that_is_seen_from_both_sides() {
        for thing in THINGS {
            let mut mesh = Mesh::default();
            mesh.thing_of(thing);
            let mut model = Model::of_mesh(&mesh, Transform::IDENTITY);
            model.settle();
            for yaw in [0.0, 90.0, 180.0, 270.0] {
                let shot = model.shot((yaw, 10.0), 1.0, (96, 96));
                assert!(covered(&shot) > 40, "{thing:?} a {yaw}: não se vê")
            }
            // Inteira, de qualquer lado.
            let (wide, tall) = (120, 90);
            for yaw in (0..360).step_by(15) {
                for pitch in [-65.0, 0.0, 65.0] {
                    let shot = model.shot((yaw as f32, pitch), 1.0, (wide, tall));
                    let at_edge = (0..wide).any(|x| shot[x][3] > 0 || shot[(tall - 1) * wide + x][3] > 0)
                        || (0..tall).any(|y| shot[y * wide][3] > 0 || shot[y * wide + wide - 1][3] > 0);
                    assert!(!at_edge, "{thing:?} a {yaw} {pitch}: saiu da imagem")
                }
            }
        }
    }
}
