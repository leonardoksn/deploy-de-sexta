//! Como se acham os papéis no escuro: o lampejo do que se pega, o que o painel diz que falta e a
//! marca na planta de papel. Tudo vale pelo tipo da coisa, onde quer que ela esteja.

use crate::prelude::*;

/// Até onde o lampejo se vê, de quanto em quanto ele vem e quanto dura.
pub const GLINT_REACH: f32 = 12.0;
pub const GLINT_PERIOD: f32 = 1.6;
pub const GLINT_FLASH: f32 = 0.3;

/// Uma sala até este tamanho é marcada inteira; num lugar maior, um círculo.
const ROOM_MARKED_WHOLE: (f32, f32) = (16.0, 18.0);
const MARK_RADIUS: f32 = 5.0;
/// O meio do círculo cai nesta grade: nunca diz o ponto exato.
const MARK_GRID: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glint {
    pub at: Vec3,
    /// 1 de perto; maior de longe, para não sumir na imagem.
    pub size: f32,
    pub is_clue: bool,
}

impl Glint {
    /// Onde e de que tamanho desenhar a estrela.
    pub fn place(&self) -> Transform {
        let s = self.size;
        Transform { x: Vec3::X.scale(s), y: Vec3::Y.scale(s), z: Vec3::Z.scale(s), translation: self.at }
    }
}

/// A região de um papel na planta: uma sala, ou um círculo.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub center: Vec3,
    pub area: Area,
    pub round: bool,
}

impl Region {
    pub fn around(at: Vec3) -> Region {
        let room =
            zone_of(at).map(|zone| ZONES[zone].area).filter(|a| a.width <= ROOM_MARKED_WHOLE.0 && a.depth <= ROOM_MARKED_WHOLE.1);
        match room {
            Some(a) => Region { center: v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5), area: a, round: false },
            None => {
                let snap = |v: f32| (v / MARK_GRID).round() * MARK_GRID;
                let center = v3(snap(at.x), 0.0, snap(at.z));
                let area = Area {
                    x: center.x - MARK_RADIUS,
                    z: center.z - MARK_RADIUS,
                    width: MARK_RADIUS * 2.0,
                    depth: MARK_RADIUS * 2.0,
                };
                Region { center, area, round: true }
            }
        }
    }

    /// Se o ponto cai dentro da marca.
    pub fn holds(&self, at: Vec3) -> bool {
        if self.round { flat_distance(self.center, at) <= MARK_RADIUS } else { self.area.holds(at) }
    }
}

impl Thing {
    /// Das coisas soltas, as que se procuram.
    pub fn glints(self) -> bool {
        matches!(self, Thing::Bandage | Thing::Key | Thing::Fuse | Thing::Crowbar)
    }
}

impl Office {
    /// De onde sai o lampejo de um papel: um pouco fora da mesa ou da parede.
    pub fn glint_of(&self, place: CluePlace) -> Vec3 {
        let off = if place.flat { v3(0.0, 0.09, 0.0) } else { turn_y(v3(0.0, 0.0, 0.06), radians(place.turn)) };
        place.at.add(off)
    }

    /// Tudo o que pisca, visto ou não daqui, e qual papel é, se for um.
    pub fn glint_spots(&self) -> Vec<(Vec3, Option<Clue>)> {
        let mut all: Vec<(Vec3, Option<Clue>)> = CLUES
            .into_iter()
            .filter(|clue| !self.puzzles.has_read(*clue) && !clue.is_dormant())
            .map(|clue| {
                // O que está trancado no armário pisca por fora: há algo ali dentro.
                let at = match (self.is_clue_out(clue), self.clue_cupboard(clue)) {
                    (true, _) => self.glint_of(self.clue_place(clue)),
                    (false, Some(i)) => {
                        let b = self.cupboards[i].front();
                        b.lo.add(b.hi).scale(0.5)
                    }
                    (false, None) => STASHES[ST_HR].stand.point(v3(0.12, 1.15, 0.38)),
                };
                (at, Some(clue))
            })
            .collect();
        let up = v3(0.0, 0.2, 0.0);
        all.extend(self.pickups.iter().filter(|p| !p.taken).map(|p| (p.spot.at.add(up), None)));
        all.extend(self.loose.iter().filter(|l| l.thing.glints()).map(|l| (l.at.add(up), None)));
        let boxes = AMMO_BOXES.into_iter().enumerate().filter(|(i, _)| self.is_box_there(*i));
        all.extend(boxes.map(|(_, at)| (at.add(up), None)));
        let aid = AID_BOXES.into_iter().zip(self.aid.taken).filter(|(_, taken)| !taken);
        all.extend(aid.map(|(stand, _)| (stand.point(v3(0.0, 0.0, 0.2)), None)));
        // O crachá provisório e as chaves.
        all.extend(FINDS.into_iter().filter_map(|find| self.find_at(find)).map(|at| (at.add(up), None)));
        all
    }

    /// Os lampejos acesos neste instante, ao alcance de quem joga. Paredes os tapam como a tudo.
    pub fn glints(&self) -> Vec<Glint> {
        let spots = self.glint_spots().into_iter().enumerate();
        spots
            .filter_map(|(i, (at, clue))| {
                let gap = flat_distance(self.player.at, at);
                // Cada um no seu tempo.
                let phase = (self.elapsed + i as f32 * 0.37).rem_euclid(GLINT_PERIOD);
                (gap <= GLINT_REACH && phase < GLINT_FLASH).then(|| {
                    let swell = (PI * phase / GLINT_FLASH).sin().max(0.0);
                    let size = (0.35 + 0.65 * swell) * (gap / 4.0).clamp(1.0, 2.6);
                    Glint { at, size, is_clue: clue.is_some() }
                })
            })
            .collect()
    }

    /// As regiões a procurar: só dos objetos de que ele já ouviu falar e ainda não leu.
    pub fn marks(&self) -> Vec<(Clue, Region)> {
        CLUES
            .into_iter()
            .filter(|clue| self.puzzles.is_wanted(*clue) && !self.puzzles.has_read(*clue))
            .map(|clue| (clue, Region::around(self.clue_place(clue).at)))
            .collect()
    }

    /// O que o painel pede, a quem ainda não sabe a resposta. Onde procurar é com quem joga.
    pub fn briefing_text(&self, job: Job) -> (String, Vec<&'static str>) {
        let (title, text) = match job {
            Job::Mail => ("PEDE 4 NÚMEROS", "Trocaram a senha. Alguém avisou por escrito."),
            Job::Network => ("4 CABOS, 4 PORTAS", "Nada marcado aqui. Quem cuida disso é o suporte."),
            Job::Power => ("6 ALAVANCAS", "Tem uma ordem certa. O eletricista esteve no andar hoje."),
            Job::Screen => ("PEDE 4 NÚMEROS", "Senha de telão sempre está colada por perto."),
            Job::Version => ("QUAL VERSÃO?", "A que estava no ar antes de a tarefa mudar. Aqui não aparecem as horas."),
        };
        (title.to_string(), vec![text])
    }
}
