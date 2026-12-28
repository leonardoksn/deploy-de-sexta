//! O jogo em volta do andar: menus, opções, preferências e as cenas prontas para fotos e medições.

#[path = "../../../../rust/src/game/blueprint.rs"]
mod blueprint;
#[path = "../../../../rust/src/game/preferences.rs"]
mod preferences;
mod print;
#[path = "../../../../rust/src/game/save_file.rs"]
mod save_file;
#[cfg(test)]
#[path = "../../../../rust/src/game/save_tests.rs"]
mod save_tests;
#[path = "../../../../rust/src/game/session.rs"]
mod session;
#[cfg(test)]
#[path = "../../../../rust/src/game/session_tests.rs"]
pub mod session_tests;
#[path = "../../../../rust/src/game/tools.rs"]
mod tools;
mod window;
#[cfg(test)]
#[path = "../../../../rust/src/game/window_tests.rs"]
mod window_tests;

pub use blueprint::*;
pub use preferences::*;
pub use print::*;
pub use save_file::*;
pub use session::*;
pub use tools::*;
pub use window::*;
