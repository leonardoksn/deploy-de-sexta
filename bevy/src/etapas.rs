//! As duas formas do monstro: que corpo aparece agora, o tamanho dele, e o corte em que ele passa de uma à outra.
//! Cada forma é um arquivo, com os mesmos ossos e as mesmas animações. O que muda de regra com a forma não é daqui.

use bevy::prelude::*;

pub const LAST: u8 = 2;

/// A forma em que ele está. Quem a muda é a partida (`Villain::body`), no começo do corte; nas fotos, `DEPLOY_ETAPA=2` a prende.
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
    let wanted = now.office().villain.body as u8;
    if !stage.1 && stage.0 != wanted {
        stage.0 = wanted
    }
}

/// O corte em que ele passa à segunda forma.
pub const CUT: &str = "crescendo";
/// Quando um corpo toma o lugar do outro: nos dois arquivos ele está encolhido, dentro do manto fechado.
const SWAP: f32 = 1.2;
/// Entre que segundos ele cresce, e o tamanho com que a segunda forma começa: o da primeira.
const GROWS: (f32, f32) = (SWAP, 2.1);
const FROM: f32 = 2.38 / 3.10;

/// O corpo que aparece neste segundo da animação.
pub fn body_at(stage: u8, clip: &str, second: Option<f32>) -> u8 {
    if clip == CUT && second.is_some_and(|second| second < SWAP) { 1 } else { stage }
}

/// O tamanho dele agora: no corte, pelo segundo da animação.
pub fn size_during(body: u8, clip: &str, second: Option<f32>) -> f32 {
    let Some(second) = second.filter(|_| clip == CUT && body == LAST) else { return 1.0 };
    let t = ((second - GROWS.0) / (GROWS.1 - GROWS.0)).clamp(0.0, 1.0);
    FROM + (1.0 - FROM) * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> String {
        let file = std::fs::read(format!("{}/modelos/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        String::from_utf8(file[20..20 + size].to_vec()).unwrap()
    }

    /// Os nomes das animações de um arquivo, em ordem.
    fn clips_in(name: &str) -> Vec<String> {
        let text = file(name);
        let all = text.split_once("\"animations\":[").unwrap().1;
        let all = all.split_once("\"materials\":").map_or(all, |(before, _)| before);
        let mut names: Vec<_> =
            all.split("\"name\":\"").skip(1).map(|rest| rest.split_once('"').unwrap().0.to_string()).collect();
        names.sort();
        names
    }

    #[test]
    fn the_second_body_does_all_the_first_does_and_the_market_gestures() {
        let first = clips_in("vilao.glb");
        let (only, both): (Vec<_>, Vec<_>) = clips_in("vilao_2.glb").into_iter().partition(|clip| !first.contains(clip));
        assert_eq!(first, both);
        assert_eq!(only, ["arrancando_lampada", "correndo_no_chao", "cravando", "dobrando_portao", "rasgando"]);
        for name in ["parado", "arrombando", "refazendo", CUT, "de_joelhos", "levantando_dos_joelhos"] {
            assert!(first.iter().any(|clip| clip == name), "falta {name}")
        }
    }

    #[test]
    fn the_second_body_only_comes_in_the_middle_of_the_cut() {
        assert_eq!(body_at(1, "andando", None), 1);
        assert_eq!(body_at(2, "andando", None), 2);
        assert_eq!(body_at(2, CUT, Some(0.0)), 1);
        assert_eq!(body_at(2, CUT, Some(SWAP)), 2);
        assert_eq!(body_at(2, CUT, Some(3.0)), 2)
    }

    #[test]
    fn he_only_grows_during_the_cut() {
        let size = |second: f32| size_during(body_at(2, CUT, Some(second)), CUT, Some(second));
        // Na troca, os dois têm a mesma altura.
        assert_eq!((size(0.0), size(SWAP), size(3.0)), (1.0, FROM, 1.0));
        assert!((12..30).all(|i| size(i as f32 / 10.0) <= size((i + 1) as f32 / 10.0)));
        assert_eq!(size_during(2, "andando", Some(1.3)), 1.0)
    }
}
