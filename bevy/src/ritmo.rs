//! Com `DEPLOY_RITMO=arquivo.csv`, uma linha por segundo com o tempo dos quadros e onde a partida estava.
//! Sem a variável, nada disto entra no programa.

use crate::partida::{Match, Turn};
use crate::robo::Thought;
use bevy::ecs::entity::Entities;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::Screen;
use std::fs::File;
use std::io::Write;

const HEADER: &str =
    "t_s,fps,quadro_ms,pior_ms,p99_ms,sala,x,z,tela,objetivo,sabotagens,daniel,daniel_m,entidades,robo_ms,robo_pior_ms";
/// O tempo dos quadros em caixas de um décimo de milissegundo; na última, tudo o que passou disso.
const BIN_MS: f32 = 0.1;
const BINS: usize = 5000;

#[derive(Resource)]
struct Log {
    file: File,
    /// Todos os quadros jogados até aqui, por caixa.
    bins: Vec<u32>,
    now: Second,
    clock: f32,
}

#[derive(Default)]
struct Second {
    frames: u32,
    seconds: f32,
    worst: f32,
    thought: f32,
    worst_thought: f32,
}

/// Abaixo deste tempo ficaram 99 de cada 100 quadros.
fn p99(bins: &[u32]) -> f32 {
    let slow = bins.iter().sum::<u32>() / 100;
    let mut above = 0;
    for (i, count) in bins.iter().enumerate().rev() {
        above += count;
        if above > slow {
            return (i + 1) as f32 * BIN_MS;
        }
    }
    0.0
}

pub fn watch(app: &mut App) {
    let Some(path) = std::env::var_os("DEPLOY_RITMO") else { return };
    let started = File::create(&path).and_then(|mut file| writeln!(file, "{HEADER}").map(|()| file));
    match started {
        Ok(file) => {
            app.insert_resource(Log { file, bins: vec![0; BINS], now: Second::default(), clock: 0.0 })
                .add_systems(Update, note.after(Turn::Play).before(Turn::Show));
        }
        Err(why) => eprintln!("deploy: não consegui criar {}: {why}", path.display()),
    }
}

fn note(mut log: ResMut<Log>, time: Res<Time<Real>>, now: Res<Match>, thought: Option<Res<Thought>>, entities: &Entities) {
    let delta = time.delta_secs();
    let ms = delta * 1000.0;
    let thought = thought.map_or(0.0, |thought| thought.0.as_secs_f32() * 1000.0);
    let log = &mut *log;
    if now.session.screen == Screen::Playing {
        log.bins[((ms / BIN_MS) as usize).min(BINS - 1)] += 1
    }
    log.clock += delta;
    let s = &mut log.now;
    s.frames += 1;
    s.seconds += delta;
    s.worst = s.worst.max(ms);
    s.thought += thought;
    s.worst_thought = s.worst_thought.max(thought);
    if s.seconds < 1.0 {
        return;
    }
    let s = std::mem::take(s);
    let frames = s.frames as f32;
    let o = now.office();
    let at = o.player.at;
    let room = jogo::zone_of(at).map_or("nenhuma", |zone| jogo::ZONES[zone].name);
    let him = if o.daniel.active { format!("{:?}", o.daniel.brain.mood) } else { "fora".to_string() };
    let gap = if o.daniel.active { o.daniel.at.distance(at) } else { 0.0 };
    let line = format!(
        "{:.1},{:.1},{:.2},{:.2},{:.1},{room},{:.1},{:.1},{:?},{:?},{},{him},{gap:.1},{},{:.3},{:.3}",
        log.clock,
        frames / s.seconds,
        s.seconds * 1000.0 / frames,
        s.worst,
        p99(&log.bins),
        at.x,
        at.z,
        now.session.screen,
        o.mission.step(),
        o.sabotage.count(),
        entities.count_spawned(),
        s.thought / frames,
        s.worst_thought,
    );
    if let Err(why) = writeln!(log.file, "{line}") {
        eprintln!("deploy: não consegui gravar o ritmo: {why}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_slow_frame_in_a_hundred_is_left_out_and_two_are_not() {
        let mut bins = vec![0; BINS];
        bins[166] = 99;
        bins[500] = 1;
        assert!((p99(&bins) - 16.7).abs() < 0.01);
        bins[500] = 2;
        assert!((p99(&bins) - 50.1).abs() < 0.01);
        assert_eq!(p99(&[0; BINS]), 0.0)
    }
}
