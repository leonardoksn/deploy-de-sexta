//! O pé de cabra solto e na tela de exame. A malha vem pronta de `bevy/modelos/gerador/pe_de_cabra.py`, que também faz o que
//! o boneco leva na mão.

use super::pe_de_cabra_malha::PARTS;
use crate::prelude::*;

/// A mesma luz própria da tinta das alavancas: pouca, para ele se achar no chão do depósito.
const PAINTED: Look = Look { glow: WHITE, energy: 0.05, ..PAINT };

impl Mesh {
    /// Deitado no chão, com a mão na origem e a garra para +Z, virada para +X.
    pub fn pry_bar(&mut self, at: Transform) {
        for part in &PARTS {
            self.painted(part, at, PAINTED, PAINTED)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pry_bar_lies_on_the_floor_at_its_real_size() {
        let mut mesh = Mesh::default();
        mesh.pry_bar(HERE);
        mesh.measure();
        let size = mesh.hi.sub(mesh.lo);
        assert!(mesh.lo.y.abs() < 0.001 && size.y < 0.05, "deitado: de {} a {}", mesh.lo.y, mesh.hi.y);
        assert!((0.6..0.75).contains(&size.z), "{} m", size.z);
        // A garra sai para um lado só, na ponta de +Z.
        assert!(mesh.hi.x > 0.09 && mesh.lo.x > -0.03);
        let hook = mesh.vertices.iter().filter(|c| c.at.x > 0.04);
        assert!(hook.clone().count() > 20 && hook.into_iter().all(|c| c.at.z > 0.3));
        assert!(mesh.indices.len() / 3 < 450)
    }
}
