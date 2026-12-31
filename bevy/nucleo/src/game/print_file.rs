//! O `.save` que o F12 grava ao lado do print: o salvamento da partida (`rules/save.rs`), que termina em `end`, e
//! depois dele o que o salvamento não guarda e muda o que se vê. Aberto, o print nunca grava a partida do dono.

use crate::prelude::*;

/// A extensão do arquivo, ao lado do `.png` e do `.txt`.
pub const PRINT_SAVE: &str = "save";

const STANCES: [Stance; 22] = {
    use Stance::*;
    [Walk, Chase, Reach, Stoop, Hurt, Kneel, Fallen, Raise, Strike, Draw, Thrust, Missed, Rise, Crawl, Defeat, Brace, Rush, Dazed, Coil, Sweep, Aim, Hurl]
};

/// A lente como a tela a tinha. Só as fotos a repetem; no jogo a câmera segue de onde quem joga está.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lens {
    pub eye: [f32; 3],
    pub ahead: [f32; 3],
    /// Quanto a lente fecha ou abre: 1 é a de sempre.
    pub zoom: f32,
    /// Do plano fixo: até onde ele vê, o meio quadro e a porta que mostra. Zeros e nada fora dele.
    pub reach: f32,
    pub half: f32,
    pub door: Option<[f32; 3]>,
}

/// O que só quem desenha sabe.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Seen {
    /// Nada no título e nos finais.
    pub lens: Option<Lens>,
    /// Para onde a câmera de ombro apontava, com ela ligada.
    pub own: Option<[f32; 2]>,
    pub window: Option<[usize; 2]>,
}

/// O texto do arquivo. Só lê a partida.
pub fn print_save(s: &Session, seen: &Seen) -> String {
    let o = &s.office;
    let p = &o.player;
    let mut text = Snapshot { play_time: s.play_time, ..o.snapshot() }.format();
    let mut line = |key: &str, value: String| text += &format!("{key}={value}\n");
    let look = s.settings.look(s.has_card);
    line("graficos", look.map_or("leve", Quality::key).to_string());
    line("retro", s.settings.retro.write());
    if let Some(window) = seen.window {
        line("janela", window.write())
    }
    if let Some(own) = seen.own {
        line("camera_ombro", own.write())
    }
    if let Some(lens) = seen.lens {
        line("olho", lens.eye.write());
        line("olhar", lens.ahead.write());
        line("lente", [lens.zoom, lens.reach, lens.half].write());
        line("porta_do_plano", lens.door.write())
    }
    line("esconderijo", p.spot.write());
    line("mirando", p.aiming.write());
    // O vermelho da tela.
    line("tensao", o.tension.write());
    // Com ele fora de cena não há o que pôr: nem a sombra que o salvamento traria de volta.
    let v = &o.villain;
    line("vilao_em_cena", (o.arrived && v.active).write());
    if o.arrived && v.active {
        line("vilao", [v.at.x, v.at.z, v.yaw].write());
        line("vilao_postura", format!("{:?}", v.pose.stance));
        line("vilao_passada", v.pose.stride.write());
        line("vilao_andando", v.pose.moving.write());
        line("vilao_forma", [v.grown, v.body].write())
    }
    text
}

/// Um arquivo lido.
pub struct PrintFile {
    night: Snapshot,
    extras: Vec<(String, String)>,
}

impl PrintFile {
    /// Nada de um arquivo cortado, de outro andar ou que não é um salvamento. Um `save.cfg` comum também abre.
    pub fn parse(text: &str) -> Option<PrintFile> {
        let night = Snapshot::parse(text)?;
        let after = text.lines().skip_while(|line| *line != "end").skip(1);
        let extras = after.filter_map(|line| line.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
        Some(PrintFile { night, extras })
    }

    fn get<T: Stored>(&self, key: &str) -> Option<T> {
        self.extras.iter().find(|(k, _)| k == key).and_then(|(_, v)| T::read(v))
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.extras.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    pub fn map(&self) -> Map {
        self.night.map
    }

    pub fn seen(&self) -> Seen {
        let lens = (|| {
            let [zoom, reach, half] = self.get("lente")?;
            let door = self.get::<Option<[f32; 3]>>("porta_do_plano")?;
            Some(Lens { eye: self.get("olho")?, ahead: self.get("olhar")?, zoom, reach, half, door })
        })();
        Seen { lens, own: self.get("camera_ombro"), window: self.get("janela") }
    }

    /// Põe a partida como estava. Fica na memória como o salvamento desta noite, para "tentar de novo" voltar a ela,
    /// e nada aqui pede para gravá-la: quem abre um print também não pode dar onde gravar.
    pub fn open(&self, s: &mut Session) {
        s.saved = Some(self.night.clone());
        s.load();
        s.hud = Hud::default();
        match self.text("graficos").map(|key| (key, Quality::from_key(key))) {
            Some((_, Some(quality))) => (s.settings.graphics, s.settings.quality) = (Graphics::High, quality),
            Some(("leve", _)) => s.settings.graphics = Graphics::Light,
            _ => {}
        }
        if let Some(retro) = self.get::<bool>("retro") {
            s.settings.retro = retro
        }
        if !self.extras.is_empty() {
            s.settings.own_camera = Some(self.seen().own.is_some())
        }
        let o = &mut s.office;
        o.player.aiming = self.get("mirando").unwrap_or(false);
        o.tension = self.get("tensao").unwrap_or(0.0);
        o.player.spot = self.get::<Option<usize>>("esconderijo").flatten().filter(|i| *i < o.hideouts.len());
        if let Some(i) = o.player.spot {
            o.hideouts[i].open_left = 0.0
        }
        self.put_him(o);
        o.cues.clear()
    }

    /// Onde ele estava, mesmo colado em quem joga; a trégua de quem carrega continua valendo.
    fn put_him(&self, o: &mut Office) {
        if self.get("vilao_em_cena") == Some(false) {
            o.villain.active = false;
            return;
        }
        let Some([x, z, yaw]) = self.get::<[f32; 3]>("vilao") else { return };
        let stays = o.waves.stays;
        o.summon(v3(x, 0.0, z), yaw);
        o.waves.stays = stays;
        o.grace = RELOAD.grace;
        let v = &mut o.villain;
        if let Some(stance) = self.text("vilao_postura").and_then(|name| STANCES.into_iter().find(|s| format!("{s:?}") == name)) {
            v.pose.stance = stance
        }
        v.pose.stride = self.get("vilao_passada").unwrap_or(0.0);
        v.pose.moving = self.get("vilao_andando").unwrap_or(false);
        if let Some([grown, body]) = self.get::<[usize; 2]>("vilao_forma") {
            (v.grown, v.body) = (grown, body)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        Plan::build(Font::parse(include_str!("../../../../assets/fonts/deploy_pixel.fnt")))
    }

    #[test]
    fn a_print_opens_as_the_match_was_and_never_asks_to_be_saved() {
        let plan = plan();
        let mut s = Session::new(&plan, 7);
        s.start_attempt();
        s.play_time = 95.0;
        let o = &mut s.office;
        o.player.at = v3(11.0, 0.0, -28.2);
        (o.player.yaw, o.player.pitch, o.player.aiming) = (1.25, -0.2, true);
        o.summon(v3(9.0, 0.0, -28.0), 0.5);
        (o.villain.pose.stance, o.villain.pose.stride) = (Stance::Raise, 0.4);
        o.tension = 0.6;
        let seen = Seen {
            lens: Some(Lens { eye: [1.0, 2.5, -3.0], ahead: [0.0, -0.6, 0.8], zoom: 0.9, reach: 7.0, half: 0.4, door: None }),
            own: Some([0.7, -0.1]),
            window: Some([1920, 1080]),
        };
        let text = print_save(&s, &seen);
        // Quem só conhece o salvamento lê o mesmo.
        assert_eq!(Snapshot::parse(&text), Some(Snapshot { play_time: 95.0, ..s.office.snapshot() }));

        let file = PrintFile::parse(&text).expect("um print");
        assert_eq!(file.seen(), seen);
        let mut back = Session::new(&plan, 99);
        file.open(&mut back);
        assert!(back.screen == Screen::Playing && !back.must_save_game && !back.must_save);
        assert_eq!(back.settings.own_camera, Some(true));
        let o = &back.office;
        assert_eq!((o.player.at, o.player.yaw, o.player.aiming, back.play_time), (s.office.player.at, 1.25, true, 95.0));
        // Ao lado de quem joga, e não do outro lado do andar, como no salvamento comum.
        assert_eq!((o.villain.at, o.villain.yaw, o.villain.pose.stance), (v3(9.0, 0.0, -28.0), 0.5, Stance::Raise));
        assert!(o.grace >= RELOAD.grace);
        assert_eq!(o.danger(), s.office.danger());
        assert_eq!(print_save(&back, &seen), text);
    }

    #[test]
    fn a_print_keeps_the_hiding_place_and_a_villain_who_was_away() {
        let plan = plan();
        let mut s = Session::new(&plan, 3);
        s.start_attempt();
        s.office.enter_hiding(0);
        let text = print_save(&s, &Seen::default());
        let mut back = Session::new(&plan, 3);
        PrintFile::parse(&text).expect("um print").open(&mut back);
        assert_eq!((back.office.player.spot, back.office.villain.active), (Some(0), false));
        assert!(PrintFile::parse("lixo").is_none() && PrintFile::parse(&text[..40]).is_none());
    }

}
