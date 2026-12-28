//! O jogo sem motor: regras, andar, pessoas, falas, telas e som.
//!
//! Quase tudo aqui é o código de `rust/src`, compilado sem cópia. Só três partes são outras: `gfx/rl.rs` e
//! `high.rs`, que anotam em vez de chamar a raylib e o OpenGL; e `game/window.rs`, com `gfx/screens.rs`, que
//! deixa a janela para quem usa este pacote.

#[path = "../../../rust/src/audio/mod.rs"]
pub mod audio;
pub mod game;
pub mod gfx;
pub mod high;
#[path = "../../../rust/src/math.rs"]
pub mod math;
#[path = "../../../rust/src/names.rs"]
pub mod names;
#[cfg(test)]
#[path = "../../../rust/src/names_tests.rs"]
mod names_tests;
#[cfg(test)]
#[path = "../../../rust/src/roles_tests.rs"]
mod roles_tests;
#[path = "../../../rust/src/rules/mod.rs"]
pub mod rules;
pub mod vitrine;
#[path = "../../../rust/src/world/mod.rs"]
pub mod world;

/// O mesmo de `rust/src/main.rs`: cada módulo enxerga os outros.
pub mod prelude {
    pub use crate::audio::*;
    pub use crate::game::*;
    pub use crate::gfx::*;
    pub use crate::high::*;
    pub use crate::math::*;
    pub use crate::names::*;
    pub use crate::rules::*;
    pub use crate::vitrine::*;
    pub use crate::world::*;
    pub use std::collections::BinaryHeap;
    pub use std::ops::{Add, Mul, Sub};
}

/// A versão no canto do título é a deste pacote: a do jogo em `../rust` tem de ser a mesma.
#[cfg(test)]
#[test]
fn the_version_is_the_one_of_the_game() {
    let version = format!("\nversion = \"{}\"\n", env!("CARGO_PKG_VERSION"));
    assert!(include_str!("../../../rust/Cargo.toml").contains(&version), "{version}");
    assert!(include_str!("../../Cargo.toml").contains(&version), "{version}");
}
