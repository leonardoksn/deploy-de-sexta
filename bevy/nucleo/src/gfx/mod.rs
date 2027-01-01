//! O que o jogador vê, até onde não depende de motor: textos, medidas, texturas e as telas anotadas.

#[path = "../../../../rust/src/gfx/close_up.rs"]
mod close_up;
#[path = "../../../../rust/src/gfx/coarse.rs"]
mod coarse;
#[path = "../../../../rust/src/gfx/discs_screen.rs"]
mod discs_screen;
#[path = "../../../../rust/src/gfx/machine_screen.rs"]
mod machine_screen;
#[path = "../../../../rust/src/gfx/early.rs"]
mod early;
#[path = "../../../../rust/src/gfx/exam_screen.rs"]
mod exam_screen;
#[path = "../../../../rust/src/gfx/font.rs"]
mod font;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/font_tests.rs"]
mod font_tests;
#[path = "../../../../rust/src/gfx/frame.rs"]
mod frame;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/frame_tests.rs"]
mod frame_tests;
#[path = "../../../../rust/src/gfx/hud.rs"]
mod hud;
#[cfg(test)]
mod layers_tests;
#[cfg(test)]
mod medida_tests;
#[path = "../../../../rust/src/gfx/interface.rs"]
mod interface;
#[path = "../../../../rust/src/gfx/letters.rs"]
mod letters;
#[path = "../../../../rust/src/gfx/loading.rs"]
mod loading;
#[path = "../../../../rust/src/gfx/objects.rs"]
mod objects;
#[path = "../../../../rust/src/gfx/pack_screen.rs"]
mod pack_screen;
#[path = "../../../../rust/src/gfx/packed.rs"]
mod packed;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/packed_tests.rs"]
mod packed_tests;
#[path = "../../../../rust/src/gfx/paint.rs"]
mod paint;
#[path = "../../../../rust/src/gfx/paint_market.rs"]
mod paint_market;
#[path = "../../../../rust/src/gfx/paper.rs"]
mod paper;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/paper_tests.rs"]
mod paper_tests;
#[path = "../../../../rust/src/gfx/pen.rs"]
mod pen;
#[path = "../../../../rust/src/gfx/phone.rs"]
mod phone;
#[path = "../../../../rust/src/gfx/relief.rs"]
mod relief;
#[path = "../../../../rust/src/gfx/prompts.rs"]
mod prompts;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/prompts_tests.rs"]
mod prompts_tests;
pub mod rl;
#[path = "../../../../rust/src/gfx/scrap.rs"]
mod scrap;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/scrap_tests.rs"]
mod scrap_tests;
mod screens;
#[path = "../../../../rust/src/gfx/sheets.rs"]
mod sheets;
#[path = "../../../../rust/src/gfx/turntable.rs"]
mod turntable;

pub use close_up::*;
pub use font::*;
pub use frame::*;
#[cfg(test)]
pub use frame_tests::SHAPES;
pub use hud::*;
pub use interface::*;
pub use letters::*;
pub use loading::*;
#[cfg(test)]
pub use pack_screen::*;
pub use packed::*;
pub use paint::*;
pub use paper::*;
pub use phone::*;
pub use prompts::*;
pub use screens::*;
pub use exam_screen::*;
