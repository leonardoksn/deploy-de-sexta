//! O rebaixamento das figuras pintadas em memória: painéis, papéis e planta vão à placa na grade grossa do andar,
//! com quinze bits de cor, pontilhado e nenhuma beirada macia, como as telas em 2D dos jogos da época.
//!
//! Quem pinta não precisa saber disto. A figura entra inteira por `figure`; só ao desenhar se sabe quantos pontos
//! da imagem ela ocupa, e aí `on_grid`, chamada por `rl::draw_texture`, a troca pela versão desse tamanho.

use super::rl::{self, Owner, Rect, Texture};
use crate::prelude::*;
use std::cell::RefCell;

/// Tons por canal, menos um: cinco bits, como na imagem do andar.
const STEPS: f32 = 31.0;
/// O mesmo pontilhado de 4 por 4 que a imagem do andar usa.
const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
/// Quanto cada ponto se afasta dos vizinhos: devolve às letras o contraste que a média tira.
const CRISP: f32 = 0.7;
/// Os números daqui em diante são das figuras, e não de texturas da placa.
const FIRST: u32 = 1 << 30;
/// Com menos pontos do que isto, abrir outras linhas de execução custa mais do que a conta.
const WORTH_SHARING: usize = 64 * 64;
/// Tamanhos diferentes que se guardam de uma mesma figura. Passando disso, serve o mais parecido.
const SIZES: usize = 24;

struct Figure {
    id: u32,
    owner: Owner,
    width: usize,
    pixels: Vec<[u8; 4]>,
    /// As versões já feitas, pelo tamanho em pontos da imagem.
    made: Vec<Texture>,
}

thread_local! {
    static FIGURES: RefCell<(u32, Vec<Figure>)> = const { RefCell::new((FIRST, Vec::new())) };
}

/// Uma figura pintada em memória, no tamanho em que foi pintada. É do dono do momento.
pub fn figure(pixels: &[[u8; 4]], width: usize) -> Texture {
    FIGURES.with_borrow_mut(|(last, all)| {
        *last += 1;
        all.push(Figure { id: *last, owner: rl::owner(), width, pixels: pixels.to_vec(), made: Vec::new() });
        rl::named(*last, width as i32, (pixels.len() / width) as i32)
    })
}

/// Ninguém mais usa as figuras deste dono. As versões delas saem da placa por `rl::release`.
pub fn forget(owner: Owner) {
    FIGURES.with_borrow_mut(|(_, all)| all.retain(|figure| figure.owner != owner))
}

/// O que desenhar no lugar disto: uma figura vira a versão dela na grade, com os cantos em pontos inteiros. Uma
/// textura comum passa sem mudar.
pub fn on_grid(texture: Texture, from: Rect, to: Rect) -> (Texture, Rect, Rect) {
    if texture.id < FIRST || from.width <= 0.0 || from.height <= 0.0 {
        return (texture, from, to);
    }
    let (across, down) = (to.width / from.width, to.height / from.height);
    let size = |length: i32, by: f32| ((length as f32 * by).round() as i32).clamp(1, length.max(1));
    let (width, height) = (size(texture.width, across), size(texture.height, down));
    let small = FIGURES.with_borrow_mut(|(_, all)| {
        let figure = all.iter_mut().find(|figure| figure.id == texture.id)?;
        let near = figure.made.iter().min_by_key(|made| (made.width - width).abs() + (made.height - height).abs()).copied();
        if let Some(made) = near.filter(|made| (made.width, made.height) == (width, height) || figure.made.len() >= SIZES) {
            return Some(made);
        }
        let mut pixels = lowered(&figure.pixels, figure.width, (width as usize, height as usize));
        let made = rl::owned_by(figure.owner, || rl::grid_texture_from(&mut pixels, width as usize));
        figure.made.push(made);
        Some(made)
    });
    let Some(small) = small else { return (texture, from, to) };
    let whole = |at: f32| (at + 0.5).floor();
    let (across, down) = (small.width as f32 / texture.width as f32, small.height as f32 / texture.height as f32);
    let to = Rect { x: whole(to.x), y: whole(to.y), width: whole(to.width).max(1.0), height: whole(to.height).max(1.0) };
    // Um ponto da figura em cada ponto da imagem; só estica quando o tamanho exato não existe.
    let long = |length: f32, by: f32, to: f32| if (length * by - to).abs() < 1.5 { to } else { length * by };
    let (width, height) = (long(from.width, across, to.width), long(from.height, down, to.height));
    let from = Rect { x: whole(from.x * across), y: whole(from.y * down), width, height };
    (small, from, to)
}

/// A figura em menos pontos: a média de cada um, um pouco mais de contraste, e cor e beirada em degraus.
pub fn lowered(pixels: &[[u8; 4]], width: usize, (to_width, to_height): (usize, usize)) -> Vec<[u8; 4]> {
    let height = pixels.len() / width;
    let (across, down) = (width as f32 / to_width as f32, height as f32 / to_height as f32);
    let is_shared = to_width * to_height >= WORTH_SHARING;
    // Cor já multiplicada pelo quanto cobre.
    let mean: Vec<[f32; 4]> = in_rows_of(is_shared, to_height, |row| {
        let (top, foot) = (row as f32 * down, (row + 1) as f32 * down);
        let line = (0..to_width).map(|column| {
            let (left, right) = (column as f32 * across, (column + 1) as f32 * across);
            let (mut sum, mut weight) = ([0.0; 4], 0.0);
            for y in top as usize..(foot.ceil() as usize).min(height) {
                let tall = foot.min(y as f32 + 1.0) - top.max(y as f32);
                for x in left as usize..(right.ceil() as usize).min(width) {
                    let part = tall * (right.min(x as f32 + 1.0) - left.max(x as f32));
                    let p = pixels[y * width + x].map(|level| f32::from(level) / 255.0);
                    for k in 0..3 {
                        sum[k] += p[k] * p[3] * part
                    }
                    sum[3] += p[3] * part;
                    weight += part
                }
            }
            sum.map(|level| level / weight.max(0.0001))
        });
        line.collect::<Vec<_>>()
    });
    let is_smaller = to_width < width;
    let at = |column: i32, row: i32| {
        mean[row.clamp(0, to_height as i32 - 1) as usize * to_width + column.clamp(0, to_width as i32 - 1) as usize]
    };
    let one = |i: usize| {
        let (column, row) = ((i % to_width) as i32, (i / to_width) as i32);
        let p = mean[i];
        let threshold = (BAYER[((row & 3) * 4 + (column & 3)) as usize] + 0.5) / 16.0;
        let around = [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(x, y)| at(column + x, row + y));
        // Um ponto existe ou não existe: a sombra e o clarão viram trama, e a beirada, um degrau limpo.
        let (least, most) = around.iter().fold((p[3], p[3]), |(lo, hi), q| (lo.min(q[3]), hi.max(q[3])));
        let needed = if most - least > 0.45 { 0.5 } else { 0.08 + 0.54 * threshold };
        if p[3] <= needed {
            return [0; 4];
        }
        let level = |k: usize| {
            let own = p[k] / p[3];
            // Só os vizinhos que também são da figura contam.
            let (sum, count) = around.iter().filter(|q| q[3] > 0.5).fold((0.0, 0.0), |(s, n), q| (s + q[k] / q[3], n + 1.0));
            let own = if is_smaller && count > 0.0 { own + (own - sum / count) * CRISP } else { own };
            ((own.clamp(0.0, 1.0) * STEPS + threshold).floor().min(STEPS) * 255.0 / STEPS) as u8
        };
        [level(0), level(1), level(2), 255]
    };
    in_rows_of(is_shared, to_height, |row| (row * to_width..(row + 1) * to_width).map(one).collect())
}

fn in_rows_of<T: Clone + Send>(is_shared: bool, rows: usize, row: impl Fn(usize) -> Vec<T> + Sync) -> Vec<T> {
    if is_shared { in_parallel(rows, row).concat() } else { (0..rows).flat_map(row).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coarse_what_is_lowered_has_fifteen_bits_and_no_soft_edge() {
        let pixels: Vec<[u8; 4]> =
            (0..240 * 120).map(|i| [(i % 240) as u8, (i / 240) as u8, 90, ((i % 240) * 255 / 239) as u8]).collect();
        let small = lowered(&pixels, 240, (80, 40));
        assert_eq!(small.len(), 80 * 40);
        let is_step = |level: u8| (0..32).any(|step| (step as f32 * 255.0 / 31.0) as u8 == level);
        for p in &small {
            assert!(p[3] == 0 || p[3] == 255);
            assert!(p[..3].iter().all(|level| is_step(*level)), "{p:?}")
        }
        // Meio transparente é trama: uns pontos sim, outros não.
        let middle: Vec<u8> = small.iter().skip(38).step_by(80).map(|p| p[3]).collect();
        assert!(middle.contains(&0) && middle.contains(&255))
    }
}
