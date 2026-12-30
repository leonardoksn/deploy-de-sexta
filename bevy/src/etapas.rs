//! As etapas do corpo do monstro: que partes aparecem em cada uma, que animação toma o lugar de outra, e o tamanho dele.
//! Uma parte é um material do `vilao.glb`. O que muda de regra a cada etapa não é daqui.

use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;

pub const LAST: u8 = 4;

/// O corpo em que ele está. Quem o muda é a partida (`Villain::body`); nas fotos, `DEPLOY_ETAPA=3` a prende.
#[derive(Resource)]
pub struct BodyStage(pub u8, bool);

impl Default for BodyStage {
    fn default() -> BodyStage {
        let asked: Option<u8> = std::env::var("DEPLOY_ETAPA").ok().and_then(|text| text.parse().ok());
        BodyStage(asked.unwrap_or(1).clamp(1, LAST), asked.is_some())
    }
}

/// Vem antes de `direct`.
pub fn follow_the_match(mut stage: ResMut<BodyStage>, now: Res<crate::partida::Match>) {
    // A partida só conhece duas formas. A segunda é, por ora, o último corpo do arquivo.
    let wanted = if now.office().villain.body == nucleo::prelude::SECOND_FORM { LAST } else { 1 };
    if !stage.1 && stage.0 != wanted {
        stage.0 = wanted
    }
}

/// Cada parte, e da etapa em que chega à última em que fica. O que não está aqui aparece sempre. As etapas 5 e 6 entram
/// como mais linhas.
const PARTS: [(&str, u8, u8); 6] = [
    ("manto", 1, 1),
    ("manto_2", 2, 3),
    ("manto_4", 4, u8::MAX),
    ("chifres_3", 3, u8::MAX),
    ("chifres_4", 4, u8::MAX),
    ("fenda_2", 4, u8::MAX),
];

/// O que cada etapa faz no lugar do que fazia. As que faltam são as mesmas de antes.
const CLIPS: [(&str, u8, &str); 11] = [
    ("encarando", 2, "encarando_2"),
    ("parado", 3, "parado_3"),
    ("andando", 3, "andando_3"),
    ("correndo", 3, "correndo_3"),
    ("estreito_correndo", 3, "estreito_correndo_3"),
    ("golpeando", 3, "golpeando_3"),
    ("parado", 4, "parado_4"),
    ("andando", 4, "andando_4"),
    ("correndo", 4, "correndo_3"),
    ("estreito", 4, "estreito_4"),
    ("estreito_correndo", 4, "estreito_correndo_4"),
];

/// Quanto o corpo cresce na etapa 4: é com isso que os chifres chegam ao teto.
const GROWN: f32 = 1.12;
/// Entre que segundos de `crescendo` ele cresce.
const GROWS: (f32, f32) = (1.2, 2.1);

/// `None` se esta parte não é de etapa nenhuma.
fn is_seen(material: &str, stage: u8) -> Option<bool> {
    PARTS.iter().find(|(name, ..)| *name == material).map(|(_, from, to)| (*from..=*to).contains(&stage))
}

pub fn is_cloak(material: &str) -> bool {
    material == "manto" || material.starts_with("manto_")
}

/// A animação que esta etapa usa onde a primeira usaria `clip`.
pub fn clip_at(stage: u8, clip: &'static str) -> &'static str {
    let of_this = CLIPS.iter().filter(|(base, from, _)| *base == clip && *from <= stage);
    of_this.max_by_key(|(_, from, _)| *from).map_or(clip, |(.., name)| name)
}

/// O nome de sempre de uma animação de etapa: `correndo_3` anda e se mistura como `correndo`.
pub fn base_of(clip: &str) -> &str {
    clip.trim_end_matches(|c: char| c.is_ascii_digit()).strip_suffix('_').unwrap_or(clip)
}

/// O corte em que ele passa à etapa 4.
const CUT: &str = "crescendo";

/// O tamanho dele agora: no corte, pelo segundo da animação.
pub fn size_during(stage: u8, clip: &str, second: Option<f32>) -> f32 {
    second.filter(|_| clip == CUT).map_or(size_of(stage), size_in_the_cut)
}

fn size_of(stage: u8) -> f32 {
    if stage < LAST { 1.0 } else { GROWN }
}

fn size_in_the_cut(second: f32) -> f32 {
    let t = ((second - GROWS.0) / (GROWS.1 - GROWS.0)).clamp(0.0, 1.0);
    1.0 + (GROWN - 1.0) * t * t * (3.0 - 2.0 * t)
}

/// Esconde o que não é desta etapa. Vem depois de `direct`, que mostra e esconde o corpo e a fenda inteiros.
pub fn show_the_stage(stage: Res<BodyStage>, mut parts: Query<(&GltfMaterialName, &mut Visibility)>) {
    for (material, mut seen) in &mut parts {
        match is_seen(&material.0, stage.0) {
            Some(false) => {
                seen.set_if_neq(Visibility::Hidden);
            }
            Some(true) if is_cloak(&material.0) => {
                seen.set_if_neq(Visibility::Inherited);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names_in_the_file() -> String {
        let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/modelos/vilao.glb")).unwrap();
        let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        String::from_utf8(file[20..20 + size].to_vec()).unwrap()
    }

    #[test]
    fn every_part_and_every_animation_is_in_the_file() {
        let text = names_in_the_file();
        let new = ["arrombando", "refazendo", "crescendo", "de_joelhos", "levantando_dos_joelhos"];
        for name in PARTS.iter().map(|p| p.0).chain(CLIPS.iter().map(|c| c.2)).chain(new) {
            assert!(text.contains(&format!("\"name\":\"{name}\"")), "falta {name}")
        }
    }

    #[test]
    fn he_wears_one_cloak_at_a_time_and_the_first_body_has_nothing_new() {
        for stage in 1..=LAST + 2 {
            let cloaks = PARTS.iter().filter(|(name, ..)| is_cloak(name) && is_seen(name, stage) == Some(true)).count();
            assert_eq!(cloaks, 1, "etapa {stage}")
        }
        let first: Vec<_> = PARTS.iter().filter(|(name, ..)| is_seen(name, 1) == Some(true)).map(|p| p.0).collect();
        assert_eq!(first, ["manto"]);
        assert_eq!(is_seen("pele", 1), None)
    }

    #[test]
    fn a_stage_keeps_what_the_one_before_did_unless_it_has_its_own() {
        assert_eq!(clip_at(1, "correndo"), "correndo");
        assert_eq!(clip_at(3, "encarando"), "encarando_2");
        assert_eq!(clip_at(4, "golpeando"), "golpeando_3");
        assert_eq!(clip_at(4, "parado"), "parado_4");
        assert_eq!(clip_at(4, "caindo"), "caindo");
        assert_eq!((base_of("correndo_3"), base_of("golpeando_porta")), ("correndo", "golpeando_porta"))
    }

    #[test]
    fn he_only_grows_during_the_cut() {
        assert_eq!((size_in_the_cut(0.0), size_in_the_cut(3.0)), (size_of(3), size_of(4)));
        assert!((0..30).all(|i| size_in_the_cut(i as f32 / 10.0) <= size_in_the_cut((i + 1) as f32 / 10.0)))
    }
}
