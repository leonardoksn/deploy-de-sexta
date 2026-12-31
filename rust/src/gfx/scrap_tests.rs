//! O que se anota à mão: tudo o que as pistas dizem tem de poder ser escrito.

use super::pen::{Face, Letters};
use super::exam_screen::page_of;
use super::scrap::*;
use crate::prelude::*;

/// Um sinal que a letra não tem some sem aviso, e "1/3" vira "13".
#[test]
fn scrap_every_sign_of_the_clues_can_be_written() {
    let letters = Letters::read().unwrap();
    let mut all = Vec::new();
    for seed in 1..12 {
        let mut o = quiet_office(seed);
        for job in JOBS {
            let (title, hints) = o.briefing_text(job);
            all.push(title.to_lowercase());
            all.extend(hints.into_iter().map(|hint| hint.to_string()));
        }
        for clue in CLUES {
            o.puzzles.read_clue(clue);
            let card = clue.job().and_then(|job| o.clue_card(job));
            all.extend(card.into_iter().flat_map(|card| [card.heading.to_lowercase(), card.text]))
        }
    }
    for text in all {
        let missing = |sign: &char| !sign.is_whitespace() && !letters.has(Face::Hand, *sign);
        assert_eq!(legible(&text).chars().find(missing), None, "{text}")
    }
}

/// Com tudo anotado, cada página do caderno é escrita no tamanho normal e não passa do pé, em qualquer sorteio.
#[test]
fn scrap_every_page_of_the_full_notebook_fits() {
    let letters = Letters::read().unwrap();
    for seed in 1..6 {
        let mut o = quiet_office(seed);
        EVENTS.into_iter().for_each(|event| o.jot(Jot::Of(event)));
        EVIDENCES.into_iter().for_each(|evidence| o.jot(Jot::Seen(evidence)));
        let pages = o.notebook_pages();
        assert!(pages.len() > 2);
        for (i, page) in pages.iter().enumerate() {
            assert!(!matches!(page.last(), Some(Written::Title(_))), "título sozinho no pé da página {i}");
            let foot = foot_of(&letters, &page_of(page, i + 1));
            assert!(foot <= 1.0, "página {i}: {foot}")
        }
    }
}
