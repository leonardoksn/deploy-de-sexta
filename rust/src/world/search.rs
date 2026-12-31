//! Como se acham os papéis no escuro: o que a lanterna mostra e o que o painel diz que falta. Nada pisca: quem chama a atenção é a luz e a câmera, que chega mais perto. Tudo vale pelo tipo da coisa, onde quer que ela esteja.

use crate::prelude::*;

/// Até onde se distingue, com a lanterna, uma coisa que se procura.
pub const SPECIAL_REACH: f32 = 8.0;
/// A esta distância a câmera chega mais perto dela.
pub const SPECIAL_NEAR: f32 = 2.4;

impl Thing {
    /// Das coisas soltas, as que se procuram.
    pub fn is_special(self) -> bool {
        matches!(self, Thing::Bandage | Thing::Key | Thing::Fuse | Thing::Crowbar)
    }
}

impl Office {
    /// A face de um papel: um pouco fora da mesa ou da parede.
    pub fn clue_face(&self, place: CluePlace) -> Vec3 {
        let off = if place.flat { v3(0.0, 0.09, 0.0) } else { turn_y(v3(0.0, 0.0, 0.06), radians(place.turn)) };
        place.at.add(off)
    }

    /// Tudo o que se procura, visto ou não daqui, e qual papel é, se for um.
    pub fn special_spots(&self) -> Vec<(Vec3, Option<Clue>)> {
        let mut all: Vec<(Vec3, Option<Clue>)> = CLUES
            .into_iter()
            .filter(|clue| !self.puzzles.has_read(*clue))
            .map(|clue| (self.clue_face(self.clue_place(clue)), Some(clue)))
            .collect();
        let up = v3(0.0, 0.2, 0.0);
        all.extend(self.pickups.iter().filter(|p| !p.taken).map(|p| (p.spot.at.add(up), None)));
        all.extend(self.loose.iter().filter(|l| l.thing.is_special()).map(|l| (l.at.add(up), None)));
        let boxes = AMMO_BOXES.into_iter().enumerate().filter(|(i, _)| self.is_box_there(*i));
        all.extend(boxes.map(|(_, at)| (at.add(up), None)));
        let aid = AID_BOXES.into_iter().zip(self.aid.taken).filter(|(_, taken)| !taken);
        all.extend(aid.map(|(stand, _)| (stand.point(v3(0.0, 0.0, 0.2)), None)));
        // O crachá provisório e as chaves.
        all.extend(FINDS.into_iter().filter_map(|find| self.find_at(find)).map(|at| (at.add(up), None)));
        all
    }

    /// O que se procura que está à vista e bem perto, para a câmera chegar mais perto. O que ainda está dentro de um
    /// móvel fechado não conta: ela não entrega o que ninguém viu.
    pub fn special_near(&self) -> Option<Vec3> {
        let p = &self.player;
        let busy = p.aiming || p.spot.is_some() || p.passage.is_some() || self.helpless_left > 0.0 || self.is_hunted();
        if busy {
            return None;
        }
        let eye = self.player_head();
        let is_out = |clue: Option<Clue>| clue.is_none_or(|clue| self.is_clue_out(clue));
        let is_seen = |at: Vec3| {
            // Um pouco antes: a coisa encosta no próprio móvel, na própria parede.
            let short = at.lerp(eye, (0.3 / at.distance(eye).max(0.3)).min(1.0));
            self.is_lit(at) && line_clear(&self.solids, eye, short, ON_WORLD)
        };
        self.special_spots()
            .into_iter()
            .filter(|(at, clue)| flat_distance(p.at, *at) <= SPECIAL_NEAR && is_out(*clue) && is_seen(*at))
            .map(|(at, _)| at)
            .min_by(|a, b| flat_distance(p.at, *a).total_cmp(&flat_distance(p.at, *b)))
    }

    /// O que o painel pede, a quem ainda não sabe a resposta. Onde procurar é com quem joga.
    pub fn briefing_text(&self, job: Job) -> (String, Vec<&'static str>) {
        let (title, text) = match job {
            Job::Mail => ("PEDE 4 NÚMEROS", "Trocaram a senha. Alguém avisou por escrito."),
            Job::Network => ("4 CABOS, 4 PORTAS", "Nada marcado aqui. Quem cuida disso é o suporte."),
            Job::Power => ("6 ALAVANCAS", "Tem uma ordem certa. Alguém já tentou religar isso hoje."),
            Job::Screen => ("PEDE 4 NÚMEROS", "Senha de telão sempre está colada por perto."),
        };
        (title.to_string(), vec![text])
    }
}
