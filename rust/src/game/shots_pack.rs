//! A mochila, o exame de um item e o celular.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    /// A mochila com os curativos empilhados, aberta e fechada.
    pub(super) fn bandage_stacks(&mut self) {
        self.pose(v3(7.5, 0.0, -26.0), v3(7.5, 1.3, -30.0), true);
        let o = self.office();
        o.without_villain();
        o.pack = Pack::default();
        for thing in [Thing::Bandage, Thing::Bandage, Thing::Bandage, Thing::Bandage, Thing::Crowbar] {
            o.stow(Carried { thing });
        }
        self.wait(30);
        self.save("curativos-na-mao");
        self.office().pack.is_open = true;
        self.save("curativos-na-mochila")
    }

    /// A pilha de cartuchos: na mão, na mochila e no exame.
    pub(super) fn round_stacks(&mut self) {
        self.pose(v3(7.5, 0.0, -26.0), v3(7.5, 1.3, -30.0), true);
        let o = self.office();
        o.without_villain();
        o.pack = Pack::default();
        o.stow(Carried { thing: Thing::Crowbar });
        o.stow_rounds(16);
        o.choose_slot(1);
        self.wait(30);
        self.save("cartuchos-na-mao");
        let o = self.office();
        (o.pack.is_open, o.pack.cursor) = (true, 1);
        self.save("cartuchos-na-mochila");
        self.office().examine(Kept::Carried(Thing::Rounds), false);
        self.save("cartuchos-exame");
        self.office().pack = Pack::default()
    }

    /// O inventário e o exame de um item: as fileiras, a ficha, o cursor do mouse e os dois lados do que tem verso.
    pub(super) fn inventory(&mut self) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        self.wait(20);
        for thing in [Thing::Mug, Thing::Fuse, Thing::Stapler] {
            self.office().stow(Carried { thing });
        }
        for find in [Find::StorageKey, Find::ServiceKey, Find::Card] {
            self.office().pockets.take(find)
        }
        let read = [
            Clue::Email,
            Clue::Card,
            Clue::Roster,
            Clue::Receipt,
            Clue::Tag,
            Clue::Planner,
            Clue::Badge,
        ];
        for clue in read {
            self.office().read_clue(clue);
            self.office().close_panel()
        }
        self.wait(4);
        let open = Controls { pack_pressed: true, ..Controls::default() };
        self.office().tick(TICK, open);
        let mut shot = |shots: &mut Self, name: &str| {
            shots.wait(2);
            shots.session().hud = Hud::default();
            shots.save(&format!("inv-{name}"))
        };
        shot(self, "01-mochila");
        for slot in [1, 2] {
            self.office().pack.cursor = slot;
            shot(self, &format!("01-mochila-vaga-{}", slot + 1))
        }
        // O aviso, quem fala e a mensagem têm lugar embaixo das fileiras.
        self.office().pack.cursor = 0;
        self.wait(2);
        self.session().hud = Hud::default();
        self.session().hud.take(&Cue::Notice("O que você ler pelo andar fica guardado na mochila [B].".to_string()), 5.0);
        self.save("inv-01-mochila-com-aviso");
        (self.office().pack.row, self.office().pack.column) = (Tier::Pockets, 1);
        shot(self, "02-ficha-da-chave");
        (self.office().pack.row, self.office().pack.column) = (Tier::Papers, 1);
        shot(self, "03-ficha-do-cartao");
        // O mouse: a luva dos painéis, e a vaga debaixo dela realçada sem ser a escolhida.
        let cell = self.office().cell_area(Tier::Papers, 7);
        let over = PackTouch { at: (cell.x + 12.0, cell.z + 12.0), moved: true, ..PackTouch::default() };
        self.office().touch_pack(over);
        shot(self, "04-cursor-do-mouse");
        let key = card_key_area(CardKey::Examine);
        self.office().touch_pack(PackTouch { at: (key.x + 40.0, key.z + 7.0), moved: true, ..PackTouch::default() });
        shot(self, "05-botao-realcado");
        // Com armas, a bolsa de ombro e uma vaga livre.
        let before = std::mem::take(&mut self.office().pack);
        self.office().pockets.take(Find::Bag);
        for thing in [Thing::Crowbar, Thing::Bandage, Thing::Key] {
            self.office().stow(Carried { thing });
        }
        self.office().take_gun();
        self.office().stow_rounds(12);
        self.office().pack.is_open = true;
        shot(self, "06-armas");
        self.office().pack.cursor = 5;
        shot(self, "07-vaga-livre");
        self.office().pack = before;
        // A chave do depósito: de frente, de perfil, o verso com a fita, e o verso de perto.
        self.office().pack.pointer = None;
        let both_sides = |shots: &mut Self, item: Kept, name: &str, shot: &mut dyn FnMut(&mut Self, &str)| {
            shots.office().examine(item, false);
            shot(shots, &format!("{name}-frente"));
            if let Some(exam) = &mut shots.office().pack.exam {
                exam.flip()
            }
            shot(shots, &format!("{name}-verso"))
        };
        both_sides(self, Kept::Pocket(Find::StorageKey), "10-chave", &mut shot);
        if let Some(exam) = &mut self.office().pack.exam {
            exam.zoom_by(4);
            exam.turn(-4, 3)
        }
        shot(self, "10-chave-verso-perto");
        if let Some(exam) = &mut self.office().pack.exam {
            (exam.yaw, exam.pitch, exam.zoom) = (60, 20, 0)
        }
        shot(self, "10-chave-girada");
        // Os papéis, cada um no formato dele.
        for (clue, name) in [
            (Clue::Card, "20-cartao"),
            (Clue::Receipt, "21-recibo"),
            (Clue::Badge, "22-cracha"),
            (Clue::Email, "23-email"),
            (Clue::WorkOrder, "26-ordem"),
        ] {
            both_sides(self, Kept::Paper(clue), name, &mut shot)
        }
        // A meio caminho de virar, com o mouse arrastando, e de perto.
        self.office().examine(Kept::Paper(Clue::Receipt), false);
        let from = (160.0, 90.0);
        self.office().touch_pack(PackTouch { at: from, moved: true, click: true, held: true, ..PackTouch::default() });
        self.wait(1);
        let dragged = (96.0, -30.0);
        self.office().touch_pack(PackTouch { at: (from.0 + 32.0, from.1 - 10.0), moved: true, held: true, dragged, ..PackTouch::default() });
        shot(self, "30-recibo-arrastado");
        self.office().examine(Kept::Paper(Clue::Card), false);
        if let Some(exam) = &mut self.office().pack.exam {
            exam.flip();
            exam.zoom_by(3);
        }
        let leave = EXAM_LEAVE;
        self.office().touch_pack(PackTouch { at: (leave.x + 10.0, leave.z + 6.0), moved: true, ..PackTouch::default() });
        shot(self, "31-cartao-verso-perto");
        self.office().pack.pointer = None;
        // O aviso e a fala passam no alto; a legenda do item fica no pé.
        self.office().examine(Kept::Paper(Clue::Email), false);
        self.wait(2);
        self.session().hud = Hud::default();
        let line = Cue::Line { who: Speaker::Player, text: "Isso não vai subir sozinho.".to_string(), seconds: 5.0, subtitle: true };
        self.session().hud.take(&line, 5.0);
        self.session().hud.take(&Cue::Notice("O que você ler pelo andar fica guardado na mochila [B].".to_string()), 5.0);
        self.save("inv-32-email-com-fala-e-aviso");
        // As coisas da mochila e dos bolsos, com o modelo delas.
        let things = THINGS.map(Kept::Carried);
        for (i, item) in things.into_iter().chain([Kept::Pocket(Find::Card)]).enumerate() {
            self.office().examine(item, false);
            shot(self, &format!("4{i}-coisa"))
        }
        both_sides(self, Kept::Pocket(Find::Card), "50-segunda-via", &mut shot);
        // Os outros papéis, de frente e de costas.
        for clue in [
            Clue::Roster,
            Clue::Tag,
            Clue::Planner,
            Clue::WorkOrder,
            Clue::Minutes,
            Clue::Legend,
        ] {
            let name = format!("6-{clue:?}").to_lowercase();
            both_sides(self, Kept::Paper(clue), &name, &mut shot)
        }
        self.office().pack = Pack::default()
    }

    /// O celular, o exame e um papel abertos em salas de lentes diferentes, em pé e agachado: nada pode sair do quadro.
    pub(super) fn close_rooms(&mut self) {
        let rooms: [(&str, Vec3, Vec3); 6] = [
            ("servidores", v3(-9.9, 0.0, -45.33), v3(-11.8, 1.4, -45.1)),
            ("ti", v3(-20.0, 0.0, -24.0), v3(-25.0, 1.4, -26.0)),
            ("rh", v3(11.5, 0.0, -20.0), v3(14.0, 1.4, -19.0)),
            ("banheiro", v3(12.0, 0.0, -11.0), v3(15.0, 1.4, -9.0)),
            ("mesas", v3(-3.0, 0.0, -22.0), v3(-7.0, 1.4, -20.0)),
            ("corredor", v3(7.4, 0.0, -30.0), v3(7.4, 1.4, -40.0)),
        ];
        for (name, at, to) in rooms {
            for (posture, crouch) in [("em-pe", false), ("agachado", true)] {
                self.pose(at, to, false);
                self.office().without_villain();
                for _ in 0..40 {
                    self.office().tick(TICK, Controls { crouch, ..Controls::default() })
                }
                self.session().hud = Hud::default();
                self.office().player.handset = Handset::held(1.0);
                self.save(&format!("quadro-celular-{name}-{posture}"));
                self.office().player.handset = Handset::default();
            }
            self.office().stow(Carried { thing: Thing::Mug });
            self.office().tick(TICK, Controls { pack_pressed: true, ..Controls::default() });
            self.wait(2);
            self.office().examine(Kept::Carried(Thing::Mug), false);
            self.wait(2);
            self.session().hud = Hud::default();
            self.save(&format!("quadro-exame-{name}"));
            self.office().pack = Pack::default();
            self.office().read_clue(Clue::Email);
            self.session().hud = Hud::default();
            self.save(&format!("quadro-papel-{name}"));
            self.office().close_panel()
        }
    }

    /// O celular com quem joga escondido num armário, agachado e andando: o mouse sobre o botão do canto.
    pub(super) fn phone_away(&mut self) {
        let held = Handset { page: PhonePage::Objectives, ..Handset::held(1.0) };
        self.pose(v3(-27.1, 0.0, -25.9), v3(-27.1, 1.5, -20.0), false);
        self.office().without_villain();
        let here = self.office().player.at;
        let near = |a: &Hideout, b: &Hideout| a.place.entrance.distance(here).total_cmp(&b.place.entrance.distance(here));
        let i = self.office().hideouts.iter().enumerate().min_by(|a, b| near(a.1, b.1)).map_or(0, |(i, _)| i);
        self.office().enter_hiding(i);
        self.wait(30);
        self.session().hud = Hud::default();
        self.office().player.handset = held;
        self.point_at_phone(PHONE_DOWN);
        self.save("c-escondido-seta");
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), false);
        self.office().without_villain();
        self.office().player.crouching = true;
        self.wait(30);
        self.session().hud = Hud::default();
        self.office().player.handset = held;
        self.point_at_phone(PHONE_DOWN);
        self.save("c-agachado-seta");
        self.office().player.handset = Handset::default()
    }

    /// O celular: a tela inicial, cada aplicativo, o que o teclado e o mouse escolhem e a mensagem que chega com
    /// ele na mão. E o painel com o que se anotou ao lado.
    pub(super) fn phone(&mut self) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        self.session().hud = Hud::default();
        let held = |page| Handset { page, ..Handset::held(1.0) };
        self.office().player.handset = held(PhonePage::Home);
        self.save("c-inicio");
        self.office().player.handset.choice = 2;
        self.save("c-inicio-teclado-na-lanterna");
        self.office().player.handset = held(PhonePage::Home);
        self.point_at_phone(app_area(1, false));
        self.save("c-inicio-mouse-nas-mensagens");
        for (page, name) in [(PhonePage::Messages, "mensagens"), (PhonePage::Objectives, "fazer"), (PhonePage::Lamp, "lanterna")]
        {
            self.office().player.handset = held(page);
            self.save(&format!("c-{name}-vazia"));
        }
        self.office().player.handset = Handset { relight: true, ..held(PhonePage::Lamp) };
        self.save("c-lanterna-acesa");
        // Com a noite andada: outro passo, e mensagens velhas e novas.
        self.office().finish_job(Job::Network);
        self.pass_cues();
        self.session().hud = Hud::default();
        self.office().player.handset = held(PhonePage::Objectives);
        self.save("c-fazer-depois-da-rede");
        // As mensagens da noite, postas direto na lista: duas já vistas e uma que acabou de chegar.
        for (sender, text, minute) in
            [
                (name_of(FROM_THE_SYSTEM), line_of(FROM_THE_SYSTEM, 0), 0.0),
                (name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0), 1.0),
            ]
        {
            self.office().speech.read.push((sender.to_string(), text.to_string()));
            self.office().speech.read_at.push(60.0 * minute);
        }
        self.office().speech.see();
        self.office().speech.read.push((name_of(FROM_THE_TASK).to_string(), line_of(FROM_THE_TASK, 0).to_string()));
        self.office().speech.read_at.push(60.0 * 39.0);
        self.office().elapsed = 60.0 * 39.0;
        self.office().player.handset = Handset { choice: 1, ..held(PhonePage::Home) };
        self.save("c-inicio-com-mensagem-nova");
        self.office().player.handset = Handset { new_from: 2, ..held(PhonePage::Messages) };
        self.save("c-mensagens");
        self.office().player.handset.scroll = 1;
        self.save("c-mensagens-1");
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        // Diante de cada painel, com os papéis lidos: o que se anotou vai ao lado dele.
        for job in JOBS {
            let name = ["disjuntores", "cabos", "terminal", "teclado", "computador"][job.index()];
            self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
            let front = Errand::Task(job).stand(self.office());
            let aim = Errand::Task(job).aim(self.office());
            self.pose(front, aim, true);
            self.office().without_villain();
            for clue in CLUES {
                self.office().puzzles.read_clue(clue);
            }
            self.session().hud = Hud::default();
            self.office().open_panel(job);
            self.wait(2);
            for _ in 0..3 {
                if let Some(press) = self.office().known_press() {
                    self.office().press_panel(job, press);
                }
            }
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("c-painel-com-pista-{name}"));
        }
        self.office().player.handset = Handset::default();
        self.office().pack = Pack { is_open: true, ..Pack::default() };
        for find in FINDS {
            self.office().pockets.take(find);
        }
        self.save("c-trancas-bolsos");
        self.office().pack = Pack::default();
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().without_villain();
        // A mensagem chega com ele na mão, junto de um aviso e de uma legenda.
        self.office().player.handset = Handset::held(1.0);
        self.office().post(Mail::new(name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0), About::Anything));
        self.wait(2);
        self.pass_cues();
        self.session().hud.take(&Cue::Notice("Trancada.".to_string()), 5.0);
        self.save("c-chega-na-tela-inicial");
        self.office().player.handset.page = PhonePage::Messages;
        self.save("c-chega-nas-mensagens");
        self.office().player.handset = Handset::default();
        self.save("c-guardado-com-mensagem");
    }

    /// Aponta o mouse para um lugar da tela do celular, sem clicar.
    pub(super) fn point_at_phone(&mut self, spot: Area) {
        let margin = Frame::of_window().middle();
        let corner = phone_corner_in_block(margin);
        let at = (corner.0 + (spot.x + spot.width * 0.6) * PHONE_ZOOM, corner.1 + (spot.z + spot.depth * 0.6) * PHONE_ZOOM);
        self.office().touch_phone(PhoneTouch { at, moved: true, click: false, margin });
    }

    /// An urgent message, with the small phone already up.
    pub(super) fn receive(&mut self, sender: &str, text: &str) {
        let message = Cue::Message { sender: sender.to_string(), text: text.to_string(), urgent: true };
        self.session().hud.take(&message, 5.0);
    }

    /// O que o HUD ainda mostra e o que tomou o lugar do que ele contava.
    pub(super) fn signals(&mut self) {
        let at = v3(7.4, 0.0, -20.0);
        self.pose(at, at.add(v3(0.0, 1.2, -6.0)), true);
        let o = self.office();
        o.without_villain();
        o.stow(Carried { thing: Thing::Crowbar });
        o.stow(Carried { thing: Thing::Bandage });
        self.wait(10);
        self.session().hud = Hud::default();
        self.save("y-trocou-de-item");
    }
}
