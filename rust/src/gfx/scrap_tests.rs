//! O que se anota à mão: o caderno tem de caber nas folhas.

use super::pen::Letters;
use super::exam_screen::page_of;
use super::scrap::*;
use crate::prelude::*;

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
