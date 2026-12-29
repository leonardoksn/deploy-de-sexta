//! Com `DEPLOY_RITMO=arquivo.csv`, uma linha por segundo com o tempo dos quadros e onde a partida estava.
//! Ao lado dele, em `arquivo.travadas.csv`, uma linha por quadro que passou de `SLOW_MS`, com o que estava aberto e
//! as duas suspeitas de sempre: quantas luzes de cone tinham sombra e quantos programas de desenho a placa preparava.
//! Sem a variável, nada disto entra no programa.

use crate::interface::Preparing;
use crate::partida::{Match, Turn};
use crate::robo::Thought;
use bevy::ecs::entity::Entities;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::Screen;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

const HEADER: &str =
    "t_s,fps,quadro_ms,pior_ms,p99_ms,sala,x,z,tela,objetivo,religados,vilao,vilao_m,entidades,robo_ms,robo_pior_ms,acima_33";
const SLOW_HEADER: &str = "t_s,ms,sala,x,z,tela,aberto,mudou,spots,preparando";
/// Dois quadros perdidos a 60 por segundo.
const SLOW_MS: f32 = 33.4;
/// O que se desenha sai um ou dois quadros depois do que se decide: a causa pode estar uns quadros atrás.
const KEPT: usize = 4;
/// O tempo dos quadros em caixas de um décimo de milissegundo; na última, tudo o que passou disso.
const BIN_MS: f32 = 0.1;
const BINS: usize = 5000;

#[derive(Resource)]
struct Log {
    file: File,
    slow: File,
    /// Os últimos quadros, do mais novo ao mais velho: o que estava aberto, luzes de cone com sombra, em preparo.
    past: Vec<(String, usize, usize)>,
    /// Todos os quadros jogados até aqui, por caixa.
    bins: Vec<u32>,
    now: Second,
    clock: f32,
}

#[derive(Default)]
struct Second {
    frames: u32,
    slow: u32,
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
    let begin = |path: &Path, header: &str| File::create(path).and_then(|mut file| writeln!(file, "{header}").map(|()| file));
    let path = PathBuf::from(path);
    let started = begin(&path, HEADER).and_then(|file| Ok((file, begin(&path.with_extension("travadas.csv"), SLOW_HEADER)?)));
    match started {
        Ok((file, slow)) => {
            app.insert_resource(Log { file, slow, past: Vec::new(), bins: vec![0; BINS], now: Second::default(), clock: 0.0 })
                .add_systems(Update, note.after(Turn::Play).before(Turn::Show));
        }
        Err(why) => eprintln!("deploy: não consegui criar {}: {why}", path.display()),
    }
}

/// O que está diante dos olhos, em uma palavra ou duas.
fn open_now(o: &jogo::Office) -> String {
    let p = &o.player;
    let all = [
        (o.exam().is_some(), format!("exame {:?}", o.exam().map(|exam| exam.item))),
        (o.shows_plan(), format!("planta {:?}", p.paper.wing)),
        (o.panel.is_some(), "painel".to_string()),
        (o.pack.is_open, "inventário".to_string()),
        (o.chest.is_open, "baú".to_string()),
        (o.shows_phone(), "celular".to_string()),
        (p.spot.is_some() || p.passage.is_some(), "esconderijo".to_string()),
        (o.cupboard_shot().is_some(), "armário ou gaveta".to_string()),
    ];
    let all: Vec<String> = all.into_iter().filter(|(is_open, _)| *is_open).map(|(_, name)| name).collect();
    if all.is_empty() { "nada".to_string() } else { all.join(" + ").replace(',', ";") }
}

fn note(
    mut log: ResMut<Log>,
    time: Res<Time<Real>>,
    now: Res<Match>,
    thought: Option<Res<Thought>>,
    entities: &Entities,
    spots: Query<(&SpotLight, &InheritedVisibility)>,
    preparing: Res<Preparing>,
) {
    let delta = time.delta_secs();
    let ms = delta * 1000.0;
    let thought = thought.map_or(0.0, |thought| thought.0.as_secs_f32() * 1000.0);
    let log = &mut *log;
    if now.session.screen == Screen::Playing {
        log.bins[((ms / BIN_MS) as usize).min(BINS - 1)] += 1
    }
    let casting = spots.iter().filter(|(spot, seen)| spot.shadow_maps_enabled && seen.get()).count();
    log.past.insert(0, (open_now(now.office()), casting, preparing.0.load(Ordering::Relaxed)));
    log.past.truncate(KEPT);
    if ms > SLOW_MS && now.session.screen == Screen::Playing {
        log.now.slow += 1;
        let at = now.office().player.at;
        let room = jogo::zone_of(at).map_or("nenhuma", |zone| jogo::ZONES[zone].name);
        let row = |of: &dyn Fn(&(String, usize, usize)) -> usize| {
            log.past.iter().map(|past| of(past).to_string()).collect::<Vec<_>>().join(" ")
        };
        let changed = log.past.iter().any(|past| past.0 != log.past[0].0);
        let line = format!(
            "{:.2},{ms:.1},{room},{:.1},{:.1},{:?},{},{},{},{}",
            log.clock + delta,
            at.x,
            at.z,
            now.session.screen,
            log.past[0].0,
            if changed { "sim" } else { "não" },
            row(&|past| past.1),
            row(&|past| past.2),
        );
        if let Err(why) = writeln!(log.slow, "{line}") {
            eprintln!("deploy: não consegui gravar a travada: {why}")
        }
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
    let him = if o.villain.active { format!("{:?}", o.villain.brain.mood) } else { "fora".to_string() };
    let gap = if o.villain.active { o.villain.at.distance(at) } else { 0.0 };
    let line = format!(
        "{:.1},{:.1},{:.2},{:.2},{:.1},{room},{:.1},{:.1},{:?},{:?},{},{him},{gap:.1},{},{:.3},{:.3},{}",
        log.clock,
        frames / s.seconds,
        s.seconds * 1000.0 / frames,
        s.worst,
        p99(&log.bins),
        at.x,
        at.z,
        now.session.screen,
        o.goal(),
        jogo::JOBS_IN_ORDER.iter().filter(|job| o.sabotage.is_done(**job)).count(),
        entities.count_spawned(),
        s.thought / frames,
        s.worst_thought,
        s.slow,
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
