//! Uma sala do Deploy de Sexta desenhada pelo Bevy, para comparar com a amostra C da raylib.
//!
//!   sala-bevy fotos <pasta>        as mesmas cenas e câmeras de `deploy-de-sexta amostra c fotos`
//!   sala-bevy video <arquivo.mp4>  o mesmo roteiro de doze segundos
//!   sala-bevy medir <cena> <fps> <segundos>
//!   sala-bevy abrir                quanto demora até o primeiro quadro, e a memória
//!   sala-bevy modelos <pasta>      os personagens de `modelos/*.glb` ao lado dos de hoje (veja `src/gente.rs`)
//!   sala-bevy janela               o roteiro em uma janela, na velocidade que a máquina der
//!
//! O jogo é o de `../rust`, compilado aqui sem mudar nada: só `gfx/rl.rs` é outra (veja `src/rl.rs`).

#![allow(dead_code, unused_imports)]

#[path = "../../rust/src/audio/mod.rs"]
mod audio;
mod cena;
#[path = "../../rust/src/game/mod.rs"]
mod game;
mod gente;
mod gfx;
mod materiais;
#[path = "../../rust/src/math.rs"]
mod math;
#[path = "../../rust/src/names.rs"]
mod names;
#[path = "../../rust/src/rules/mod.rs"]
mod rules;
#[path = "../../rust/src/sample/mod.rs"]
mod sample;
#[path = "../../rust/src/world/mod.rs"]
mod world;

/// O mesmo de `rust/src/main.rs`.
mod prelude {
    pub use crate::audio::*;
    pub use crate::game::*;
    pub use crate::gfx::*;
    pub use crate::math::*;
    pub use crate::names::*;
    pub use crate::rules::*;
    pub use crate::sample::*;
    pub use crate::world::*;
    pub use std::collections::BinaryHeap;
    pub use std::ops::{Add, Mul, Sub};
}

use gfx::rl;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::mpsc::sync_channel;

fn main() -> ExitCode {
    let started = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let what = args.first().cloned().unwrap_or_else(|| "janela".into());
    if !["fotos", "video", "medir", "abrir", "janela", "modelos", "modelos-video", "modelos-medir"].contains(&what.as_str()) {
        eprintln!("sala-bevy <fotos|video|medir|abrir|janela|modelos|modelos-video|modelos-medir>, e não \"{what}\"");
        return ExitCode::FAILURE;
    }
    let (ask, asked) = sync_channel(0);
    let (reply, answer) = sync_channel(1);
    let link = rl::Link { ask, answer: Mutex::new(answer) };
    assert!(rl::LINK.set(link).is_ok(), "só se abre uma vez");
    let in_window = what == "janela";
    // O jogo tem a linha dele; o Bevy, que no Linux e no Windows abre a janela, fica com a principal.
    // É o jogo que encerra o programa: `rl::LINK` é global e nunca se fecha, e o Bevy esperaria para sempre
    // pelo próximo quadro.
    let game = std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(move || std::process::exit(if play(&what, &args, started) { 0 } else { 1 }));
    if game.is_err() {
        return ExitCode::FAILURE;
    }
    if in_window {
        cena::in_window(asked, reply)
    } else {
        cena::unseen(asked, reply)
    }
    ExitCode::SUCCESS
}

/// Faz as vezes do `main` do jogo.
fn play(what: &str, args: &[String], started: std::time::Instant) -> bool {
    let style = sample::Style::named("c");
    let Some(mut game) = game::Game::new(7, Default::default(), None, style) else { return false };
    let rest = &args[args.len().min(1)..];
    match what {
        "janela" => loop {
            // Só interessa o que passa na janela: o ffmpeg recusa este arquivo, e o roteiro segue sem ele.
            // Em uma máquina sem ffmpeg, o roteiro nem começa, e fica a cena do Daniel.
            if !game.sample("video", &["/dev/null".into()], started) {
                game.sample("medir", &["daniel".into(), "240".into(), "5".into()], started);
            }
        },
        "abrir" => {
            // Só conta como aberto com um quadro na tela.
            let shown = game.sample("medir", &["parado".into(), "30".into(), "0.01".into()], started);
            shown && game.sample(what, rest, started)
        }
        "modelos" => gente::photos(&mut game, Path::new(rest.first().map_or(".", String::as_str))),
        "modelos-video" => gente::videos(&mut game, Path::new(rest.first().map_or(".", String::as_str))),
        "modelos-medir" => gente::measure(&mut game),
        _ => game.sample(what, rest, started),
    }
}
