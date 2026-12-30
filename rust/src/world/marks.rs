//! O que ele deixa por onde passa muito: quatro sulcos na frente de um armário de aço e um fiapo do manto preso na quina.
//! São marcas de lugar. Nenhum lugar do andar as tem agora: quem quiser uma põe `LockPart::Gouges` ou `LockPart::Shred`
//! no `Stand` de um rack, que é a medida delas.

use crate::prelude::*;

/// O metal vivo de um risco recente.
const BARE: Look = Look { tint: v3(1.2, 1.23, 1.28), glow: WHITE, energy: 0.03, ..PAINT };

impl Mesh {
    /// Quatro sulcos no alto da frente, de cima para baixo e para fora: a chapa amassada em volta, o fundo preto e, no
    /// meio, o metal vivo. Passam por cima dos módulos, e a luz deles não os corta.
    pub fn gouges(&mut self) {
        let mut rng = Rng::seeded(4409);
        for (i, (long, turn)) in [(0.6_f32, 15.0_f32), (0.76, 13.0), (0.7, 11.0), (0.46, 8.0)].into_iter().enumerate() {
            let top = v3(-0.215 + 0.13 * i as f32 - 0.5 * long * radians(turn).sin(), 1.6 + 0.5 * long, 0.388);
            let tilt = v3(0.0, 0.0, turn);
            // Desce aos pedaços: entra fundo, treme e se afina até escapar da chapa.
            const PARTS: usize = 9;
            for k in 0..PARTS {
                let part = (k as f32 + 0.5) / PARTS as f32;
                let (across, down) = turn_out(turn, long * part);
                let wide = (part * 9.0).min(1.0) * (1.0 - 0.72 * part * part);
                let at = top.add(v3(across + rng.range_f32(-0.004, 0.004), -down, 0.0));
                let piece = long / PARTS as f32 + 0.012;
                self.block(HERE, v3(0.045 + 0.06 * wide, piece, 0.02), at, WHITE, Look { tint: grey(0.03), ..PAINT }, tilt);
                let bright = BARE.tint.scale(rng.range_f32(0.55, 1.0));
                let edge = v3((0.03 * wide).max(0.006), piece, 0.012);
                self.block(HERE, edge, at.add(v3(0.012 * wide, 0.0, 0.012)), WHITE, Look { tint: bright, ..BARE }, tilt)
            }
            // A lasca que ficou dobrada para fora, embaixo.
            let (across, down) = turn_out(turn, long);
            self.block(HERE, v3(0.06, 0.05, 0.02), top.add(v3(across, -down, 0.02)), WHITE, IRON, v3(-40.0, 0.0, turn))
        }
    }

    /// O fiapo do manto, preso na quina de cima: preto, com o avesso vermelho que se mostra onde ele torce.
    pub fn cloak_shred(&mut self) {
        const LONG: f32 = 0.78;
        const CUTS: usize = 12;
        for (side, tint) in [(-1.0_f32, v3(0.1, 0.08, 0.08)), (1.0, v3(2.6, 0.22, 0.26))] {
            let (first, begin) = (self.vertices.len(), self.indices.len());
            let look = Look { tint, ..stuff(T_TROUSERS, WHITE, 1.5) };
            self.sheet(v3(-0.5 * side, 0.0, 0.0), v3(side, 0.0, 0.0), v3(0.0, -LONG, 0.0), (3, CUTS), Vec2::new(0.0, 0.0), Vec2::new(0.2, 1.0), look);
            for c in &mut self.vertices[first..] {
                let far = -c.at.y / LONG;
                let torn = 1.0 + 0.35 * (far * 19.0 + c.at.x.signum() * 1.9).sin();
                let across = c.at.x * (0.17 - 0.13 * far.powf(1.6)) * torn;
                // O pano se dobra por cima da quina e cai torcendo.
                let twist = 4.2 * (far - 0.35).max(0.0);
                let out = 0.4 + 0.05 * (far * 5.0).sin() - 0.0012 * side;
                c.at = v3(0.265 + across * twist.cos() + 0.03 * (far * 6.0).sin(), 2.015 + c.at.y, out + across * twist.sin())
            }
            self.smooth(first, begin)
        }
        // O nó em cima da chapa.
        self.block(HERE, v3(0.14, 0.02, 0.26), v3(0.265, 2.012, 0.27), WHITE, Look { tint: v3(0.1, 0.08, 0.08), ..stuff(T_TROUSERS, WHITE, 1.5) }, v3(0.0, 9.0, 0.0))
    }
}

/// De um risco inclinado, quanto a ponta de baixo sai para o lado e desce.
fn turn_out(degrees: f32, half: f32) -> (f32, f32) {
    (half * radians(degrees).sin(), half * radians(degrees).cos())
}
