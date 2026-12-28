//! Tinta sobre papel, pintada na memória: traços com tremor de mão, laços, rabiscos e letras. A placa de vídeo só
//! recebe a figura pronta.

use super::rl::Image;
use crate::prelude::*;

/// Vermelho, verde e azul de 0 a 1, e quanto cobre.
pub type Tint = [f32; 4];

/// `0xrrggbb`.
pub const fn tint(code: u32, cover: f32) -> Tint {
    [(code >> 16 & 255) as f32 / 255.0, (code >> 8 & 255) as f32 / 255.0, (code & 255) as f32 / 255.0, cover]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face {
    /// A letra do jogador.
    Hand,
    /// A máquina de escrever do impresso.
    Type,
}

#[derive(Clone, Copy)]
struct Stamp {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    left: f32,
    top: f32,
    advance: f32,
}

/// As letras das duas fontes, prontas para carimbar.
pub struct Letters {
    picture: Image,
    /// O tamanho em que cada fonte foi desenhada, e as letras dela.
    faces: [(f32, Vec<(char, Stamp)>); 2],
}

impl Letters {
    /// `None` se a figura não puder ser lida.
    pub fn read() -> Option<Letters> {
        let picture = Image::from_png(include_bytes!("../../../assets/fonts/papel/letras.png"))?;
        let mut faces = [(1.0, Vec::new()), (1.0, Vec::new())];
        for line in include_str!("../../../assets/fonts/papel/letras.txt").lines() {
            let words: Vec<&str> = line.split(' ').collect();
            if let ["font", name, size] = words[..] {
                faces[usize::from(name == "type")].0 = size.parse().ok()?;
                continue;
            }
            let n: Vec<f32> = words[1..].iter().filter_map(|word| word.parse().ok()).collect();
            let [code, x, y, width, height, left, top, advance] = n[..] else { return None };
            let sign = char::from_u32(code as u32)?;
            faces[usize::from(words[0] == "type")].1.push((sign, Stamp { x, y, width, height, left, top, advance }));
        }
        Some(Letters { picture, faces })
    }

    fn stamp(&self, face: Face, sign: char) -> Option<Stamp> {
        self.faces[face as usize].1.iter().find(|(of, _)| *of == sign).map(|(_, stamp)| *stamp)
    }

    #[cfg(test)]
    pub fn has(&self, face: Face, sign: char) -> bool {
        self.stamp(face, sign).is_some()
    }

    pub fn width_of(&self, face: Face, text: &str, size: f32) -> f32 {
        let scale = size / self.faces[face as usize].0;
        text.chars().filter_map(|sign| self.stamp(face, sign)).map(|stamp| stamp.advance * scale).sum()
    }

    /// Quanto da letra há num ponto da figura, entre os pixels.
    fn cover(&self, x: f32, y: f32) -> f32 {
        let (wide, pixels) = (self.picture.width(), self.picture.pixels());
        let (x, y) = (x - 0.5, y - 0.5);
        let (left, top) = (x.floor(), y.floor());
        let at = |dx: f32, dy: f32| {
            let (x, y) = (left + dx, top + dy);
            if x < 0.0 || y < 0.0 || x >= wide as f32 {
                return 0.0;
            }
            pixels.get(y as usize * wide + x as usize).map_or(0.0, |p| f32::from(p[3]) / 255.0)
        };
        let (u, v) = (x - left, y - top);
        (at(0.0, 0.0) * (1.0 - u) + at(1.0, 0.0) * u) * (1.0 - v) + (at(0.0, 1.0) * (1.0 - u) + at(1.0, 1.0) * u) * v
    }
}

/// Até `a` para um lado ou para o outro.
pub fn shake(dice: &mut Rng, a: f32) -> f32 {
    dice.range_f32(-a, a)
}

/// Uma folha transparente em que se escreve.
pub struct Leaf {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Tint>,
    /// Quanto o traço de agora cobre: onde ele cruza a si mesmo, a tinta não dobra.
    wet: Vec<f32>,
}

impl Leaf {
    pub fn new(width: usize, height: usize) -> Leaf {
        Leaf { width, height, pixels: vec![[0.0; 4]; width * height], wet: vec![0.0; width * height] }
    }

    /// As colunas e as linhas em volta de um pedaço da folha.
    fn around(&self, lo: (f32, f32), hi: (f32, f32)) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let range =
            |lo: f32, hi: f32, most: usize| (lo.floor().max(0.0) as usize).min(most)..(hi.ceil().max(0.0) as usize).min(most);
        (range(lo.0, hi.0, self.width), range(lo.1, hi.1, self.height))
    }

    fn put(&mut self, i: usize, color: Tint, cover: f32) {
        let part = color[3] * cover;
        let under = self.pixels[i];
        let all = part + under[3] * (1.0 - part);
        if all > 0.0 {
            let mix = |k: usize| (color[k] * part + under[k] * under[3] * (1.0 - part)) / all;
            self.pixels[i] = [mix(0), mix(1), mix(2), all]
        }
    }

    /// Uma linha por todos os pontos, sem tremor nenhum.
    fn line(&mut self, points: &[(f32, f32, f32)], color: Tint) {
        let mut edge = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for pair in points.windows(2) {
            let ((ax, ay, aw), (bx, by, bw)) = (pair[0], pair[1]);
            let reach = aw.max(bw) * 0.5 + 1.0;
            let (lo, hi) = ((ax.min(bx) - reach, ay.min(by) - reach), (ax.max(bx) + reach, ay.max(by) + reach));
            edge = ((edge.0.0.min(lo.0), edge.0.1.min(lo.1)), (edge.1.0.max(hi.0), edge.1.1.max(hi.1)));
            let (dx, dy) = (bx - ax, by - ay);
            let long = (dx * dx + dy * dy).max(0.0001);
            let (columns, rows) = self.around(lo, hi);
            for row in rows {
                for column in columns.clone() {
                    let (x, y) = (column as f32 + 0.5 - ax, row as f32 + 0.5 - ay);
                    let t = ((x * dx + y * dy) / long).clamp(0.0, 1.0);
                    let off = (x - dx * t).hypot(y - dy * t);
                    let cover = ((aw + (bw - aw) * t) * 0.5 + 0.5 - off).clamp(0.0, 1.0);
                    let wet = &mut self.wet[row * self.width + column];
                    *wet = wet.max(cover)
                }
            }
        }
        let (columns, rows) = self.around(edge.0, edge.1);
        for row in rows {
            for column in columns.clone() {
                let i = row * self.width + column;
                let cover = std::mem::take(&mut self.wet[i]);
                if cover > 0.0 {
                    self.put(i, color, cover)
                }
            }
        }
    }

    /// Traço de mão: segue o caminho com tremor `wob` e com a pressão mudando um pouco.
    pub fn stroke(&mut self, dice: &mut Rng, points: &[(f32, f32)], width: f32, color: Tint, wob: f32) {
        let width = width * (1.0 + shake(dice, 0.12));
        let Some(&(x, y)) = points.first() else { return };
        let mut path = vec![(x + shake(dice, wob), y + shake(dice, wob), width)];
        for pair in points.windows(2) {
            let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
            let steps = (((bx - ax).hypot(by - ay) / 34.0) as usize).max(1);
            for k in 1..=steps {
                let t = k as f32 / steps as f32;
                let press = width * (1.0 + shake(dice, 0.1));
                path.push((ax + (bx - ax) * t + shake(dice, wob), ay + (by - ay) * t + shake(dice, wob), press))
            }
        }
        self.line(&path, color)
    }

    /// Um laço à mão, que passa um pouco do ponto em que começou.
    pub fn ring(&mut self, dice: &mut Rng, (x, y): (f32, f32), (rx, ry): (f32, f32), width: f32, color: Tint) {
        let start = dice.unit_f32() * 6.0;
        let points: Vec<(f32, f32)> = (0..=34)
            .map(|i| {
                let (sin, cos) = (start + i as f32 / 28.0 * TAU).sin_cos();
                let k = 1.0 + i as f32 * 0.004 + shake(dice, 0.025);
                (x + cos * rx * k, y + sin * ry * k - i as f32 * 0.15)
            })
            .collect();
        self.stroke(dice, &points, width, color, 0.8)
    }

    /// Uma letra, com o meio dela em (x, y), girada.
    #[allow(clippy::too_many_arguments)]
    fn letter(&mut self, letters: &Letters, stamp: Stamp, scale: f32, (x, y): (f32, f32), turn: f32, color: Tint) {
        let (sin, cos) = turn.sin_cos();
        // Do meio do avanço, na linha do meio, até o meio da tinta.
        let (ox, oy) = ((stamp.left + (stamp.width - stamp.advance) * 0.5) * scale, (stamp.top + stamp.height * 0.5) * scale);
        let (x, y) = (x + ox * cos - oy * sin, y + ox * sin + oy * cos);
        let reach = stamp.width.hypot(stamp.height) * scale * 0.5 + 1.5;
        let (columns, rows) = self.around((x - reach, y - reach), (x + reach, y + reach));
        for row in rows {
            for column in columns.clone() {
                // Quatro amostras por pixel: as letras são carimbadas menores do que foram desenhadas.
                let mut cover = 0.0;
                for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (px, py) = (column as f32 + dx - x, row as f32 + dy - y);
                    let u = (px * cos + py * sin) / scale + stamp.width * 0.5;
                    let v = (py * cos - px * sin) / scale + stamp.height * 0.5;
                    if u > -1.0 && v > -1.0 && u < stamp.width + 1.0 && v < stamp.height + 1.0 {
                        cover += letters.cover(stamp.x + u, stamp.y + v) * 0.25
                    }
                }
                if cover > 0.0 {
                    self.put(row * self.width + column, color, cover)
                }
            }
        }
    }

    /// À mão, letra por letra, cada uma um pouco fora da linha. `x` é o meio do texto.
    pub fn hand(&mut self, letters: &Letters, dice: &mut Rng, text: &str, (x, y): (f32, f32), size: f32, color: Tint) {
        let scale = size / letters.faces[Face::Hand as usize].0;
        let tilt = shake(dice, 0.035);
        let mut at = -letters.width_of(Face::Hand, text, size) * 0.5;
        for stamp in text.chars().filter_map(|sign| letters.stamp(Face::Hand, sign)) {
            let wide = stamp.advance * scale;
            let middle = at + wide * 0.5;
            let place = (x + middle, y + middle * tilt + shake(dice, 1.3));
            self.letter(letters, stamp, scale, place, shake(dice, 0.06), color);
            at += wide
        }
    }

    /// Impresso, reto. `(x, y)` é o meio do texto; `up` o escreve de baixo para cima.
    pub fn print(&mut self, letters: &Letters, text: &str, (x, y): (f32, f32), size: f32, up: bool, color: Tint) {
        let scale = size / letters.faces[Face::Type as usize].0;
        let mut at = -letters.width_of(Face::Type, text, size) * 0.5;
        for stamp in text.chars().filter_map(|sign| letters.stamp(Face::Type, sign)) {
            let wide = stamp.advance * scale;
            let middle = at + wide * 0.5;
            let (place, turn) = if up { ((x, y - middle), -PI * 0.5) } else { ((x + middle, y), 0.0) };
            self.letter(letters, stamp, scale, place, turn, color);
            at += wide
        }
    }

    /// Falhas da tinta: pontos em que ela sai quase toda.
    pub fn wear(&mut self, dice: &mut Rng, count: usize, side: f32, covers: [f32; 2]) {
        for _ in 0..count {
            let (x, y) = (dice.unit_f32() * self.width as f32, dice.unit_f32() * self.height as f32);
            let (w, h) = (side * dice.unit_f32() + 0.5, side * dice.unit_f32() + 0.5);
            let cover = covers[dice.below(2)];
            let (columns, rows) = self.around((x, y), (x + w, y + h));
            for row in rows {
                for column in columns.clone() {
                    self.pixels[row * self.width + column][3] *= 1.0 - cover
                }
            }
        }
    }
}
