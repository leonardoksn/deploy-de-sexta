//! O jogo em volta do andar: menus, opções, preferências e as cenas prontas para fotos e medições.

#[path = "../../../../rust/src/game/blueprint.rs"]
mod blueprint;
#[path = "../../../../rust/src/game/preferences.rs"]
mod preferences;
mod print;
mod print_file;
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
#[path = "../../../../rust/src/game/measure.rs"]
mod measure;
#[path = "../../../../rust/src/game/shots_floor.rs"]
mod shots_floor;
#[path = "../../../../rust/src/game/shots_places.rs"]
mod shots_places;
#[path = "../../../../rust/src/game/shots_villain.rs"]
mod shots_villain;
#[path = "../../../../rust/src/game/shots_combat.rs"]
mod shots_combat;
#[path = "../../../../rust/src/game/shots_aim.rs"]
mod shots_aim;
#[path = "../../../../rust/src/game/shots_story.rs"]
mod shots_story;
#[path = "../../../../rust/src/game/shots_panels.rs"]
mod shots_panels;
#[path = "../../../../rust/src/game/shots_pack.rs"]
mod shots_pack;
#[path = "../../../../rust/src/game/shots_doors.rs"]
mod shots_doors;
#[path = "../../../../rust/src/game/shots_body.rs"]
mod shots_body;
#[path = "../../../../rust/src/game/shots_scan.rs"]
mod shots_scan;
#[path = "../../../../rust/src/game/shots_market.rs"]
mod shots_market;
#[path = "../../../../rust/src/game/shots_training.rs"]
mod shots_training;
mod window;
#[cfg(test)]
#[path = "../../../../rust/src/game/window_tests.rs"]
mod window_tests;

pub use blueprint::*;
pub use measure::*;
pub use preferences::*;
pub use print::*;
pub use print_file::*;
pub use save_file::*;
pub use session::*;
pub use window::*;
