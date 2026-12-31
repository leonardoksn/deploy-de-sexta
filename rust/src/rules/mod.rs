//! The rules alone, without geometry: what the villain thinks, the mission, the helps and the settings.

mod battery;
mod blows;
mod brain;
mod breath;
#[cfg(test)]
mod brain_tests;
mod detection;
mod director;
#[cfg(test)]
mod director_tests;
mod endings;
mod estagios;
#[cfg(test)]
mod estagios_tests;
mod life;
#[cfg(test)]
mod life_tests;
mod locks;
#[cfg(test)]
mod locks_tests;
mod mission;
mod pace;
#[cfg(test)]
mod pace_tests;
mod ondas;
#[cfg(test)]
mod ondas_tests;
mod patrol;
mod puzzle;
#[cfg(test)]
mod puzzle_tests;
#[cfg(test)]
mod rescue_tests;
mod save;
#[cfg(test)]
mod save_tests;
#[cfg(test)]
mod senses_tests;
mod settings;
#[cfg(test)]
mod settings_tests;
mod tuning;

pub use battery::*;
pub use blows::*;
pub use brain::*;
pub use breath::*;
pub use detection::*;
pub use director::*;
pub use endings::*;
pub use estagios::*;
pub use life::*;
pub use locks::*;
pub use mission::*;
pub use pace::*;
pub use ondas::*;
pub use patrol::*;
pub use puzzle::*;
pub use save::*;
pub use settings::*;
pub use tuning::*;

/// The tests share their helpers.
#[cfg(test)]
pub use senses_tests::*;
