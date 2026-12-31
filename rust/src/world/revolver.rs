//! O revólver do vigilante. A malha vem pronta de `bevy/modelos/gerador/revolver.py`; aqui se escolhe quais câmaras têm bala
//! e quanto o tambor está para fora. O pé de cabra se desenha do mesmo jeito: `GunPart` e `painted` servem aos dois.

use super::revolver_malha::PARTS;
use crate::prelude::*;

/// Uma parte da arma, ou o pé de cabra inteiro: os cantos (ponto em centésimos de milímetro e cor vista) e os triângulos.
pub(super) struct GunPart {
    pub name: &'static str,
    pub corners: &'static [[i32; 6]],
    pub faces: &'static [[u16; 3]],
}

/// O eixo em que o tambor sai para a esquerda, ao longo do cano: a mesma conta de `HINGE`, no gerador.
const HINGE: Vec3 = v3(-0.0085, 0.0205, 0.0);
/// Quanto ele gira até ficar todo para fora, em graus.
const SWING: f32 = 92.0;
/// O aço gasto, com a cor em cada canto. A luz própria é pouca: quem a empunha a multiplica.
const WORN: Look = Look { glow: WHITE, energy: 0.06, ..PAINT };
/// A madeira e o latão: com a luz própria do aço, ficariam acesos na mão.
const WARM: Look = Look { energy: 0.012, ..WORN };

/// As seis câmaras, a partir da de cima, contra o relógio para quem vê a arma de trás.
pub type Chambers = [bool; 6];

/// O tambor, e as balas com ele, `open` do caminho para fora.
pub(super) fn swung(open: f32) -> Transform {
    Transform::from_translation(HINGE)
        .mul(Transform::from_rotation_z(radians(SWING * open)))
        .mul(Transform::from_translation(HINGE.scale(-1.0)))
}

impl Mesh {
    /// Aponta para -Z, com a mão na origem, em tamanho real. `loaded` diz que câmaras têm bala, e `open`, de 0 a 1, quanto o
    /// tambor saiu: aberto, veem-se de trás as bases de latão, e as câmaras vazias são furos.
    pub fn revolver(&mut self, at: Transform, loaded: Chambers, open: f32) {
        let hinge = swung(open);
        for part in &PARTS {
            let bullet = part.name.strip_prefix("bala_").and_then(|n| n.parse::<usize>().ok());
            if bullet.is_some_and(|n| !loaded[n - 1]) {
                continue;
            }
            let here = if part.name == "tambor" || bullet.is_some() { at.mul(hinge) } else { at };
            self.painted(part, here, WORN, WARM)
        }
    }

    /// A malha de uma parte, com a cor de cada canto. `warm` é o material do que é vermelho, marrom ou dourado.
    pub(super) fn painted(&mut self, part: &GunPart, at: Transform, plain: Look, warm: Look) {
        for face in part.faces {
            let corners = face.map(|i| part.corners[i as usize].map(|n| n as f32));
            let spots = corners.map(|[x, y, z, ..]| at.transform_point3(v3(x, y, z).scale(0.00001)));
            let normal = spots[1].sub(spots[0]).cross(spots[2].sub(spots[0])).normalize_or_zero();
            let first = self.vertices.len();
            for (spot, [.., r, g, b]) in spots.into_iter().zip(corners) {
                let look = if r > b * 1.6 { warm } else { plain };
                self.put(spot, normal, Vec2 { x: 0.5, y: 0.5 }, v3(r, g, b).scale(1.0 / 255.0), look)
            }
            self.triangles(first, &[0, 1, 2])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(loaded: Chambers, open: f32) -> Mesh {
        let mut mesh = Mesh::default();
        mesh.revolver(HERE, loaded, open);
        mesh.measure();
        mesh
    }

    #[test]
    fn revolver_each_chamber_shows_its_own_bullet() {
        let empty = built([false; 6], 1.0).indices.len();
        let full = built([true; 6], 1.0).indices.len();
        for i in 0..6 {
            let mut one = [false; 6];
            one[i] = true;
            assert_eq!((built(one, 1.0).indices.len() - empty) * 6, full - empty, "câmara {i}")
        }
        assert!(full / 3 < 1400, "{} triângulos", full / 3)
    }

    #[test]
    fn revolver_points_ahead_and_the_drum_swings_to_the_left() {
        let (closed, open) = (built([true; 6], 0.0), built([true; 6], 1.0));
        assert!(closed.lo.z < -0.14 && closed.hi.z < 0.06, "o cano vai para -Z: {} a {}", closed.lo.z, closed.hi.z);
        assert!((closed.lo.x + closed.hi.x).abs() < 0.003 && open.lo.x < closed.lo.x - 0.02);
        // Fechado, o tambor é o que há de mais largo: ao sair, nada dele fica à direita.
        assert!(open.hi.x < closed.hi.x)
    }
}
