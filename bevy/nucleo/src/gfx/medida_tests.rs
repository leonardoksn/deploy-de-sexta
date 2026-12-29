//! Quanto leva pintar cada tela no quadro em que ela abre, e um resumo exato do que foi pintado, para comparar
//! antes e depois de uma mudança: `cargo test --release -p nucleo medida_ -- --ignored --nocapture`.

use super::rl;
use crate::prelude::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

struct Stage {
    screens: Screens,
    session: Session,
}

impl Stage {
    fn new() -> Stage {
        let font = Font::parse(include_str!("../../../../assets/fonts/deploy_pixel.fnt"));
        let mut session = Session::new(&Plan::build(font.clone()), 16);
        session.with_villain = false;
        session.start_attempt();
        let mut screens = Screens::new(font).expect("as figuras fazem parte do programa");
        screens.fit(Frame::of(1280.0, 720.0));
        Stage { screens, session }
    }

    fn office(&mut self) -> &mut Office {
        &mut self.session.office
    }

    /// Um quadro: quantos milissegundos, e o resumo das figuras novas e do lugar de cada uma.
    fn frame(&self) -> (f32, u64) {
        let began = Instant::now();
        self.screens.draw(&self.session);
        let spent = began.elapsed().as_secs_f32() * 1000.0;
        let mut sum = DefaultHasher::new();
        for picture in rl::take_pictures().0 {
            (picture.width, picture.pixels).hash(&mut sum)
        }
        for page in [self.screens.phone.id, rl::SCREEN_PAGE] {
            for mark in rl::take_page(page) {
                let (a, b) = (mark.from, mark.to);
                let place = [a.x, a.y, a.width, a.height, b.x, b.y, b.width, b.height].map(f32::to_bits);
                (place, [mark.color.r, mark.color.g, mark.color.b, mark.color.a]).hash(&mut sum)
            }
        }
        (spent, sum.finish())
    }

    /// O tempo que passa no jogo entre saber de uma coisa e abri-la.
    fn settle(&self) {
        for _ in 0..JOBS.len() {
            self.frame();
        }
        std::thread::sleep(std::time::Duration::from_millis(500))
    }

    fn tell(&self, name: &str) {
        let ((first, sum), (second, _)) = (self.frame(), self.frame());
        println!("{first:7.1} ms, depois {second:5.1} | {name} | {sum:016x}")
    }
}

#[test]
#[ignore = "medida"]
fn medida_de_cada_tela_no_quadro_em_que_abre() {
    let mut s = Stage::new();
    // A pintura dos painéis e do que mais se adianta acontece atrás da tela do título.
    std::thread::sleep(std::time::Duration::from_secs(8));
    s.tell("andando");
    // E o que se adianta por saber da partida, enquanto se anda até o primeiro papel.
    std::thread::sleep(std::time::Duration::from_secs(4));
    for page in [PhonePage::Home, PhonePage::Objectives, PhonePage::Messages, PhonePage::Lamp] {
        s.office().player.handset = Handset { page, ..Handset::held(1.0) };
        s.tell(&format!("celular {page:?}"))
    }
    s.office().player.handset = Handset::default();
    // Como no jogo: chega-se perto dela, e pegar já a abre.
    let home = s.office().player.at;
    s.office().player.at = v3(PLAN_AT.x, home.y, PLAN_AT.z);
    s.settle();
    s.office().take_find(Find::Plan);
    s.office().player.paper = PaperMap::held(Wing::Floor);
    s.tell("planta, ao pegar");
    s.settle();
    s.office().player.at = home;
    s.settle();
    for wing in WINGS {
        s.office().player.paper = PaperMap::held(wing);
        s.tell(&format!("planta {wing:?}"));
        s.settle()
    }
    let wing = WINGS.into_iter().find(|wing| wing.holds(s.session.office.player.at)).unwrap_or(WINGS[0]);
    s.office().player.paper = PaperMap::held(wing);
    s.tell("planta de onde se está");
    s.office().player.at.x += 1.5;
    s.tell("planta, andando com ela");
    s.office().visited = [true; ZONES.len()];
    // A folha à vista só é trocada depois que a nova seca.
    s.settle();
    s.tell("planta, com uma anotação nova");
    s.office().player.paper = PaperMap::default();
    for clue in CLUES {
        s.office().read_clue(clue);
        s.tell(&format!("papel {clue:?}"));
        s.settle();
        if let Some(exam) = &mut s.office().pack.exam {
            exam.yaw = 5
        }
        s.tell(&format!("papel {clue:?}, girando"));
        s.office().close_panel();
        s.office().pack.exam = None
    }
    for thing in [Thing::Extinguisher, Thing::Key, Thing::Bandage, Thing::Fuse] {
        s.office().stow(Carried { thing, charge: 0.6 });
    }
    for find in FINDS {
        s.office().pockets.take(find)
    }
    s.office().mission.has_badge = true;
    s.office().pack.is_open = true;
    s.tell("inventário");
    let things = THINGS.map(Kept::Carried).into_iter().chain(FINDS.map(Kept::Pocket)).chain([Kept::Badge]);
    for item in things {
        s.office().pack.exam = Some(Exam::of(item, false));
        s.tell(&format!("exame {item:?}"))
    }
    s.office().pack = Pack::default();
    s.office().chest.is_open = true;
    s.tell("baú");
    s.office().chest.is_open = false;
    s.settle();
    for job in JOBS {
        s.office().panel = Some(Panel::Job(job));
        s.office().hand.raise = 1.0;
        s.tell(&format!("painel {job:?}"))
    }
    s.office().puzzles = Puzzles::new(16);
    s.settle();
    for job in JOBS {
        s.office().panel = None;
        s.office().open_panel(job);
        s.office().hand.raise = 1.0;
        s.tell(&format!("painel sem pista {job:?}"))
    }
}
