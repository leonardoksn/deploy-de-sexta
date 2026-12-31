//! Os painéis e os papéis deles.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    pub(super) fn puzzles(&mut self) {
        for (i, job) in JOBS.into_iter().enumerate() {
            let name = ["disjuntores", "cabos", "terminal", "teclado", "computador"][i];
            // Sem nenhum papel lido, como quem chega cedo.
            self.at_panel(job, false);
            self.panel_photo(name, "sem-pista");
            self.at_panel(job, true);
            self.panel_photo(name, "fechado");
            // No meio, com as setas.
            for _ in 0..[7, 9, 2, 2, 1][i] {
                self.known_touch(job);
                self.wait(6);
            }
            self.office().end_room_cut();
            self.wait(20);
            self.panel_photo(name, "teclado");
            // O mesmo com o mouse, que segura ou aperta alguma coisa.
            let (part, grip) = match job {
                Job::Power => (Part::Lever(self.office().puzzles.solutions.breakers[3] as usize), 9.0),
                Job::Network => (Part::Plug(2), 12.0),
                Job::Mail => (Part::Digit(5), 4.0),
                Job::Screen => (Part::Digit(8), 4.0),
            };
            let place = panel_parts(job).into_iter().find(|(of, _)| *of == part).map(|(_, a)| a).unwrap();
            let at = (place.x + place.width * 0.5, place.z + place.depth * 0.5 + grip);
            self.office().touch_panel(Touch { at, moved: true, click: job != Job::Power, ..Default::default() });
            if job == Job::Network {
                self.wait(4);
                self.office().touch_panel(Touch { at: (128.0, 108.0), moved: true, held: true, ..Default::default() });
                self.wait(30);
            } else {
                self.wait(1);
            }
            self.panel_photo(name, "mouse");
            // O erro, com o que ele acende.
            self.at_panel(job, true);
            let answer = self.office().puzzles.solutions;
            let wrong: Vec<Part> = match job {
                Job::Power => vec![Part::Lever(answer.breakers[5] as usize)],
                Job::Network => {
                    let port = |i: usize| Part::Port((answer.cables[i] as usize + 1) % CABLES);
                    (0..CABLES).flat_map(|i| [Part::Plug(i), port(i)]).collect()
                }
                Job::Mail => [[Part::Digit(9); CODE].as_slice(), &[Part::Enter]].concat(),
                Job::Screen => vec![Part::Digit(9); CODE],
            };
            for part in wrong {
                let place = panel_parts(job).into_iter().find(|(of, _)| *of == part).map(|(_, a)| a).unwrap();
                let at = (place.x + place.width * 0.5, place.z + place.depth * 0.6);
                self.office().touch_panel(Touch { at, moved: true, click: true, ..Default::default() });
                self.office().touch_panel(Touch { at, ..Default::default() });
                self.wait(3);
            }
            self.panel_photo(name, "erro");
            // Cada alavanca e a sala que ela acende.
            if job == Job::Power {
                self.at_panel(job, true);
                for lever in self.office().puzzles.solutions.breakers {
                    self.office().puzzles.cursor = usize::from(lever);
                    self.office().press_panel(job, Press::Use);
                    self.wait(28);
                    let room = self.office().puzzles.solutions.lever_rooms[usize::from(lever)];
                    self.panel_photo(name, &format!("sala-{}", room + 1))
                }
            }
            // E o acerto, que fica um instante à vista.
            self.at_panel(job, true);
            for _ in 0..200 {
                if self.office().panel.is_none() {
                    break;
                }
                self.known_touch(job);
                self.wait(3);
            }
            self.office().end_room_cut();
            self.wait(12);
            self.panel_photo(name, "acerto");
        }
        for clue in CLUES {
            let name = format!("{clue:?}").to_lowercase();
            self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
            let front = Errand::Read(clue).stand(self.office());
            let at = self.office().clue_place(clue).at;
            self.pose(front, at, true);
            self.office().without_villain();
            self.wait(20);
            self.look(at);
            self.session().hud = Hud::default();
            self.save(&format!("91-lugar-{name}"));
            self.session().hud = Hud::default();
            self.office().read_clue(clue);
            // O tempo de ele começar a comentar.
            self.wait(60);
            self.pass_cues();
            self.save(&format!("92-papel-{name}"));
        }
    }

    /// The four panels, the papers where they lie, one of them in close and the page of the phone.
    /// Diante de um painel aberto e já erguido, numa noite nova, com ou sem os papéis lidos.
    pub(super) fn at_panel(&mut self, job: Job, knows: bool) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        let front = Errand::Task(job).stand(self.office());
        let aim = Errand::Task(job).aim(self.office());
        self.pose(front, aim, true);
        self.office().without_villain();
        for clue in CLUES.into_iter().filter(|_| knows) {
            self.office().puzzles.read_clue(clue);
        }
        if knows {
            self.office().looked.seen = [true; EVIDENCES.len()];
            self.office().jot(Jot::Seen(Evidence::Intercom));
            self.office().jot(Jot::Seen(Evidence::DoorSheet))
        }
        if self.office().lacks(job).is_some() {
            self.office().finish_job(Job::Power);
            self.office().pockets.take(Find::Card)
        }
        self.office().open_panel(job);
        self.wait(30);
    }

    pub(super) fn known_touch(&mut self, job: Job) {
        if let Some(press) = self.office().known_press() {
            self.office().press_panel(job, press);
        }
    }

    pub(super) fn panel_photo(&mut self, name: &str, moment: &str) {
        self.pass_cues();
        self.session().hud = Hud::default();
        self.save(&format!("90-painel-{name}-{moment}"));
    }
}
