//! O print pedido por quem joga: o nome do arquivo e o texto que diz onde e como a partida estava.

use crate::prelude::*;
use std::fmt::Write;

/// `print-AAAA-MM-DD_HH-MM-SS`: ano, mês, dia, hora, minuto e segundo.
pub fn print_name([year, month, day, hour, minute, second]: [i32; 6]) -> String {
    format!("print-{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}")
}

/// Agora, no relógio de quem joga.
pub fn local_time() -> [i32; 6] {
    // SAFETY: as duas funções só escrevem no que recebem, e `tm` zerado é um `tm` válido.
    let t = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut t: libc::tm = std::mem::zeroed();
        #[cfg(unix)]
        libc::localtime_r(&now, &mut t);
        #[cfg(windows)]
        libc::localtime_s(&mut t, &now);
        t
    };
    [t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec]
}

fn place(p: Vec3) -> String {
    format!("x {:.2}, y {:.2}, z {:.2}", p.x, p.y, p.z)
}

fn things(slots: &[Option<Carried>]) -> String {
    let all: Vec<String> = slots.iter().map(|slot| slot.map_or("-".to_string(), |c| c.thing.name().to_string())).collect();
    all.join(", ")
}

/// Uma linha por campo.
pub fn state_report(s: &Session, fps: f32) -> String {
    let o = &s.office;
    let p = &o.player;
    let mut text = String::new();
    let mut line = |name: &str, value: String| {
        let _ = writeln!(text, "{name}: {value}");
    };
    line("versão", format!("{} ({})", env!("CARGO_PKG_VERSION"), env!("DEPLOY_COMMIT")));
    line("tela", format!("{:?}", s.screen));
    line("semente", format!("{}", o.seed));
    line("tempo de partida", format!("{:.0} s", s.play_time));
    line("fps", format!("{fps:.0}"));
    line("câmera", if o.assisted { "terceira pessoa" } else { "primeira pessoa" }.to_string());
    line("posição", place(p.at));
    line("direção", format!("yaw {:.1}, pitch {:.1}", p.yaw.to_degrees(), p.pitch.to_degrees()));
    line("zona", zone_of(p.at).map_or("fora de todas".to_string(), |z| ZONES[z].name.to_string()));
    let mut pose = vec![if p.spot.is_some() {
        "escondido"
    } else if p.crouching {
        "agachado"
    } else {
        "em pé"
    }];
    if o.life.is_hurt() {
        pose.push("ferido")
    }
    line("pose", pose.join(", "));
    let torch = if p.battery.is_on { "acesa" } else { "apagada" };
    line("lanterna", format!("{torch}, pilha {:.0}%", p.battery.ratio() * 100.0));
    line("vida", format!("{} de {} quartos", o.life.quarters, o.life.tuning.full));
    line("na mão", o.pack.hand.and_then(|i| o.pack.slots[i]).map_or("nada".to_string(), |c| c.thing.name().to_string()));
    line("mochila", things(&o.pack.slots));
    line("baú", things(&o.chest.slots));
    let done: Vec<String> = [Job::Power, Job::Network, Job::Mail, Job::Screen]
        .iter()
        .filter(|job| o.sabotage.is_done(**job))
        .map(|job| format!("{job:?}"))
        .collect();
    line("sabotagens feitas", if done.is_empty() { "nenhuma".to_string() } else { done.join(", ") });
    line("estágio", format!("{:?}: {}", o.mission.step(), o.objective()));
    let d = &o.villain;
    if o.with_villain && o.arrived {
        line("vilão posição", place(d.at));
        line("vilão humor", format!("{:?} ({:?})", d.brain.mood, d.pose.stance));
        line("vilão distância", format!("{:.2} m", p.at.distance(d.at)));
    } else {
        line("vilão posição", "não está no andar".to_string());
    }
    line("E faz", o.target().map_or("nada".to_string(), |t| format!("{t:?}")));
    let door = o.doors.iter().enumerate().min_by(|a, b| p.at.distance(a.1.spot.at).total_cmp(&p.at.distance(b.1.spot.at)));
    if let Some((i, door)) = door {
        let state = if door.is_open { "aberta" } else { "fechada" };
        line("porta mais próxima", format!("{i}, {state}, {:.2} m, {}", p.at.distance(door.spot.at), place(door.spot.at)));
    }
    let fixtures = o.fixtures_to_use().into_iter().map(|(t, solid)| (format!("{t:?}"), solid.lo.add(solid.hi).scale(0.5)));
    let pickups = o.pickups.iter().enumerate().filter(|(_, item)| !item.taken);
    let pickups = pickups.map(|(i, item)| (format!("Item({i})"), item.spot.at));
    let loose = o.loose.iter().enumerate().map(|(i, l)| (format!("{} solto ({i})", l.thing.name()), l.at));
    let nearest = fixtures.chain(pickups).chain(loose).min_by(|a, b| p.at.distance(a.1).total_cmp(&p.at.distance(b.1)));
    line(
        "objeto mais próximo",
        nearest.map_or("nenhum".to_string(), |(name, at)| format!("{name}, {:.2} m, {}", p.at.distance(at), place(at))),
    );
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_a_print_has_date_and_time_and_sorts_by_them() {
        assert_eq!(print_name([2026, 3, 7, 9, 5, 0]), "print-2026-03-07_09-05-00");
        assert!(local_time()[0] >= 2026);
    }

    #[test]
    fn the_report_of_a_print_says_where_and_how_the_match_was() {
        let plan = Plan::build(Font::parse(include_str!("../../../../assets/fonts/deploy_pixel.fnt")));
        let mut s = Session::new(&plan, 7);
        s.start_attempt();
        s.office.player.at = v3(11.0, 0.0, -28.2);
        s.office.player.crouching = true;
        let report = state_report(&s, 59.6);
        for part in [
            "semente: 8\n",
            "fps: 60\n",
            "posição: x 11.00, y 0.00, z -28.20\n",
            "pose: agachado\n",
            "pilha 100%",
            "sabotagens feitas: nenhuma\n",
            "vilão posição: não está no andar\n",
            "porta mais próxima: 1, fechada, 2.15 m",
        ] {
            assert!(report.contains(part), "falta {part:?} em:\n{report}");
        }
        assert!(report.lines().all(|line| line.contains(": ")), "{report}");
    }
}
