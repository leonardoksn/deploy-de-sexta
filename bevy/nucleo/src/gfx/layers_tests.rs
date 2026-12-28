//! A regra das camadas: em nenhuma tela um texto cai em cima de outro, e nada de fora entra no aparelho.
//! Desenha cada tela de verdade, sem janela, e confere onde cada texto caiu.

use crate::prelude::*;
use super::rl::{Owner, Rect};

/// Formas de janela: quadrada como o bloco, larga, muito larga e a de um monitor comum.
const WINDOWS: [(f32, f32); 4] = [(960.0, 720.0), (1280.0, 720.0), (1920.0, 1080.0), (3440.0, 1440.0)];

const LINE: &str = "Sem energia no andar: use a lanterna (F). Saída só com crachá. O seu está no bolso dele.";

struct Stage {
    screens: Screens,
    session: Session,
}

impl Stage {
    fn new() -> Stage {
        let font = Font::parse(include_str!("../../../../assets/fonts/deploy_pixel.fnt"));
        let plan = Plan::build(font.clone());
        let mut session = Session::new(&plan, 1);
        session.with_villain = false;
        session.start_attempt();
        session.office.visited = [true; ZONES.len()];
        for clue in CLUES {
            session.office.puzzles.read_clue(clue);
        }
        let screens = Screens::new(font).expect("as figuras fazem parte do programa");
        Stage { screens, session }
    }

    /// Tudo o que se quer dizer ao mesmo tempo.
    fn busy(&mut self) {
        let h = &mut self.session.hud;
        h.take(&Cue::Line { who: Speaker::Player, text: LINE.to_string(), seconds: 5.0, subtitle: true }, 5.0);
        h.take(&Cue::Notice("O que você ler pelo andar fica guardado na mochila [B].".to_string()), 5.0);
        h.take(&Cue::Message { sender: "Portaria".to_string(), text: LINE.to_string(), urgent: true }, 5.0);
        h.show_objective(LINE);
        let o = &mut self.session.office;
        for (sender, text) in [("Portaria", LINE), ("Diretoria", "Precisamos mostrar segunda.")] {
            o.speech.read.push((sender.to_string(), text.to_string()));
        }
        o.send("Portaria", "Mais uma.");
    }

    /// Desenha e confere. `name` diz qual tela falhou.
    fn check(&mut self, name: &str) {
        for (width, height) in WINDOWS {
            let frame = Frame::of(width, height);
            self.screens.fit(frame);
            rl::take_told();
            self.screens.draw(&self.session);
            let told = rl::take_told();
            let name = format!("{name} em {width}x{height}");
            clear_of_each_other(&told, &name);
            let o = &self.session.office;
            let phone = o.shows_phone() && self.session.screen == Screen::Playing;
            let shell = phone_shell(frame);
            for t in &told {
                let (page_width, page_height) =
                    if t.page == rl::SCREEN_PAGE { (frame.width, frame.height) } else { PHONE_SCREEN };
                let r = t.to;
                assert!(
                    r.x >= -1.0 && r.y >= -1.0 && r.x + r.width <= page_width + 1.0 && r.y + r.height <= page_height + 1.0,
                    "{name}: «{}» sai da tela: {r:?}",
                    t.text
                );
                if phone && t.page == rl::SCREEN_PAGE {
                    let out = r.x + r.width <= shell.x
                        || r.x >= shell.x + shell.width
                        || r.y + r.height <= shell.z
                        || r.y >= shell.z + shell.depth;
                    assert!(out, "{name}: «{}» cobre o aparelho: {r:?} em {shell:?}", t.text);
                }
            }
            assert!(!phone || told.iter().any(|t| t.page != rl::SCREEN_PAGE), "{name}: o celular não foi pintado");
        }
    }
}

fn clear_of_each_other(told: &[rl::Told], name: &str) {
    for (i, a) in told.iter().enumerate() {
        for b in &told[i + 1..] {
            // A linha tem folga em cima e embaixo da tinta.
            let slack = 2.0;
            let apart = a.page != b.page
                || a.to.x + a.to.width <= b.to.x + 1.0
                || b.to.x + b.to.width <= a.to.x + 1.0
                || a.to.y + a.to.height <= b.to.y + slack
                || b.to.y + b.to.height <= a.to.y + slack;
            assert!(apart, "{name}: «{}» em cima de «{}»: {:?} e {:?}", a.text, b.text, a.to, b.to);
        }
    }
}

fn hold_phone(o: &mut Office, page: PhonePage, scroll: usize) {
    o.player.handset = Handset { page, scroll, ..Handset::held(1.0) };
}

#[test]
fn layers_every_page_of_the_phone_with_everything_being_said() {
    let mut s = Stage::new();
    s.busy();
    for page in [PhonePage::Home, PhonePage::Objectives, PhonePage::Messages, PhonePage::Lamp] {
        let entries = s.session.office.page_entries(page).len().max(1);
        for scroll in 0..entries {
            hold_phone(&mut s.session.office, page, scroll);
            s.check(&format!("{page:?} {scroll}"));
        }
    }
    // Com a lanterna marcada para acender, e com o cursor do mouse sobre a tela.
    s.session.office.player.handset = Handset { relight: true, pointer: Some((200.0, 120.0)), ..Handset::held(1.0) };
    for page in [PhonePage::Home, PhonePage::Lamp] {
        s.session.office.player.handset.page = page;
        s.check(&format!("{page:?} com o mouse"));
    }
}

#[test]
fn layers_the_paper_plan_with_everything_being_said() {
    let mut s = Stage::new();
    s.busy();
    for wing in WINGS {
        s.session.office.player.paper = PaperMap::held(wing);
        s.check(&format!("planta {wing:?}"));
    }
    s.session.office.without_villain();
    s.session.office.start_fire();
    s.check("planta com o fogo");
}

#[test]
fn layers_the_hud_alone_in_a_fire_and_in_the_fight() {
    let mut s = Stage::new();
    s.busy();
    s.check("andando");
    s.session.office.without_villain();
    s.session.office.start_fire();
    s.check("fogo");
    hold_phone(&mut s.session.office, PhonePage::Messages, 0);
    s.check("fogo com o celular");
    s.session.office.fire = None;
    s.session.office.take_gun();
    s.session.office.showdown.rounds = 0;
    s.session.office.summon(v3(6.6, 0.0, -46.6), 0.0);
    s.session.office.player.handset = Handset::default();
    s.check("luta");
    hold_phone(&mut s.session.office, PhonePage::Objectives, 0);
    s.check("luta com o celular");
}

#[test]
fn layers_backpack_chest_panels_and_papers() {
    let mut s = Stage::new();
    s.busy();
    s.session.office.pack.is_open = true;
    for thing in [Thing::Extinguisher, Thing::Key, Thing::Coffee, Thing::Fuse] {
        s.session.office.stow(Carried { thing, charge: 0.6 });
    }
    for find in FINDS {
        s.session.office.pockets.take(find);
    }
    s.session.office.take_gun();
    s.session.office.mission.has_badge = true;
    s.check("mochila");
    // Sem ninguém falando, a linha dos bolsos aparece.
    s.session.hud = Hud::default();
    s.check("mochila com os bolsos cheios");
    s.session.office.pack.is_open = false;
    s.session.office.chest.is_open = true;
    s.check("baú");
    s.session.office.chest.is_open = false;
    // O papel recém-pego e os itens do inventário se examinam na mesma tela, de frente e de costas.
    for clue in CLUES {
        s.session.office.read_clue(clue);
        s.check(&format!("papel {clue:?}"));
        if let Some(exam) = &mut s.session.office.pack.exam {
            exam.flip()
        }
        s.check(&format!("verso do papel {clue:?}"));
    }
    s.session.office.close_panel();
    s.session.office.pack.is_open = true;
    for row in [Tier::Pack, Tier::Pockets, Tier::Papers] {
        for (i, item) in s.session.office.row_items(row).into_iter().enumerate() {
            (s.session.office.pack.row, s.session.office.pack.cursor, s.session.office.pack.column) = (row, i.min(3), i);
            s.session.office.pack.exam = None;
            s.check(&format!("ficha {item:?}"));
            let Some(item) = item else { continue };
            for back in [false, true] {
                let mut exam = Exam::of(item, false);
                if back {
                    exam.flip()
                }
                s.session.office.pack.exam = Some(exam);
                s.check(&format!("exame {item:?} {back}"));
            }
        }
    }
    s.session.office.pack = Pack::default();
    for job in JOBS {
        s.session.office.panel = Some(Panel::Job(job));
        s.session.office.hand.raise = 1.0;
        s.check(&format!("painel {job:?}"));
    }
    // Sem os papéis, o painel diz o que falta.
    s.session.office.puzzles = Puzzles::new(1);
    for job in JOBS {
        s.session.office.panel = None;
        s.session.office.open_panel(job);
        s.session.office.hand.raise = 1.0;
        s.check(&format!("painel sem pista {job:?}"));
    }
}

#[test]
fn layers_pause_and_the_other_menus() {
    let mut s = Stage::new();
    s.busy();
    hold_phone(&mut s.session.office, PhonePage::Messages, 0);
    s.session.screen = Screen::Paused;
    s.check("pausa");
    s.session.in_options = true;
    s.check("opções");
    s.session.in_options = false;
    for screen in [Screen::Caught, Screen::Won, Screen::Title] {
        s.session.screen = screen;
        s.check(&format!("{screen:?}"));
    }
}

/// Só aqui: na raylib isto pede uma placa de vídeo.
#[test]
fn coarse_a_figure_is_swapped_for_the_size_it_takes_in_whole_pixels_and_goes_with_its_owner() {
    let owner = Owner::Panel(9);
    let big = rl::owned_by(owner, || super::coarse::figure(&vec![[200, 100, 50, 255]; 300 * 200], 300));
    let from = Rect { x: 30.0, y: 0.0, width: 90.0, height: 60.0 };
    let to = Rect { x: 10.4, y: 5.6, width: 30.0, height: 20.0 };
    let (small, piece, place) = super::coarse::on_grid(big, from, to);
    assert_eq!((small.width, small.height), (100, 67));
    assert_eq!((piece.x, piece.width, place.x, place.y, place.width), (10.0, 30.0, 10.0, 6.0, 30.0));
    assert_eq!(super::coarse::on_grid(big, from, to).0.id, small.id, "a mesma versão serve de novo");
    rl::release(owner);
    assert_eq!(super::coarse::on_grid(big, from, to).0.id, big.id, "foi embora com o dono")
}
