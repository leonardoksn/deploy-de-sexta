//! Os corpos, as texturas e os movimentos dos gráficos no Alto, de `rust/src/high`. Quem desenha
//! com eles é o Bevy.

#[path = "../../../rust/src/high/bodies.rs"]
mod bodies;
#[cfg(test)]
#[path = "../../../rust/src/high/bodies_tests.rs"]
mod bodies_tests;
#[path = "../../../rust/src/high/details.rs"]
mod details;
#[path = "../../../rust/src/high/dynamics.rs"]
mod dynamics;
#[path = "../../../rust/src/high/textures.rs"]
mod textures;

use crate::prelude::{Font, Loading, PackedVertex, Vec3, v3};

pub use bodies::*;
pub use dynamics::*;
pub use textures::*;

/// Guarda as texturas pintadas, para quem desenha mandá-las à placa.
pub mod gl {
    use std::cell::RefCell;

    thread_local! {
        static PAINTED: RefCell<Vec<[u8; 4]>> = const { RefCell::new(Vec::new()) };
    }

    pub fn layers(side: usize, count: usize) -> u32 {
        PAINTED.set(vec![[0; 4]; side * side * count]);
        1
    }

    pub fn fill_layer(_: u32, side: usize, layer: usize, pixels: &[[u8; 4]]) {
        let size = side * side;
        PAINTED.with_borrow_mut(|all| all[layer * size..][..size].copy_from_slice(pixels))
    }

    pub fn finish_layers(_: u32) {}

    /// Quem desenha já lê as figuras entre um pixel e outro.
    pub fn filter(_: u32, _: bool) {}

    pub fn take() -> Vec<[u8; 4]> {
        PAINTED.take()
    }
}

/// Todas as texturas, quadradas e uma atrás da outra.
pub struct Sheet {
    pub side: usize,
    pub pixels: Vec<[u8; 4]>,
}

impl Sheet {
    /// Leva um ou dois segundos: são dezenas de pinturas. `None` se a fonte não puder ser lida.
    pub fn paint(font: &Font, show: &mut dyn FnMut(f32)) -> Option<Sheet> {
        fine_sheet(font, &mut Loading::new(show), 1.0)?;
        let pixels = gl::take();
        let side = (pixels.len() / (T_ALIVE as usize + 1)).isqrt();
        Some(Sheet { side, pixels })
    }

    pub fn tile(&self, tile: u32) -> &[[u8; 4]] {
        let size = self.side * self.side;
        &self.pixels[tile as usize * size..][..size]
    }
}

/// Onde cada ponto do corpo em movimento está agora, e para onde ele olha.
pub fn posed(living: &Living) -> impl Iterator<Item = (Vec3, Vec3)> {
    /// `PackedVertex` como ele é na memória: só o lugar tem uma função para ler.
    #[repr(C)]
    struct Bare {
        at: [f32; 3],
        normal: [i8; 4],
        _rest: [u32; 6],
    }
    const { assert!(size_of::<Bare>() == size_of::<PackedVertex>() && align_of::<Bare>() == align_of::<PackedVertex>()) }
    let all = living.vertices();
    // SAFETY: os dois são `repr(C)`, começam com os mesmos campos e têm o mesmo tamanho, conferido acima; o
    // que sobra são bytes comuns, válidos como `u32`.
    let bare = unsafe { std::slice::from_raw_parts(all.as_ptr().cast::<Bare>(), all.len()) };
    bare.iter().map(|b| {
        let [x, y, z] = [b.normal[0], b.normal[1], b.normal[2]].map(|n| f32::from(n) / 127.0);
        (v3(b.at[0], b.at[1], b.at[2]), v3(x, y, z))
    })
}
