//! O outro revólver do vigilante, com o corpo e a pele do serviço de modelos: mesmo tamanho, mesma mão, mesmas partes e mesmo
//! tambor de `Mesh::revolver`. Para trocar um pelo outro basta trocar o nome da função.

use super::revolver::{Chambers, swung};
use super::revolver_atlas_malha::PARTS;
use crate::prelude::*;

/// Um canto: o ponto (3), o lugar na textura (2) e para onde a face olha (3).
type SkinnedCorner = [i16; 8];

/// Uma parte da arma. `warm` é a madeira, o latão e a ferrugem: têm menos luz própria que o aço.
pub(super) struct SkinnedPart {
    pub name: &'static str,
    pub steel: &'static [[SkinnedCorner; 3]],
    pub warm: &'static [[SkinnedCorner; 3]],
}

/// 48 cores de três bytes, e o número da cor de cada ponto.
static SKIN_OF_GUN: &[u8; 48 * 3 + SIDE_OF_SKIN * SIDE_OF_SKIN] = include_bytes!("revolver_atlas_pele.bin");
const SIDE_OF_SKIN: usize = 256;
const STEEL: Look = Look { tile: T_REVOLVER, glow: WHITE, energy: 0.06, ..PAINT };
/// Com a luz própria do aço, ficariam acesos na mão.
const WARM: Look = Look { energy: 0.012, ..STEEL };

/// A cor da textura; `x` e `y` vão de 0 a 1, e o zero é no alto.
pub fn revolver_skin(x: f32, y: f32) -> Vec3 {
    let cell = |n: f32| ((n * SIDE_OF_SKIN as f32) as usize).min(SIDE_OF_SKIN - 1);
    let colour = SKIN_OF_GUN[48 * 3 + cell(y) * SIDE_OF_SKIN + cell(x)] as usize * 3;
    let part = |i: usize| SKIN_OF_GUN[colour + i] as f32 / 255.0;
    v3(part(0), part(1), part(2))
}

impl Mesh {
    /// Como `Mesh::revolver`: `loaded` diz que câmaras têm bala, e `open`, de 0 a 1, quanto o tambor saiu.
    pub fn revolver_atlas(&mut self, at: Transform, loaded: Chambers, open: f32) {
        for part in &PARTS {
            let bullet = part.name.strip_prefix("bala_").and_then(|n| n.parse::<usize>().ok());
            if bullet.is_some_and(|n| !loaded[n - 1]) {
                continue;
            }
            let here = if part.name == "tambor" || bullet.is_some() { at.mul(swung(open)) } else { at };
            for (faces, look) in [(part.steel, STEEL), (part.warm, WARM)] {
                for face in faces {
                    let first = self.vertices.len();
                    for corner in face {
                        let [x, y, z, u, v, a, b, c] = corner.map(f32::from);
                        let spot = here.transform_point3(v3(x, y, z).scale(0.00001));
                        let normal = here.transform_vector3(v3(a, b, c)).normalize_or_zero();
                        self.put(spot, normal, Vec2 { x: u / 1024.0, y: v / 1024.0 }, WHITE, look)
                    }
                    self.triangles(first, &[0, 1, 2])
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(loaded: Chambers, open: f32) -> Mesh {
        let mut mesh = Mesh::default();
        mesh.revolver_atlas(HERE, loaded, open);
        mesh.measure();
        mesh
    }

    #[test]
    fn revolver_atlas_shows_each_bullet_alone() {
        let empty = built([false; 6], 1.0).indices.len();
        let full = built([true; 6], 1.0).indices.len();
        for i in 0..6 {
            let mut one = [false; 6];
            one[i] = true;
            assert_eq!((built(one, 1.0).indices.len() - empty) * 6, full - empty, "câmara {i}")
        }
        assert!(full / 3 < 2000, "{} triângulos", full / 3)
    }

    /// Quem liga um no lugar do outro não muda nenhuma medida.
    #[test]
    fn revolver_atlas_takes_the_place_of_the_other() {
        for open in [0.0, 1.0] {
            let ours = built([true; 6], open);
            let mut other = Mesh::default();
            other.revolver(HERE, [true; 6], open);
            other.measure();
            for (a, b) in [(ours.lo, other.lo), (ours.hi, other.hi)] {
                assert!(a.distance(b) < 0.004, "aberto {open}: {a:?} e {b:?}")
            }
        }
    }
}
