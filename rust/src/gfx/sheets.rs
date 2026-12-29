//! A pintura dos objetos que se leem: cada um com a sua cara, frente e verso, pintado na memória com as palavras
//! de `clue_text`. Quem os mostra, girando, é `exam_screen.rs`. O desenho não depende de nada baixado.

use super::pen::{Face, Leaf, Letters, Tint, shake, tint};
use crate::prelude::*;

/// O tamanho em que se pinta cada face.
const CANVAS: (f32, f32) = (928.0, 720.0);
/// Quanto uma linha no meio de uma faixa pode encolher para caber nela.
const SMALLEST: f32 = 0.7;

const BLACK: Tint = tint(0x24211f, 1.0);
const FADED: Tint = tint(0x4a4640, 0.9);
const PEN: Tint = tint(0x1d2f7d, 1.0);
const RED: Tint = tint(0xa81d18, 1.0);
const CABLE_INKS: [Tint; CABLES] =
    [tint(0xb32018, 1.0), tint(0xd9a516, 1.0), tint(0x2450b8, 1.0), tint(0xf2f0e8, 1.0)];

/// O que se pinta, com a letra e o dado que faz tremer.
pub(super) struct Easel<'a> {
    pub(super) leaf: Leaf,
    letters: &'a Letters,
    dice: Rng,
    /// Letras que não couberam na largura dada, ou que as fontes não têm: só os testes olham.
    pub(super) faults: Vec<String>,
    /// Só pinta onde já há papel: brilho, dobra e gordura.
    masked: bool,
}

impl<'a> Easel<'a> {
    /// Uma folha em branco, deste tamanho.
    pub(super) fn on(letters: &'a Letters, (width, height): (usize, usize), seed: u64) -> Easel<'a> {
        Easel { leaf: Leaf::new(width, height), letters, dice: Rng::seeded(seed), faults: Vec::new(), masked: false }
    }

    /// A mesma silhueta vista por trás, toda de uma cor: o verso de uma folha.
    pub(super) fn behind(&mut self, front: &Leaf, paper: Tint) {
        let width = front.width;
        for (i, p) in self.leaf.pixels.iter_mut().enumerate() {
            let across = width - 1 - i % width;
            if front.pixels[i - i % width + across][3] > 0.5 {
                *p = paper
            }
        }
    }

    /// Recorta: o que estava ali deixa de ser papel.
    fn cut(&mut self, (x, y): (f32, f32), side: f32) {
        let width = self.leaf.width;
        for row in (y - side).max(0.0) as usize..((y + side).max(0.0) as usize).min(self.leaf.height) {
            for column in (x - side).max(0.0) as usize..((x + side).max(0.0) as usize).min(width) {
                // Um losango.
                if (column as f32 + 0.5 - x).abs() + (row as f32 + 0.5 - y).abs() < side {
                    self.leaf.pixels[row * width + column] = [0.0; 4]
                }
            }
        }
    }

    fn blend(&mut self, i: usize, color: Tint, cover: f32) {
        let part = color[3] * cover;
        let under = self.leaf.pixels[i];
        if self.masked && under[3] < 0.99 {
            return;
        }
        let all = part + under[3] * (1.0 - part);
        if all > 0.0 {
            let mix = |k: usize| (color[k] * part + under[k] * under[3] * (1.0 - part)) / all;
            self.leaf.pixels[i] = [mix(0), mix(1), mix(2), all]
        }
    }

    /// Um retângulo girado, com os cantos arredondados. `(x, y)` é o meio dele.
    pub(super) fn slab(&mut self, (x, y): (f32, f32), (w, h): (f32, f32), round: f32, turn: f32, color: Tint) {
        let (sin, cos) = turn.to_radians().sin_cos();
        let reach = w.hypot(h) * 0.5 + 1.0;
        let (width, height) = (self.leaf.width, self.leaf.height);
        for row in (y - reach).max(0.0) as usize..((y + reach).max(0.0) as usize).min(height) {
            for column in (x - reach).max(0.0) as usize..((x + reach).max(0.0) as usize).min(width) {
                let (dx, dy) = (column as f32 + 0.5 - x, row as f32 + 0.5 - y);
                let (u, v) = ((dx * cos + dy * sin).abs() - w * 0.5 + round, (dy * cos - dx * sin).abs() - h * 0.5 + round);
                let off = u.max(0.0).hypot(v.max(0.0)) + u.max(v).min(0.0) - round;
                let cover = (0.5 - off).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(row * width + column, color, cover)
                }
            }
        }
    }

    /// O mesmo, pelo canto de cima e da esquerda, reto.
    pub(super) fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tint) {
        self.slab((x + w * 0.5, y + h * 0.5), (w, h), 0.0, 0.0, color)
    }

    pub(super) fn disc(&mut self, at: (f32, f32), radius: f32, color: Tint) {
        self.slab(at, (radius * 2.0, radius * 2.0), radius, 0.0, color)
    }

    pub(super) fn stroke(&mut self, points: &[(f32, f32)], width: f32, color: Tint, wob: f32) {
        self.leaf.stroke(&mut self.dice, points, width, color, wob)
    }

    /// O mesmo, só sobre o papel.
    pub(super) fn glaze(&mut self, at: (f32, f32), size: (f32, f32), round: f32, turn: f32, color: Tint) {
        self.masked = true;
        self.slab(at, size, round, turn, color);
        self.masked = false
    }

    /// Uma mancha que some aos poucos.
    pub(super) fn stain(&mut self, (x, y): (f32, f32), radius: f32, color: Tint) {
        for i in 0..12 {
            let r = radius * (1.0 - i as f32 / 13.0);
            let at = (x + shake(&mut self.dice, radius * 0.07), y + shake(&mut self.dice, radius * 0.07));
            self.glaze(at, (r * 2.0, r * 1.85), r * 0.92, 0.0, color)
        }
    }

    /// Uma foto ruim: pontos grandes, poucas cores e o grão do filme, como as figuras do resto do jogo.
    pub(super) fn low_res(&mut self, (x, y): (usize, usize), (w, h): (usize, usize), cell: usize) {
        let width = self.leaf.width;
        for top in (y..y + h).step_by(cell) {
            for left in (x..x + w).step_by(cell) {
                let inside: Vec<usize> = (top..(top + cell).min(y + h))
                    .flat_map(|row| (left..(left + cell).min(x + w)).map(move |column| row * width + column))
                    .collect();
                let grain = shake(&mut self.dice, 0.05);
                let odd = ((left / cell + top / cell) % 2) as f32 * 0.5 - 0.25;
                let level = |k: usize| {
                    let mean = inside.iter().map(|i| self.leaf.pixels[*i][k]).sum::<f32>() / inside.len() as f32;
                    ((mean + grain) * 17.0 + odd).round().clamp(0.0, 17.0) / 17.0
                };
                let color = [level(0), level(1), level(2)];
                for i in inside {
                    self.leaf.pixels[i][..3].copy_from_slice(&color)
                }
            }
        }
    }

    /// Uma moldura de linhas retas.
    pub(super) fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, thick: f32, color: Tint) {
        self.fill(x, y, w, thick, color);
        self.fill(x, y + h - thick, w, thick, color);
        self.fill(x, y, thick, h, color);
        self.fill(x + w - thick, y, thick, h, color)
    }

    fn check(&mut self, face: Face, text: &str, wide: f32, limit: f32) {
        let missing: String = text.chars().filter(|sign| self.letters.width_of(face, &sign.to_string(), 40.0) <= 0.0).collect();
        if !missing.is_empty() || wide > limit + 0.5 {
            self.faults.push(format!("«{text}»: faltam «{missing}», {wide:.0} de {limit:.0}"))
        }
    }

    /// Quebra o texto nas linhas que cabem.
    fn wrap(&self, face: Face, text: &str, size: f32, limit: f32) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for word in text.split(' ') {
            let longer = all.last().map(|line| format!("{line} {word}"));
            match longer.filter(|line| self.letters.width_of(face, line, size) <= limit) {
                Some(line) => *all.last_mut().expect("há uma linha") = line,
                None => all.push(word.to_string()),
            }
        }
        all
    }

    /// Escreve a partir da esquerda, em quantas linhas precisar, e devolve onde vem a próxima. `y` é o meio da
    /// primeira.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn write(&mut self, face: Face, text: &str, (x, y): (f32, f32), limit: f32, size: f32, step: f32, color: Tint) -> f32 {
        let mut y = y;
        for line in self.wrap(face, text, size, limit) {
            self.line(face, &line, (x, y), limit, size, color);
            y += step
        }
        y
    }

    /// Uma linha, sem quebrar, a partir da esquerda.
    fn line(&mut self, face: Face, line: &str, (x, y): (f32, f32), limit: f32, size: f32, color: Tint) {
        let wide = self.letters.width_of(face, line, size);
        self.check(face, line, wide, limit);
        let at = (x + wide * 0.5, y);
        match face {
            Face::Hand => self.leaf.hand(self.letters, &mut self.dice, line, at, size, color),
            // Batida duas vezes: na grade em que se mostra, um traço fino some.
            Face::Type => {
                for off in [-0.8, 0.8] {
                    self.leaf.print(self.letters, line, (at.0 + off, at.1), size, false, color)
                }
            }
        }
    }

    /// Uma linha só, pelo meio. A que não cabe diminui: quebrada, uma parte cairia em cima da outra.
    pub(super) fn center(&mut self, face: Face, text: &str, (x, y): (f32, f32), limit: f32, size: f32, color: Tint) {
        let fits = (limit / self.letters.width_of(face, text, size).max(1.0)).min(1.0);
        if fits < SMALLEST {
            self.faults.push(format!("«{text}» teria de encolher a {fits:.2} para caber"))
        }
        let size = size * fits;
        let wide = self.letters.width_of(face, text, size);
        self.line(face, text, (x - wide * 0.5, y), limit, size, color)
    }

    /// Papel de verdade: manchas largas, vincos e grão, só onde há papel.
    pub(super) fn age(&mut self, strong: f32) {
        let (width, height) = (self.leaf.width, self.leaf.height);
        let stains: Vec<(f32, f32, f32, bool)> = (0..46)
            .map(|i| {
                let at = (self.dice.unit_f32() * width as f32, self.dice.unit_f32() * height as f32);
                (at.0, at.1, self.dice.range_f32(40.0, 190.0), i % 3 == 0)
            })
            .collect();
        for row in 0..height {
            for column in 0..width {
                let i = row * width + column;
                if self.leaf.pixels[i][3] <= 0.0 {
                    continue;
                }
                let mut level = 1.0 + shake(&mut self.dice, 0.035) * strong;
                for &(x, y, r, light) in &stains {
                    let (dx, dy) = (column as f32 - x, row as f32 - y);
                    let off = (dx * dx + dy * dy) / (r * r);
                    if off < 1.0 {
                        level += (1.0 - off) * strong * if light { 0.05 } else { -0.06 }
                    }
                }
                // A lanterna bate no meio; as pontas vão ao escuro.
                let (u, v) = (column as f32 / width as f32 - 0.5, row as f32 / height as f32 - 0.45);
                level *= 1.06 - (u * u + v * v) * 1.35;
                let p = &mut self.leaf.pixels[i];
                // O sujo é quente: tira mais azul do que vermelho.
                let warm = (1.0 - level).max(0.0);
                p[0] = (p[0] * level).clamp(0.0, 1.0);
                p[1] = (p[1] * (level - warm * 0.12)).clamp(0.0, 1.0);
                p[2] = (p[2] * (level - warm * 0.32)).clamp(0.0, 1.0)
            }
        }
        for _ in 0..(7.0 * strong) as usize {
            let (mut x, mut y) = (self.dice.unit_f32() * width as f32, self.dice.unit_f32() * height as f32);
            let mut way = self.dice.unit_f32() * TAU;
            for _ in 0..self.dice.range(40, 170) {
                way += shake(&mut self.dice, 0.1);
                (x, y) = (x + way.cos() * 1.5, y + way.sin() * 1.5);
                for off in -2_i32..=2 {
                    let (px, py) = (x - way.sin() * off as f32, y + way.cos() * off as f32);
                    if px >= 0.0 && py >= 0.0 && px < width as f32 && py < height as f32 {
                        let i = py as usize * width + px as usize;
                        if self.leaf.pixels[i][3] > 0.99 {
                            let color = if off < 0 { tint(0x3a2a14, 0.12) } else { tint(0xfff8e2, 0.12) };
                            self.blend(i, color, 1.0 - off.abs() as f32 / 3.0)
                        }
                    }
                }
            }
        }
    }

    /// A marca de uma caneca.
    fn mug_ring(&mut self, at: (f32, f32), radius: f32) {
        for _ in 0..4 {
            let at = (at.0 + shake(&mut self.dice, 3.0), at.1 + shake(&mut self.dice, 3.0));
            self.leaf.ring(&mut self.dice, at, (radius, radius * 0.97), 5.0, tint(0x6b3f14, 0.2))
        }
    }

    /// Fita adesiva, sempre um pouco amarela.
    pub(super) fn tape(&mut self, at: (f32, f32), size: (f32, f32), turn: f32) {
        self.slab(at, size, 0.0, turn, tint(0xd9c98e, 0.62))
    }

    fn paint(&mut self, clue: Clue, s: &Solutions) {
        let (_, text) = clue_text(clue, s);
        let line = |i: usize| text[i].as_str();
        use Face::{Hand, Type};
        match clue {
            Clue::Email => {
                self.slab((464.0, 360.0), (600.0, 704.0), 0.0, 0.0, tint(0xdedbcf, 1.0));
                for y in [246.0, 482.0] {
                    self.fill(164.0, y, 600.0, 2.0, tint(0x6a604c, 0.35));
                    self.fill(164.0, y + 2.0, 600.0, 5.0, tint(0xffffff, 0.35))
                }
                // A impressora está no fim do toner.
                for (x, w) in [(300.0, 26.0), (611.0, 9.0)] {
                    self.fill(x, 8.0, w, 704.0, tint(0xf4f1e6, 0.5))
                }
                self.write(Type, line(0), (204.0, 52.0), 520.0, 34.0, 38.0, BLACK);
                self.write(Type, "Assunto: senha do ponto", (204.0, 94.0), 520.0, 34.0, 38.0, BLACK);
                self.fill(204.0, 122.0, 520.0, 3.0, BLACK);
                self.write(Type, line(1), (204.0, 160.0), 520.0, 35.0, 44.0, BLACK);
                self.write(Hand, line(2), (196.0, 424.0), 540.0, 56.0, 62.0, PEN);
                self.stroke(&[(196.0, 372.0), (360.0, 366.0), (540.0, 374.0)], 4.0, PEN, 2.0);
                self.age(1.2)
            }
            Clue::Card => {
                // Fechado: a capa impressa, com os desenhos. O que escreveram está do outro lado.
                self.slab((464.0, 360.0), (420.0, 620.0), 6.0, 0.0, tint(0xb8505c, 1.0));
                for (x, y, r, color) in [
                    (348.0, 190.0, 58.0, 0xd8a33a),
                    (462.0, 140.0, 66.0, 0x3f7f8a),
                    (574.0, 206.0, 56.0, 0xcfc6a8),
                ] {
                    let string: Vec<(f32, f32)> = (0..=12)
                        .map(|i| {
                            let t = i as f32 / 12.0;
                            (x + (462.0 - x) * t * t, y + r + (414.0 - y - r) * t)
                        })
                        .collect();
                    self.stroke(&string, 3.0, tint(0x3a1a1c, 0.9), 1.0);
                    self.disc((x, y), r, tint(color, 1.0));
                    self.disc((x - r * 0.3, y - r * 0.35), r * 0.2, tint(0xffffff, 0.35))
                }
                for (y, w, color) in [(554.0, 250.0, 0xe6d3a0), (488.0, 190.0, 0x6a3420), (428.0, 130.0, 0xe6d3a0)] {
                    self.slab((464.0, y), (w, 62.0), 8.0, 0.0, tint(color, 1.0));
                    // O glacê escorre.
                    let drops = (w / 24.0) as usize;
                    for i in 0..drops {
                        let x = 464.0 - w * 0.5 + w * (i as f32 + 0.5) / drops as f32;
                        let long = 20.0 + 16.0 * ((i * 7 % 5) as f32 / 4.0);
                        self.slab((x, y - 31.0 + long * 0.5), (24.0, long), 11.0, 0.0, tint(0xc9707c, 1.0))
                    }
                }
                self.slab((464.0, 380.0), (10.0, 40.0), 3.0, 0.0, tint(0x8fb0b8, 1.0));
                self.slab((464.0, 352.0), (12.0, 20.0), 6.0, 0.0, tint(0xf0b030, 1.0));
                self.low_res((248, 44), (434, 634), 5);
                self.center(Type, line(0), (464.0, 632.0), 380.0, 56.0, tint(0xf6e6c4, 1.0));
                self.age(0.9)
            }
            Clue::Roster => {
                self.fill(24.0, 40.0, 880.0, 640.0, tint(0xc9cbbd, 1.0));
                self.fill(24.0, 40.0, 880.0, 84.0, tint(0x2c4a4c, 1.0));
                self.write(Type, line(0), (56.0, 84.0), 820.0, 44.0, 40.0, tint(0xdfe4d8, 1.0));
                let (left, column) = (220.0, 55.0);
                for (i, name) in MONTHS.iter().enumerate() {
                    let short: String = name.chars().take(3).collect();
                    self.center(Hand, &short, (left + column * (i as f32 + 0.5), 158.0), column, 40.0, BLACK)
                }
                for (row, entry) in text[1..].iter().enumerate() {
                    let (name, month) = entry.split_once(": ").unwrap_or((entry, ""));
                    let y = 190.0 + 92.0 * row as f32;
                    if row % 2 == 0 {
                        self.fill(40.0, y, 848.0, 92.0, tint(0xb3b8a8, 0.6))
                    }
                    self.write(Type, name, (52.0, y + 48.0), 166.0, 33.0, 40.0, BLACK);
                    let at = MONTHS.iter().position(|of| *of == month).unwrap_or(0) as f32;
                    // Marca-texto passado à mão, e a folga marcada com um X.
                    for k in 0..3 {
                        let y = y + 24.0 + 21.0 * k as f32;
                        let x = left + column * at;
                        self.stroke(&[(x + 4.0, y), (x + column - 4.0, y + 3.0)], 23.0, tint(0xe0b81c, 0.75), 2.0)
                    }
                    self.center(Hand, "X", (left + column * (at + 0.5), y + 46.0), column + 8.0, 70.0, RED)
                }
                for i in 0..=5 {
                    self.fill(40.0, 189.0 + 92.0 * i as f32, 848.0, 2.0, FADED)
                }
                for i in 0..=12 {
                    self.fill(left + column * i as f32, 136.0, 2.0, 514.0, FADED)
                }
                for (x, y) in [(40.0, 54.0), (888.0, 54.0), (42.0, 664.0), (886.0, 664.0)] {
                    self.disc((x + 3.0, y + 4.0), 11.0, tint(0x101010, 0.45));
                    self.disc((x, y), 10.0, RED);
                    self.disc((x - 3.0, y - 3.0), 3.0, tint(0xffc0b0, 0.8))
                }
                self.age(1.0)
            }
            Clue::Receipt => {
                // A via do recibo, tirada da prancheta, com o picote embaixo. A letra dela está atrás.
                self.slab((468.0, 392.0), (440.0, 580.0), 0.0, 1.4, tint(0xdcc985, 1.0));
                for i in 0..24 {
                    self.cut((258.0 + 19.0 * i as f32, 677.0 + 0.46 * i as f32), 9.0)
                }
                // Onde a presilha mordeu.
                self.glaze((464.0, 112.0), (240.0, 16.0), 4.0, 1.4, tint(0x5a4a2a, 0.3));
                self.center(Type, "RECIBO DE ENTREGA", (468.0, 150.0), 400.0, 38.0, tint(0x7a1f1a, 1.0));
                self.center(Type, "n. 0283", (590.0, 192.0), 160.0, 28.0, RED);
                self.fill(272.0, 216.0, 392.0, 2.0, FADED);
                let y = self.write(Type, line(0), (276.0, 256.0), 390.0, 34.0, 42.0, BLACK);
                self.write(Type, line(1), (276.0, y + 6.0), 390.0, 32.0, 42.0, BLACK);
                // A rubrica.
                let sign: Vec<(f32, f32)> =
                    (0..26).map(|i| (420.0 + 8.0 * i as f32, 594.0 + 26.0 * (i as f32 * 1.3).sin() * (1.0 - i as f32 / 40.0))).collect();
                self.stroke(&sign, 3.5, PEN, 2.0);
                self.fill(400.0, 628.0, 250.0, 2.0, FADED);
                self.age(1.3)
            }
            Clue::Tag => {
                // A frente do aparelho: portas, fita crepe com a letra de alguém e a chapinha do patrimônio.
                self.slab((464.0, 360.0), (900.0, 560.0), 12.0, 0.0, tint(0x2f3234, 1.0));
                self.slab((464.0, 100.0), (884.0, 26.0), 8.0, 0.0, tint(0x4a4e50, 1.0));
                for x in [40.0, 888.0] {
                    for y in [110.0, 610.0] {
                        self.disc((x, y), 13.0, tint(0x777b7c, 1.0));
                        self.stroke(&[(x - 8.0, y - 5.0), (x + 8.0, y + 5.0)], 3.0, tint(0x202020, 1.0), 0.0)
                    }
                }
                for port in 0..CABLES {
                    let x = 176.0 + 192.0 * port as f32;
                    self.slab((x, 200.0), (128.0, 110.0), 8.0, 0.0, tint(0x686c6e, 1.0));
                    self.slab((x, 206.0), (104.0, 84.0), 4.0, 0.0, tint(0x080808, 1.0));
                    for pin in 0..8 {
                        self.fill(x - 40.0 + 10.5 * pin as f32, 164.0, 5.0, 22.0, tint(0xa88a3a, 0.9))
                    }
                    self.slab((x, 254.0), (36.0, 18.0), 0.0, 0.0, tint(0x080808, 1.0));
                    let lamp = if port % 2 == 0 { 0x3fae4c } else { 0x2a3a2a };
                    self.disc((x + 54.0, 134.0), 7.0, tint(lamp, 1.0));
                    let turn = [1.5, -2.0, 0.8, -1.2][port];
                    self.slab((x, 330.0), (180.0, 92.0), 0.0, turn, tint(0xd8cc9c, 1.0));
                    let (name, service) = text[port + 1].split_once(": ").unwrap_or(("", ""));
                    self.center(Type, name, (x, 306.0), 170.0, 28.0, BLACK);
                    self.center(Hand, service, (x, 344.0), 170.0, 50.0, PEN)
                }
                self.slab((286.0, 510.0), (420.0, 180.0), 14.0, 0.0, tint(0xb9bdbb, 1.0));
                self.slab((286.0, 510.0), (404.0, 164.0), 10.0, 0.0, tint(0xd3d6d2, 1.0));
                self.center(Type, line(0), (286.0, 452.0), 390.0, 34.0, BLACK);
                let mut x = 116.0;
                while x < 452.0 {
                    let w = self.dice.range_f32(2.0, 9.0);
                    self.fill(x, 480.0, w, 86.0, BLACK);
                    x += w + self.dice.range_f32(3.0, 8.0)
                }
                self.tape((690.0, 508.0), (360.0, 150.0), -1.5);
                self.write(Hand, line(5), (524.0, 484.0), 330.0, 54.0, 58.0, BLACK);
                self.age(1.0)
            }
            Clue::Planner => {
                self.slab((464.0, 366.0), (912.0, 660.0), 20.0, 0.0, tint(0x4a1c18, 1.0));
                for side in [238.0, 690.0] {
                    self.slab((side, 362.0), (436.0, 624.0), 6.0, 0.0, tint(0xded3b0, 1.0));
                    for i in 0..12 {
                        self.fill(side - 200.0, 120.0 + 46.0 * i as f32, 400.0, 2.0, tint(0x5a7086, 0.45))
                    }
                }
                self.fill(62.0, 52.0, 2.0, 618.0, tint(0xb03a30, 0.5));
                for i in 0..15 {
                    let y = 74.0 + 41.0 * i as f32;
                    self.disc((444.0, y), 7.0, tint(0x1a1210, 1.0));
                    self.disc((484.0, y), 7.0, tint(0x1a1210, 1.0));
                    self.stroke(&[(444.0, y), (464.0, y - 9.0), (484.0, y)], 6.0, tint(0x9a9c9c, 1.0), 0.0)
                }
                self.write(Type, "PENDÊNCIAS", (76.0, 84.0), 340.0, 40.0, 40.0, tint(0x8a2a22, 1.0));
                let y = self.write(Hand, line(0), (78.0, 150.0), 350.0, 60.0, 62.0, PEN);
                self.write(Hand, line(5), (78.0, y + 60.0), 350.0, 50.0, 56.0, BLACK);
                for cable in 0..CABLES {
                    let y = 136.0 + 128.0 * cable as f32;
                    let (color, service) = text[cable + 1].split_once(": ").unwrap_or(("", ""));
                    self.slab((536.0, y + 8.0), (56.0, 74.0), 4.0, -4.0 + 3.0 * cable as f32, FADED);
                    self.slab((536.0, y + 8.0), (50.0, 68.0), 3.0, -4.0 + 3.0 * cable as f32, CABLE_INKS[cable]);
                    self.write(Hand, color, (580.0, y - 14.0), 300.0, 46.0, 40.0, BLACK);
                    self.write(Hand, service, (596.0, y + 34.0), 300.0, 62.0, 40.0, PEN);
                }
                self.age(1.2)
            }
            Clue::Badge => {
                let blue = tint(0x24396e, 1.0);
                self.slab((464.0, 396.0), (380.0, 592.0), 26.0, 0.0, tint(0xcfd2cc, 1.0));
                self.slab((464.0, 128.0), (74.0, 16.0), 8.0, 0.0, tint(0x181818, 1.0));
                // A presilha, sem a cordinha.
                self.slab((464.0, 104.0), (34.0, 60.0), 8.0, 0.0, tint(0xb9b4a4, 0.9));
                self.slab((464.0, 58.0), (62.0, 56.0), 10.0, 0.0, tint(0x7e8284, 1.0));
                self.slab((464.0, 50.0), (44.0, 20.0), 6.0, 0.0, tint(0xb6babb, 1.0));
                self.fill(276.0, 156.0, 376.0, 66.0, blue);
                self.center(Type, &names().company_long.to_uppercase(), (464.0, 192.0), 340.0, 42.0, tint(0xe6e8e2, 1.0));
                self.slab((464.0, 366.0), (236.0, 262.0), 4.0, 0.0, tint(0x7d8c94, 1.0));
                self.slab((464.0, 466.0), (196.0, 64.0), 26.0, 0.0, tint(0x2a3140, 1.0));
                self.fill(366.0, 470.0, 196.0, 27.0, tint(0x2a3140, 1.0));
                self.slab((464.0, 420.0), (44.0, 60.0), 8.0, 0.0, tint(0xa87a5c, 1.0));
                self.slab((464.0, 352.0), (104.0, 134.0), 48.0, 0.0, tint(0xbd8e6e, 1.0));
                self.slab((464.0, 300.0), (114.0, 54.0), 24.0, 0.0, tint(0x241a16, 1.0));
                // O flash pegou os olhos fechados.
                for x in [440.0, 488.0] {
                    self.stroke(&[(x - 12.0, 350.0), (x + 12.0, 351.0)], 4.0, tint(0x3a2418, 1.0), 0.5)
                }
                self.stroke(&[(446.0, 394.0), (482.0, 391.0)], 4.0, tint(0x6a3428, 1.0), 0.5);
                // A sombra do lado, as orelhas já no contorno, e a foto ruim de sempre.
                self.slab((500.0, 366.0), (34.0, 110.0), 17.0, 0.0, tint(0x5a3626, 0.35));
                self.slab((466.0, 372.0), (12.0, 30.0), 5.0, 0.0, tint(0x7a4a34, 0.5));
                self.low_res((346, 235), (236, 262), 6);
                self.center(Type, line(0), (464.0, 552.0), 350.0, 44.0, BLACK);
                self.center(Type, line(1), (464.0, 602.0), 350.0, 34.0, FADED);
                self.age(0.8)
            }
            Clue::WorkOrder => {
                self.slab((482.0, 372.0), (640.0, 676.0), 0.0, 2.4, tint(0xd2bd62, 1.0));
                self.slab((456.0, 358.0), (640.0, 690.0), 0.0, -0.6, tint(0xcf8f92, 1.0));
                let dark = tint(0x5a2430, 0.95);
                self.write(Type, "ORDEM DE SERVIÇO", (164.0, 50.0), 430.0, 35.0, 40.0, dark);
                self.write(Type, "VIA ROSA", (616.0, 50.0), 160.0, 28.0, 40.0, dark);
                for (y, h) in [(80.0, 70.0), (162.0, 230.0), (404.0, 214.0)] {
                    self.frame(156.0, y, 600.0, h, 3.0, dark)
                }
                self.write(Type, "Local", (166.0, 100.0), 90.0, 27.0, 24.0, dark);
                self.write(Hand, line(0), (250.0, 118.0), 490.0, 56.0, 40.0, PEN);
                self.write(Type, "Serviço", (166.0, 182.0), 130.0, 27.0, 24.0, dark);
                self.write(Hand, line(1), (170.0, 220.0), 574.0, 50.0, 50.0, PEN);
                self.write(Type, "Obs.", (166.0, 424.0), 90.0, 27.0, 24.0, dark);
                self.write(Hand, line(2), (170.0, 452.0), 574.0, 40.0, 38.0, PEN);
                self.write(Hand, line(3), (170.0, 542.0), 574.0, 40.0, 38.0, RED);
                self.fill(410.0, 680.0, 340.0, 2.0, dark);
                self.mug_ring((240.0, 650.0), 40.0);
                self.age(1.3)
            }
            Clue::Minutes => {
                self.slab((464.0, 360.0), (912.0, 684.0), 14.0, 0.0, tint(0x8b8f90, 1.0));
                self.slab((464.0, 360.0), (868.0, 640.0), 4.0, 0.0, tint(0xe3e8e6, 1.0));
                // O que se apagou com a mão continua lá.
                for (x, y, w, turn) in [(610.0, 220.0, 380.0, -8.0), (690.0, 470.0, 300.0, 12.0), (330.0, 590.0, 420.0, 4.0)] {
                    for k in 0..5 {
                        let off = 16.0 * k as f32;
                        self.slab((x, y + off), (w - off, 13.0), 6.0, turn, tint(0x7c8a92, 0.13))
                    }
                }
                self.write(Hand, line(0), (76.0, 98.0), 700.0, 84.0, 60.0, RED);
                self.stroke(&[(74.0, 142.0), (300.0, 136.0), (520.0, 144.0)], 6.0, RED, 3.0);
                for (i, booked) in text[1..].iter().enumerate() {
                    let (when, room) = booked.split_once(' ').unwrap_or(("", ""));
                    let y = 200.0 + 80.0 * i as f32;
                    self.write(Hand, when, (92.0, y), 190.0, 66.0, 40.0, tint(0x3a4048, 1.0));
                    self.write(Hand, room, (300.0, y), 400.0, 78.0, 40.0, BLACK);
                }
                self.slab((800.0, 560.0), (34.0, 210.0), 12.0, 24.0, tint(0xc9ccc8, 1.0));
                self.slab((772.0, 624.0), (38.0, 76.0), 12.0, 24.0, tint(0x15161a, 1.0));
                self.age(0.7)
            }
            Clue::Legend => {
                // Datilografado e plastificado, preso com fita no vidro.
                self.slab((464.0, 360.0), (880.0, 620.0), 10.0, 0.0, tint(0x9a9a88, 0.75));
                self.slab((464.0, 360.0), (836.0, 576.0), 4.0, 0.0, tint(0xc9b670, 1.0));
                self.center(Type, "QUADRO GERAL", (464.0, 112.0), 700.0, 48.0, tint(0x7a1f1a, 1.0));
                for (lever, entry) in text.iter().enumerate() {
                    let (number, room) = entry.split_once(": ").unwrap_or((entry, ""));
                    let (x, y) = (74.0 + 400.0 * (lever % 2) as f32, 160.0 + 158.0 * (lever / 2) as f32);
                    self.frame(x, y, 380.0, 142.0, 4.0, BLACK);
                    self.fill(x + 4.0, y + 4.0, 96.0, 134.0, tint(0x8c241c, 1.0));
                    self.center(Type, number, (x + 52.0, y + 74.0), 90.0, 92.0, tint(0xe8dcb0, 1.0));
                    self.write(Type, room, (x + 118.0, y + 74.0), 254.0, 46.0, 40.0, BLACK);
                }
                // O brilho do plástico.
                self.glaze((640.0, 330.0), (70.0, 900.0), 0.0, 32.0, tint(0xffffff, 0.07));
                self.glaze((740.0, 330.0), (24.0, 900.0), 0.0, 32.0, tint(0xffffff, 0.09));
                self.age(1.3);
                for (x, y, turn) in [(66.0, 70.0, -44.0), (862.0, 70.0, 44.0), (66.0, 650.0, 44.0), (862.0, 650.0, -44.0)] {
                    self.tape((x, y), (150.0, 50.0), turn)
                }
            }
            Clue::PostIt => {
                self.slab((476.0, 372.0), (560.0, 560.0), 4.0, -3.0, tint(0x000000, 0.4));
                self.slab((464.0, 356.0), (560.0, 560.0), 2.0, -3.0, tint(0xe0c03a, 1.0));
                // A faixa da cola.
                self.slab((452.0, 122.0), (556.0, 84.0), 0.0, -3.0, tint(0xb8962a, 0.35));
                let y = self.write(Hand, line(0), (218.0, 206.0), 480.0, 78.0, 80.0, BLACK);
                self.write(Hand, line(1), (222.0, y + 20.0), 440.0, 50.0, 54.0, PEN);
                self.age(0.9)
            }
            Clue::Photo => self.paint_photo(line(0)),
            Clue::Menu => {
                self.slab((464.0, 360.0), (880.0, 620.0), 0.0, 0.0, tint(0x35583a, 1.0));
                self.slab((464.0, 360.0), (816.0, 556.0), 0.0, 0.0, tint(0xd9cfa2, 1.0));
                self.frame(76.0, 100.0, 776.0, 520.0, 3.0, tint(0x35583a, 1.0));
                self.center(Hand, "Cardápio da semana", (464.0, 154.0), 720.0, 84.0, tint(0x7a2418, 1.0));
                for (i, entry) in text.iter().enumerate() {
                    self.write(Type, entry, (124.0, 250.0 + 74.0 * i as f32), 560.0, 39.0, 40.0, BLACK);
                }
                // Garfo e faca, de recorte.
                let grey = tint(0x5a5a50, 1.0);
                self.slab((742.0, 440.0), (14.0, 240.0), 6.0, 0.0, grey);
                for x in [722.0, 742.0, 762.0] {
                    self.slab((x, 300.0), (9.0, 86.0), 4.0, 0.0, grey)
                }
                self.slab((742.0, 346.0), (49.0, 16.0), 6.0, 0.0, grey);
                self.slab((806.0, 440.0), (16.0, 240.0), 6.0, 0.0, grey);
                self.slab((810.0, 310.0), (26.0, 120.0), 12.0, 0.0, grey);
                // Gordura.
                for (x, y, r) in [(560.0, 520.0, 74.0), (640.0, 230.0, 40.0), (250.0, 590.0, 50.0)] {
                    self.stain((x, y), r, tint(0x8a6a20, 0.035))
                }
                self.age(1.4)
            }
            Clue::Record => {
                self.slab((464.0, 360.0), (580.0, 700.0), 0.0, 0.7, tint(0xcdd2d0, 1.0));
                self.center(Type, "FICHA DE FUNCIONÁRIO", (464.0, 70.0), 540.0, 44.0, BLACK);
                self.frame(200.0, 110.0, 528.0, 560.0, 3.0, FADED);
                // A foto foi arrancada: ficou a cola, e o contorno mais claro.
                self.fill(224.0, 136.0, 168.0, 206.0, tint(0xe4e6e2, 1.0));
                for (x, y) in [(246.0, 158.0), (370.0, 156.0), (248.0, 322.0), (368.0, 318.0)] {
                    self.disc((x, y), 17.0, tint(0x9a7a3a, 0.55))
                }
                self.stroke(&[(236.0, 230.0), (300.0, 214.0), (384.0, 238.0)], 5.0, tint(0xf6f4ec, 0.9), 4.0);
                self.write(Type, "Nome:", (416.0, 164.0), 150.0, 34.0, 40.0, BLACK);
                // O nome, raspado até quase furar.
                for i in 0..26 {
                    let x = 420.0 + 11.0 * i as f32;
                    self.stroke(&[(x, 196.0), (x + 9.0, 236.0)], 7.0, tint(0x15110e, 0.93), 5.0)
                }
                self.stroke(&[(416.0, 214.0), (560.0, 210.0), (706.0, 218.0)], 18.0, tint(0x15110e, 0.9), 5.0);
                let mut y = 384.0;
                for entry in &text {
                    y = self.write(Type, entry, (222.0, y), 494.0, 29.0, 34.0, BLACK) + 18.0
                }
                self.age(1.3)
            }
            Clue::Inventory => {
                self.slab((464.0, 360.0), (900.0, 640.0), 0.0, 0.0, tint(0xc9cbbf, 1.0));
                self.fill(14.0, 40.0, 900.0, 84.0, tint(0x36444c, 1.0));
                self.write(Type, line(0), (56.0, 84.0), 700.0, 46.0, 40.0, tint(0xdfe4d8, 1.0));
                for (i, entry) in text[1..3].iter().enumerate() {
                    let y = 180.0 + 92.0 * i as f32;
                    self.write(Type, entry, (56.0, y), 820.0, 40.0, 44.0, BLACK);
                    self.fill(40.0, y + 44.0, 848.0, 2.0, FADED)
                }
                // Alguém passou marca-texto, e passou de novo.
                for y in [376.0, 430.0] {
                    self.stroke(&[(50.0, y), (460.0, y + 4.0), (850.0, y - 2.0)], 46.0, tint(0xe0b81c, 0.6), 3.0)
                }
                self.write(Type, line(3), (56.0, 376.0), 820.0, 40.0, 54.0, BLACK);
                for i in 0..3 {
                    self.fill(40.0, 500.0 + 56.0 * i as f32, 848.0, 2.0, FADED)
                }
                self.age(1.2)
            }
            Clue::Rite => {
                self.slab((464.0, 360.0), (600.0, 704.0), 0.0, -0.5, tint(0xdedbcf, 1.0));
                self.write(Type, line(0), (196.0, 52.0), 540.0, 26.0, 30.0, FADED);
                self.fill(196.0, 78.0, 536.0, 2.0, FADED);
                let red = tint(0x8a1410, 0.95);
                let mut y = 158.0;
                for entry in &text[1..5] {
                    // As palavras são da impressora; as barras, de uma mão.
                    let mut x = 200.0;
                    let parts: Vec<&str> = entry.split(" / ").collect();
                    for (i, part) in parts.iter().enumerate() {
                        self.write(Type, part, (x, y), 300.0, 31.0, 40.0, BLACK);
                        x += self.letters.width_of(Type, part, 31.0) + 14.0;
                        if i + 1 < parts.len() {
                            self.stroke(&[(x + 7.0, y - 34.0), (x - 3.0, y + 30.0)], 6.0, red, 2.0);
                            x += 16.0
                        }
                    }
                    // E um arco por cima, do começo ao fim do fôlego.
                    self.stroke(&[(202.0, y - 40.0), (330.0, y - 54.0), (x.min(730.0), y - 38.0)], 3.0, tint(0x8a1410, 0.6), 2.0);
                    y += 104.0
                }
                self.write(Hand, line(5), (330.0, 606.0), 330.0, 84.0, 60.0, red);
                self.stroke(&[(326.0, 648.0), (470.0, 640.0), (610.0, 650.0)], 7.0, red, 3.0);
                self.stroke(&[(332.0, 660.0), (480.0, 654.0), (604.0, 662.0)], 5.0, red, 3.0);
                self.age(1.3)
            }
            Clue::History => {
                self.slab((464.0, 360.0), (900.0, 640.0), 0.0, 0.0, tint(0xd6d9ce, 1.0));
                for i in 0..5 {
                    self.fill(60.0, 60.0 + 128.0 * i as f32, 808.0, 64.0, tint(0xa9bfb0, 0.5))
                }
                for i in 0..13 {
                    for x in [36.0, 892.0] {
                        self.cut((x, 64.0 + 49.0 * i as f32), 9.0)
                    }
                }
                self.write(Type, "TAREFA 0001", (80.0, 90.0), 500.0, 44.0, 40.0, BLACK);
                let y = self.write(Type, line(0), (80.0, 164.0), 760.0, 36.0, 46.0, BLACK);
                let y = self.write(Type, line(1), (80.0, y + 18.0), 760.0, 36.0, 46.0, BLACK);
                let y = self.write(Type, line(2), (80.0, y + 42.0), 760.0, 36.0, 46.0, BLACK);
                // Dali em diante a impressora não acompanha: as linhas caem umas sobre as outras.
                for i in 0..34 {
                    let at = (80.0 + 3.0 * (i % 5) as f32, y + 10.0 + 3.6 * i as f32);
                    let wide = 560.0 + 220.0 * self.dice.unit_f32();
                    self.fill(at.0, at.1, wide, 2.4, tint(0x24211f, 0.55))
                }
                self.write(Type, line(3), (80.0, 616.0), 760.0, 40.0, 40.0, BLACK);
                self.age(1.1)
            }
            Clue::Versions => {
                self.slab((464.0, 360.0), (600.0, 704.0), 0.0, 0.4, tint(0xd8d8cc, 1.0));
                self.write(Type, line(0), (204.0, 62.0), 520.0, 44.0, 40.0, BLACK);
                self.fill(204.0, 96.0, 520.0, 3.0, BLACK);
                for (i, entry) in text[1..=VERSIONS].iter().enumerate() {
                    let (name, when) = entry.split_once(' ').unwrap_or((entry, ""));
                    let y = 144.0 + 62.0 * i as f32;
                    self.write(Type, name, (214.0, y), 240.0, 42.0, 40.0, BLACK);
                    self.write(Type, when, (540.0, y), 180.0, 42.0, 40.0, BLACK);
                    self.fill(204.0, y + 30.0, 520.0, 2.0, FADED)
                }
                self.write(Hand, line(VERSIONS + 1), (210.0, 556.0), 520.0, 56.0, 58.0, PEN);
                self.age(1.0)
            }
            Clue::Napkin => {
                self.slab((486.0, 352.0), (580.0, 580.0), 6.0, 9.0, tint(0xb0aa9a, 1.0));
                self.slab((464.0, 364.0), (580.0, 580.0), 6.0, 2.0, tint(0xe0dccd, 1.0));
                // O gofrado das beiradas e as dobras.
                for i in 0..27 {
                    let k = 194.0 + 20.6 * i as f32;
                    for (x, y) in [(k, 96.0), (k, 632.0), (196.0, k - 100.0), (732.0, k - 100.0)] {
                        self.disc((x, y), 5.0, tint(0x9a9484, 0.45));
                        self.disc((x - 1.5, y - 1.5), 3.0, tint(0xffffff, 0.5))
                    }
                }
                self.fill(462.0, 84.0, 3.0, 560.0, tint(0x857f6e, 0.4));
                self.fill(184.0, 362.0, 560.0, 3.0, tint(0x857f6e, 0.4));
                self.mug_ring((610.0, 220.0), 96.0);
                let y = self.write(Hand, line(0), (226.0, 200.0), 470.0, 70.0, 76.0, tint(0x20242e, 0.92));
                self.write(Hand, line(1), (330.0, y + 30.0), 370.0, 70.0, 40.0, tint(0x20242e, 0.92));
                self.age(0.9)
            }
        }
    }

    /// Revelada em loja: gente estourada pelo flash, o fundo no escuro e a hora em laranja no canto.
    fn paint_photo(&mut self, when: &str) {
        self.slab((464.0, 360.0), (900.0, 690.0), 4.0, 0.0, tint(0xd8d5c8, 1.0));
        let (left, top, wide, tall) = (44.0, 44.0, 840.0, 540.0);
        self.fill(left, top, wide, tall, tint(0x1c1310, 1.0));
        // A parede do fundo, a faixa e as luzinhas.
        for i in 0..9 {
            self.slab((464.0, 250.0), (820.0 - 70.0 * i as f32, 400.0 - 36.0 * i as f32), 60.0, 0.0, tint(0x6a4424, 0.13))
        }
        for i in 0..14 {
            let x = 70.0 + 60.0 * i as f32;
            let y = 86.0 + 26.0 * (i as f32 * 0.9).sin();
            self.disc((x, y), 15.0, tint([0xc8402c, 0xd8a030, 0x3a8a5a][i % 3], 0.35));
            self.disc((x, y), 6.0, tint(0xffe6b0, 0.9))
        }
        let people = [
            (140.0, 262.0, 0x8a939c, 0x2a1c14, false),
            (292.0, 236.0, 0x7c2824, 0x120e0c, true),
            (452.0, 272.0, 0x33506c, 0x6a4a24, false),
            (614.0, 228.0, 0xa8a08c, 0x181210, true),
            (778.0, 258.0, 0x4c5a3c, 0x3a2416, false),
        ];
        for (i, (x, y, shirt, hair, hat)) in people.into_iter().enumerate() {
            let skin = [0xf2cfae, 0xc89a78, 0xf6d8bc, 0x9a6c50, 0xecc4a0][i];
            // A sombra dura do flash na parede.
            self.slab((x + 18.0, y + 6.0), (100.0, 128.0), 46.0, 0.0, tint(0x080404, 0.5));
            self.slab((x, y + 238.0), (178.0, 330.0), 56.0, 0.0, tint(shirt, 1.0));
            self.slab((x, y + 70.0), (40.0, 56.0), 8.0, 0.0, tint(skin, 0.92));
            self.slab((x, y - 26.0), (112.0, 96.0), 44.0, 0.0, tint(hair, 1.0));
            self.slab((x, y + 8.0), (94.0, 122.0), 43.0, 0.0, tint(skin, 1.0));
            self.slab((x, y - 42.0), (92.0, 34.0), 14.0, 0.0, tint(hair, 1.0));
            for eye in [-20.0, 20.0] {
                self.disc((x + eye, y), 6.0, tint(0x1a0c08, 1.0));
                // Olhos vermelhos.
                self.disc((x + eye, y), 2.6, tint(0xd83020, 1.0))
            }
            self.stroke(&[(x - 15.0, y + 38.0), (x + 15.0, y + 37.0)], 4.0, tint(0x6a2a20, 1.0), 1.0);
            if hat {
                for k in 0..22 {
                    let k = k as f32;
                    self.fill(x - 2.0 - k * 1.5, y - 122.0 + k * 3.2, 4.0 + k * 3.0, 4.0, tint(0xb88a20, 1.0))
                }
            }
            // O copo do brinde.
            if i % 2 == 1 {
                self.slab((x + 74.0, y + 104.0), (38.0, 62.0), 5.0, 6.0, tint(0xe8d8b0, 0.75));
                self.slab((x + 74.0, y + 144.0), (50.0, 34.0), 15.0, 6.0, tint(skin, 1.0))
            }
        }
        // O flash estourou no meio, e as pontas ficaram no escuro.
        self.stain((452.0, 300.0), 250.0, tint(0xfff0d0, 0.03));
        for i in 0..14 {
            let w = 10.0 * (i + 1) as f32;
            self.fill(left, top, w, tall, tint(0x080403, 0.07));
            self.fill(left + wide - w, top, w, tall, tint(0x080403, 0.07))
        }
        // O que passou da moldura.
        self.fill(left, top + tall, wide, 116.0, tint(0xd8d5c8, 1.0));
        self.low_res((44, 44), (840, 540), 7);
        self.age(0.8);
        for (off, color) in [(4.0, tint(0x3a0c00, 0.8)), (0.0, tint(0xff7a1c, 1.0))] {
            self.center(Face::Type, when, (780.0 + off, 540.0 + off), 200.0, 62.0, color)
        }
    }

    /// O verso: a mesma silhueta, o que estiver escrito atrás e a sujeira de cada um.
    fn paint_back(&mut self, clue: Clue, s: &Solutions, front: &Leaf) {
        let (_, text) = clue_text(clue, s);
        let line = |i: usize| text[i].as_str();
        use Face::{Hand, Type};
        let paper = match clue {
            Clue::Email | Clue::Record | Clue::Rite | Clue::Versions => 0xd3d1c6,
            Clue::Inventory | Clue::History => 0xc9cbbf,
            Clue::Card => 0xe2d5b4,
            Clue::Roster => 0xc2c4b6,
            Clue::Receipt => 0xd6c688,
            Clue::Tag => 0x2a2d2f,
            Clue::Planner => 0x4a1c18,
            Clue::Badge => 0xc6c9c3,
            Clue::WorkOrder => 0xd8a4a6,
            Clue::Minutes => 0x7f8384,
            Clue::Legend => 0xc2b27a,
            Clue::PostIt => 0xcdb23a,
            Clue::Photo => 0xcfccc0,
            Clue::Menu => 0xcfc59a,
            Clue::Napkin => 0xdad6c8,
        };
        self.behind(front, tint(paper, 1.0));
        match clue {
            Clue::Email => self.mug_ring((560.0, 300.0), 104.0),
            Clue::Card => {
                // O lado em que todos escreveram.
                self.center(Hand, line(1), (464.0, 128.0), 380.0, 116.0, tint(0x9c1f3a, 1.0));
                let y = self.write(Hand, line(2), (294.0, 236.0), 350.0, 70.0, 70.0, PEN);
                let y = self.write(Hand, line(3), (294.0, y + 14.0), 350.0, 52.0, 56.0, tint(0x1f6a33, 1.0));
                self.write(Hand, line(4), (302.0, y + 20.0), 340.0, 48.0, 52.0, tint(0x5a2a7a, 1.0));
            }
            Clue::Roster => {
                for (x, y) in [(40.0, 54.0), (888.0, 54.0), (42.0, 664.0), (886.0, 664.0)] {
                    self.disc((x, y), 6.0, tint(0x2a2a24, 0.8));
                    self.glaze((x, y), (40.0, 40.0), 20.0, 0.0, tint(0x6a5a3a, 0.15))
                }
            }
            Clue::Receipt => {
                // O relevo do que se bateu à máquina na frente, e a letra dela.
                for i in 0..3 {
                    self.glaze((464.0, 256.0 + 44.0 * i as f32), (360.0 - 60.0 * i as f32, 5.0), 2.0, -1.4, tint(0xffffff, 0.16))
                }
                self.write(Hand, line(2), (286.0, 420.0), 370.0, 66.0, 66.0, PEN);
            }
            Clue::Tag => {
                // As saídas de ar, os parafusos e a poeira.
                for i in 0..9 {
                    self.glaze((300.0, 250.0 + 24.0 * i as f32), (360.0, 10.0), 5.0, 0.0, tint(0x0c0d0e, 0.9))
                }
                for (x, y) in [(40.0, 110.0), (888.0, 110.0), (40.0, 610.0), (888.0, 610.0)] {
                    self.disc((x, y), 13.0, tint(0x777b7c, 1.0))
                }
                self.glaze((690.0, 380.0), (260.0, 150.0), 6.0, 0.0, tint(0xc8c8c0, 0.75));
                self.center(Type, "100-240V", (690.0, 360.0), 240.0, 34.0, BLACK);
                self.center(Type, "NAO ABRIR", (690.0, 404.0), 240.0, 30.0, RED);
                for (x, y, r) in [(250.0, 180.0, 150.0), (640.0, 560.0, 190.0), (160.0, 520.0, 110.0)] {
                    self.stain((x, y), r, tint(0x8a8474, 0.035))
                }
            }
            Clue::Planner => {
                // A capa: o couro falso gasto nos cantos e o ano em dourado.
                for (x, y) in [(30.0, 60.0), (898.0, 60.0), (30.0, 660.0), (898.0, 660.0)] {
                    self.stain((x, y), 70.0, tint(0x9a6a4a, 0.05))
                }
                self.glaze((464.0, 366.0), (26.0, 640.0), 6.0, 0.0, tint(0x2a0e0c, 0.7));
                self.center(Type, "AGENDA", (250.0, 330.0), 300.0, 60.0, tint(0xb89a4a, 0.9));
                self.glaze((250.0, 372.0), (200.0, 4.0), 0.0, 0.0, tint(0xb89a4a, 0.8));
            }
            Clue::Badge => {
                self.fill(276.0, 176.0, 376.0, 54.0, tint(0x1c1a18, 1.0));
                self.slab((464.0, 440.0), (330.0, 360.0), 0.0, 2.0, tint(0xddd2a4, 1.0));
                self.tape((464.0, 262.0), (150.0, 44.0), -2.0);
                self.write(Hand, line(2), (314.0, 320.0), 300.0, 54.0, 58.0, PEN);
            }
            Clue::WorkOrder => {
                // O carbono da via de cima, borrado e ao contrário.
                for (y, wide) in [(118.0, 380.0), (222.0, 520.0), (272.0, 470.0), (322.0, 500.0), (458.0, 510.0), (506.0, 440.0)] {
                    let points: Vec<(f32, f32)> = (0..=8).map(|i| (700.0 - wide * i as f32 / 8.0, y + 5.0 * (i as f32 * 2.1).sin())).collect();
                    self.stroke(&points, 9.0, tint(0x3a3a5a, 0.22), 3.0)
                }
                for (x, y, r) in [(380.0, 300.0, 120.0), (560.0, 520.0, 90.0)] {
                    self.stain((x, y), r, tint(0x3a3a5a, 0.03))
                }
            }
            Clue::Minutes => {
                // As costas do quadro: a chapa, as travessas e os dois ganchos.
                for y in [150.0, 570.0] {
                    self.glaze((464.0, y), (880.0, 26.0), 0.0, 0.0, tint(0x5a5e60, 1.0))
                }
                for x in [250.0, 678.0] {
                    self.glaze((x, 58.0), (60.0, 40.0), 6.0, 0.0, tint(0x2a2c2e, 1.0));
                    self.disc((x, 58.0), 9.0, tint(0x9a9e9f, 1.0))
                }
                self.glaze((720.0, 640.0), (200.0, 46.0), 0.0, 0.0, tint(0xd8d4c4, 0.9));
                self.center(Type, "SALA DE REUNIAO", (720.0, 640.0), 190.0, 22.0, BLACK);
            }
            Clue::Legend => {
                for (x, y, turn) in [(66.0, 70.0, 44.0), (862.0, 70.0, -44.0), (66.0, 650.0, -44.0), (862.0, 650.0, 44.0)] {
                    self.tape((x, y), (150.0, 50.0), turn)
                }
                self.glaze((300.0, 330.0), (70.0, 900.0), 0.0, -32.0, tint(0xffffff, 0.07));
            }
            Clue::PostIt => {
                // A faixa de cola, com o que grudou nela.
                self.glaze((476.0, 122.0), (556.0, 84.0), 0.0, 3.0, tint(0x8a7420, 0.5));
                for i in 0..40 {
                    let at = (210.0 + 13.0 * i as f32, 100.0 + 44.0 * self.dice.unit_f32());
                    let (long, turn) = (3.0 + 9.0 * self.dice.unit_f32(), 60.0 * self.dice.unit_f32());
                    self.glaze(at, (long, 2.0), 1.0, turn, tint(0x3a3426, 0.6))
                }
            }
            Clue::Photo => {
                // O papel da loja e a caneta de alguém.
                for i in 0..5 {
                    self.center(Type, "FOTO EXPRESSA", (240.0 + 110.0 * i as f32, 110.0 + 130.0 * i as f32), 400.0, 30.0, tint(0x8a8a80, 0.25))
                }
                self.write(Hand, line(1), (150.0, 330.0), 640.0, 66.0, 70.0, PEN);
                self.tape((464.0, 40.0), (190.0, 60.0), -3.0);
            }
            Clue::Menu => {
                for (x, y, r) in [(368.0, 520.0, 74.0), (288.0, 230.0, 40.0), (678.0, 590.0, 50.0), (600.0, 300.0, 90.0)] {
                    self.stain((x, y), r, tint(0x8a6a20, 0.04))
                }
            }
            Clue::Record => {
                // Onde rasparam o nome, o papel cedeu.
                self.glaze((364.0, 216.0), (300.0, 34.0), 8.0, 0.0, tint(0x4a4038, 0.4));
                self.center(Type, "ARQUIVO MORTO", (464.0, 520.0), 500.0, 50.0, tint(0x8a1f1a, 0.6));
            }
            Clue::Inventory => {
                for (x, y) in [(60.0, 70.0), (868.0, 70.0)] {
                    self.tape((x, y), (140.0, 46.0), 0.0)
                }
            }
            Clue::Rite => {
                // A caneta apertou tanto que marcou do outro lado.
                for i in 0..4 {
                    let y = 158.0 + 104.0 * i as f32;
                    self.glaze((500.0 - 14.0 * i as f32, y), (5.0, 66.0), 2.0, -9.0, tint(0x6a5a50, 0.5))
                }
            }
            Clue::History => {
                for i in 0..5 {
                    self.glaze((464.0, 92.0 + 128.0 * i as f32), (800.0, 60.0), 0.0, 0.0, tint(0xa9bfb0, 0.18))
                }
            }
            Clue::Versions => self.mug_ring((380.0, 460.0), 92.0),
            Clue::Napkin => {
                // A tinta que atravessou.
                for row in 0..3 {
                    let y = 214.0 + 76.0 * row as f32;
                    let points: Vec<(f32, f32)> = (0..=10).map(|i| (700.0 - 44.0 * i as f32, y + 7.0 * (i as f32 * 1.7 + row as f32).sin())).collect();
                    self.stroke(&points, 12.0, tint(0x20242e, 0.1), 4.0)
                }
                self.fill(462.0, 84.0, 3.0, 560.0, tint(0x857f6e, 0.4));
                self.fill(184.0, 362.0, 560.0, 3.0, tint(0x857f6e, 0.4));
            }
        }
        self.age(1.1)
    }
}

/// O objeto pintado, frente e verso, e o que saiu errado na escrita dele.
pub(super) fn painted(letters: &Letters, clue: Clue, s: &Solutions) -> (Leaf, Leaf, Vec<String>) {
    let size = (CANVAS.0 as usize, CANVAS.1 as usize);
    let mut front = Easel::on(letters, size, 900 + clue as u64);
    front.paint(clue, s);
    let mut back = Easel::on(letters, size, 950 + clue as u64);
    back.paint_back(clue, s, &front.leaf);
    front.faults.extend(back.faults);
    (front.leaf, back.leaf, front.faults)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheets_every_word_of_every_object_is_written_and_fits_on_both_sides() {
        let letters = Letters::read().expect("as letras fazem parte do programa");
        for seed in [1, 2, 3] {
            let s = Solutions::draw(seed);
            for clue in CLUES {
                let (front, back, faults) = painted(&letters, clue, &s);
                assert!(faults.is_empty(), "{clue:?} semente {seed}: {faults:?}");
                let solid = |leaf: &Leaf| leaf.pixels.iter().filter(|p| p[3] > 0.5).count();
                assert!(solid(&front) > 150_000, "{clue:?} quase vazio");
                // O verso tem a silhueta da frente, vista por trás.
                assert!(solid(&back).abs_diff(solid(&front)) < 20_000, "{clue:?}: o verso não é do tamanho da frente");
                let (width, row) = (front.width, 360 * front.width);
                let edge = |leaf: &Leaf, mut columns: Box<dyn Iterator<Item = usize>>| columns.find(|x| leaf.pixels[row + x][3] > 0.5);
                let left = edge(&front, Box::new(0..width)).expect("há papel");
                let right = edge(&back, Box::new((0..width).rev())).expect("há verso");
                assert!((width - 1 - right).abs_diff(left) <= 2, "{clue:?}: o verso não está espelhado")
            }
        }
    }
}
