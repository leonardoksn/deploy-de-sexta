//! Deploy de Sexta: a first-person horror game about leaving the office on a Friday night.
//!
//!   deploy-de-sexta                 plays
//!   deploy-de-sexta shots [folder] [part of a name] ...
//!                                   saves one picture of each situation, or of the ones named, and leaves
//!   deploy-de-sexta plan [file]     saves the floor as built, seen from above
//!   deploy-de-sexta bench           measures a walk through the floor, as fast as it goes
//!   deploy-de-sexta measure <scene> <fps> <seconds>
//!                                   plays a scene by itself at the pace of a real game
//!   deploy-de-sexta amostra <fotos|video|medir|andar|abrir|trocar|paredes> ...
//!                                   the same places in each graphics, and what they cost
//!
//! Before any of them, `--graficos <leve|baixa|media|alta>` says which graphics to use, whatever the
//! options say.
//!
//! `--janela <width>x<height>`, also before them, opens a window of that size instead of the whole screen.
//!
//! A `nomes.cfg` beside the program changes the names of the company and of the people.

// On Windows, no console behind the game.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod audio;
mod game;
mod gfx;
mod high;
mod math;
mod names;
#[cfg(test)]
mod names_tests;
#[cfg(test)]
mod roles_tests;
#[cfg(all(target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
mod oldlibc;
mod rules;
mod world;

/// Every module sees the others.
mod prelude {
    pub use crate::audio::*;
    pub use crate::game::*;
    pub use crate::gfx::*;
    pub use crate::high::*;
    pub use crate::math::*;
    pub use crate::names::*;
    pub use crate::rules::*;
    pub use crate::world::*;
    pub use std::collections::BinaryHeap;
    pub use std::ops::{Add, Mul, Sub};
}

use gfx::rl;
use prelude::*;
use std::process::ExitCode;

fn main() -> ExitCode {
    let started = std::time::Instant::now();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut window = None;
    if let Some(wanted) = taken(&mut args, "--janela") {
        window = wanted.split_once('x').and_then(|(width, height)| Some((width.parse().ok()?, height.parse().ok()?)));
        if !window.is_some_and(|(width, height)| (1..=8192).contains(&width) && (1..=8192).contains(&height)) {
            eprintln!("deploy: --janela pede largura e altura, como 1280x720, e não \"{wanted}\"");
            return ExitCode::FAILURE;
        }
    }
    let forced = if let Some(wanted) = taken(&mut args, "--graficos") {
        let graphics = if wanted == "leve" { Graphics::Light } else { Graphics::High };
        let quality = Quality::from_key(&wanted);
        if quality.is_none() && wanted != "leve" {
            eprintln!("deploy: --graficos leve, baixa, media ou alta, e não \"{wanted}\"");
            return ExitCode::FAILURE;
        }
        Some((graphics, quality.unwrap_or(Quality::Medium)))
    } else {
        None
    };
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    if let Some(text) = names_file() {
        use_names(&text);
    }
    let playing = args.is_empty();
    // The pictures and the measurements do not depend on who runs them.
    let path = if playing { settings_path() } else { None };
    let mut settings = path.as_deref().map(load_settings).unwrap_or_default();
    if let Some((graphics, quality)) = forced {
        (settings.graphics, settings.quality) = (graphics, quality)
    }
    // The pictures have the size of the window, whatever the screen.
    if !playing || window.is_some() {
        settings.fullscreen = false
    }
    // A planta só precisa do mundo: nenhuma janela abre.
    if arg(0) == "plan" {
        let to = if args.len() > 1 { arg(1) } else { "planta.png" };
        let drawn = save_blueprint(&Plan::build(Font { glyphs: Vec::new() }), std::path::Path::new(to));
        return if drawn { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let seed = if playing { clock_seed() } else { 7 };
    let (width, height) = window.unwrap_or((960, 720));
    if !rl::open_window(width, height, c"Deploy de Sexta") {
        eprintln!("deploy: não consegui abrir a janela; precisa de uma tela (DISPLAY, no Linux) e de OpenGL 3.3");
        return ExitCode::FAILURE;
    }
    let Some(mut game) = Game::new(seed, settings, path) else {
        eprintln!("deploy: a placa de vídeo recusou os shaders (OpenGL 3.3)");
        return ExitCode::FAILURE;
    };
    let done = match arg(0) {
        "" => {
            game.run(None);
            true
        }
        "shots" => game.shots(std::path::Path::new(if args.len() > 1 { arg(1) } else { "." }), &args[args.len().min(2)..]),
        "bench" => {
            game.bench();
            true
        }
        "measure" => game.measure(arg(1), arg(2).parse().unwrap_or(30), arg(3).parse().unwrap_or(20.0)),
        "amostra" => game.sample(arg(1), &args[args.len().min(2)..], started),
        other => {
            eprintln!("deploy: não conheço \"{other}\"; sem nada, abre o jogo");
            false
        }
    };
    game.audio.close();
    rl::close_window();
    if done { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// The value of an option, which goes away with it. The options come before everything else, in any order.
fn taken(args: &mut Vec<String>, name: &str) -> Option<String> {
    let at = args.iter().take(4).step_by(2).position(|arg| arg == name)? * 2;
    if args[..at].iter().step_by(2).any(|arg| !arg.starts_with("--")) {
        return None;
    }
    let value = args.get(at + 1).cloned().unwrap_or_default();
    args.drain(at..(at + 2).min(args.len()));
    Some(value)
}

/// The names that whoever has the game chose, if any.
fn names_file() -> Option<String> {
    let path = std::env::current_exe().ok()?.with_file_name("nomes.cfg");
    match std::fs::read(&path) {
        Ok(file) => Some(decode_names(&file)),
        Err(why) => {
            if why.kind() != std::io::ErrorKind::NotFound {
                eprintln!("deploy: não consegui ler {}: {why}", path.display());
            }
            None
        }
    }
}

/// Another office each time the game opens.
fn clock_seed() -> usize {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(1, |now| now.as_millis() as usize)
}
