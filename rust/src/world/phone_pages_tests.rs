//! As páginas do celular: a ordem delas e o que cada uma diz.

use crate::prelude::*;

fn night() -> Office {
    let mut o = new_office(1);
    o.without_villain();
    o
}

fn with_phone() -> Office {
    let mut o = night();
    o.player.handset = Handset::held(1.0);
    o
}

fn press(o: &mut Office, c: Controls) {
    o.tick(STEP, c)
}

fn use_key(o: &mut Office) {
    press(o, Controls { use_pressed: true, ..Controls::default() })
}

fn arrow(o: &mut Office, list_step: i32) {
    press(o, Controls { list_step, ..Controls::default() })
}

/// A tela inicial tem os três aplicativos, e nenhum deles é o das pistas: os papéis moram no inventário.
#[test]
fn phone_home_has_three_apps_and_the_arrows_go_round_them() {
    let mut o = with_phone();
    use PhonePage::*;
    assert!(PHONE_PAGES.map(|(page, _)| page) == [Objectives, Messages, Lamp]);
    assert!(o.player.handset.page == Home && o.player.handset.chosen() == Some(PhoneSpot::App(0)));
    let mut chosen = Vec::new();
    for _ in 0..PHONE_PAGES.len() {
        arrow(&mut o, 1);
        chosen.push(o.player.handset.chosen())
    }
    assert!(chosen == [Some(PhoneSpot::App(1)), Some(PhoneSpot::App(2)), Some(PhoneSpot::App(0))], "{chosen:?}");
    arrow(&mut o, -1);
    assert!(o.player.handset.chosen() == Some(PhoneSpot::App(2)));
}

/// Cada ícone abre o aplicativo dele, e o Voltar devolve à tela inicial com o mesmo ícone escolhido.
#[test]
fn phone_e_opens_the_chosen_app_and_back_returns_to_its_icon() {
    for (app, (page, _)) in PHONE_PAGES.into_iter().enumerate() {
        let mut o = with_phone();
        for _ in 0..app {
            arrow(&mut o, 1)
        }
        use_key(&mut o);
        assert!(o.player.handset.page == page, "{page:?}");
        // Na lanterna o primeiro escolhido é o botão dela; nas listas, só há o Voltar.
        if page == PhonePage::Lamp {
            assert!(o.player.handset.chosen() == Some(PhoneSpot::Lamp));
            arrow(&mut o, 1)
        }
        assert!(o.player.handset.chosen() == Some(PhoneSpot::Back));
        use_key(&mut o);
        let hand = o.player.handset;
        assert!(hand.page == PhonePage::Home && hand.chosen() == Some(PhoneSpot::App(app)) && hand.is_out);
    }
}

/// O `E` é da tela: com o aparelho diante dos olhos, não abre porta nem pega nada, e o aviso de `E` some.
#[test]
fn phone_out_keeps_the_use_key_for_itself() {
    let mut o = night();
    let task = Errand::Task(Job::Network);
    o.player.at = task.stand(&o);
    for _ in 0..3 {
        let aim = Bot::look_at(&o, task.aim(&o));
        press(&mut o, aim)
    }
    assert!(o.target() == Some(Target::Task(Job::Network)) && o.prompt().contains("[E]"), "{}", o.prompt());
    o.player.handset = Handset::held(1.0);
    assert!(o.prompt().is_empty());
    use_key(&mut o);
    assert!(o.panel.is_none() && o.player.handset.page == PhonePage::Objectives && o.player.handset.is_out);
    // Guardado, o `E` volta a ser do andar.
    press(&mut o, Controls { phone_pressed: true, ..Controls::default() });
    stay(&mut o, 1.0);
    use_key(&mut o);
    assert!(o.panel == Some(Panel::Job(Job::Network)));
}

/// O botão da lanterna faz o mesmo que a tecla dela: guarda o aparelho, e a luz acende com a mão livre.
#[test]
fn phone_lamp_button_lights_the_flashlight_like_its_key() {
    let mut o = with_phone();
    o.press_phone(PhoneSpot::App(2));
    assert!(o.player.handset.page == PhonePage::Lamp && !o.player.battery.is_on);
    use_key(&mut o);
    assert!(!o.player.handset.is_out && o.player.handset.relight);
    stay(&mut o, 1.0);
    assert!(!o.player.handset.is_in_hand() && o.player.battery.is_on);
    // Com ela acesa ao tirar o aparelho, o botão a deixa apagada para quando ele for guardado.
    press(&mut o, Controls { phone_pressed: true, ..Controls::default() });
    assert!(o.player.handset.relight && !o.player.battery.is_on);
    o.press_phone(PhoneSpot::App(2));
    use_key(&mut o);
    assert!(o.player.handset.is_out && !o.player.handset.relight);
    press(&mut o, Controls { phone_pressed: true, ..Controls::default() });
    stay(&mut o, 1.0);
    assert!(!o.player.handset.is_in_hand() && !o.player.battery.is_on);
}

/// Com mensagem por ler, o aparelho já sai do bolso com o ícone delas escolhido.
#[test]
fn phone_comes_out_on_the_home_screen_with_the_new_message_chosen() {
    let mut o = night();
    o.player.handset.page = PhonePage::Objectives;
    o.take_phone_out();
    assert!(o.player.handset.page == PhonePage::Home && o.player.handset.chosen() == Some(PhoneSpot::App(0)));
    o.put_phone_away();
    o.send("Portaria", "Primeira");
    o.take_phone_out();
    assert!(o.player.handset.chosen() == Some(PhoneSpot::App(1)));
}

#[test]
fn phone_counts_the_unread_messages_until_their_page_is_seen() {
    let mut o = with_phone();
    // O que a noite já mandou chega e é visto antes.
    stay(&mut o, 40.0);
    o.speech.see();
    o.player.handset.new_from = o.speech.read.len();
    o.send("Portaria", "Primeira");
    o.send("Diretoria", "Segunda");
    stay(&mut o, 20.0);
    assert!(o.unread_messages() == 2, "{}", o.unread_messages());
    arrow(&mut o, 1);
    use_key(&mut o);
    assert!(o.player.handset.page == PhonePage::Messages && o.unread_messages() == 0);
    // A mais nova primeiro, as duas marcadas como novas desta vez, cada uma com a hora em que chegou.
    let entries = o.page_entries(PhonePage::Messages);
    assert!(entries[0].heading == "Diretoria" && entries[1].heading == "Portaria");
    assert!(entries[..2].iter().all(|e| e.tone == Tone::Gold && e.hour.starts_with("21:")));
    assert!(entries[2..].iter().all(|e| e.tone == Tone::Plain));
}

#[test]
fn phone_lists_scroll_one_entry_at_a_time_and_stop_at_the_ends() {
    let mut o = with_phone();
    for text in ["Primeira", "Segunda", "Terceira"] {
        o.send("Portaria", text);
        stay(&mut o, 12.0);
    }
    o.player.handset.page = PhonePage::Messages;
    let last = o.page_entries(PhonePage::Messages).len() - 1;
    assert!(last > 1);
    let step = |o: &mut Office, list_step| press(o, Controls { list_step, ..Controls::default() });
    step(&mut o, -1);
    assert!(o.player.handset.scroll == 0);
    for _ in 0..20 {
        step(&mut o, 1);
    }
    assert!(o.player.handset.scroll == last);
    // As setas da tela, que são do mouse, fazem o mesmo.
    o.press_phone(PhoneSpot::Up);
    assert!(o.player.handset.scroll == last - 1);
    o.press_phone(PhoneSpot::Down);
    o.press_phone(PhoneSpot::Down);
    assert!(o.player.handset.scroll == last);
    use_key(&mut o);
    assert!(o.player.handset.page == PhonePage::Home && o.player.handset.scroll == 0);
}

/// Só o passo de agora: o que já se fez some e o que vem depois não se anuncia.
#[test]
fn phone_shows_only_the_step_of_now() {
    let mut o = night();
    let mut said = Vec::new();
    for job in [None, Some(Job::Network), Some(Job::Power)] {
        job.into_iter().for_each(|job| o.finish_job(job));
        let entries = o.page_entries(PhonePage::Objectives);
        assert!(entries.len() == 1 && entries[0].heading == "Agora" && entries[0].text == o.objective());
        said.push(entries[0].text.clone())
    }
    assert!(said[0] != said[1] && said[1] != said[2]);
}

fn read_everything(o: &mut Office) {
    for clue in CLUES {
        o.puzzles.read_clue(clue);
    }
}

/// Nem com tudo lido ele junta as partes, em nenhuma página nem no canto do painel.
#[test]
fn phone_never_puts_an_answer_together() {
    for seed in 0..40 {
        let mut o = new_office(seed);
        o.visited = [true; ZONES.len()];
        read_everything(&mut o);
        let s = o.puzzles.solutions;
        let digits = |all: &[u8], add: u8| all.iter().map(|d| (d + add).to_string()).collect::<String>();
        let cables: String = CABLE_NAMES.iter().zip(s.cables).map(|(name, port)| format!("{name}{}", port + 1)).collect();
        let answers = [digits(&s.terminal, 0), digits(&s.breakers, 1), cables];
        let mut entries: Vec<Entry> =
            [PhonePage::Objectives, PhonePage::Messages].into_iter().flat_map(|p| o.page_entries(p)).collect();
        entries.extend(JOBS.iter().filter_map(|job| o.clue_card(*job)));
        for e in entries {
            let bare: String = format!("{}{}", e.heading, e.text).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
            for answer in &answers {
                assert!(!bare.contains(answer), "semente {seed}: «{}» traz {answer}", e.text);
            }
        }
    }
}

/// Antes de ler qualquer coisa, nenhuma página diz onde está chave, senha ou objeto.
#[test]
fn phone_tells_no_place_before_anything_is_read() {
    let mut o = night();
    for door in [D_STORAGE, D_FIRE_SOUTH, D_PANTRY] {
        (o.doors[door].tried, o.doors[door].locked) = (true, true);
    }
    for job in JOBS {
        o.open_panel(job);
        o.close_panel();
    }
    let pages = [PhonePage::Objectives, PhonePage::Messages];
    let all: Vec<Entry> = pages.into_iter().flat_map(|p| o.page_entries(p)).collect();
    for e in &all {
        let said = format!("{} {}", e.heading, e.text).to_lowercase();
        for word in ["gaveta", "jurídico", "estante", "armário", "mesa comprida", "balcão", "mural", "a procurar"] {
            assert!(!said.contains(word), "{said}");
        }
    }
}

#[test]
fn phone_tab_with_the_panel_open_closes_it_and_shows_the_home_screen() {
    let mut o = night();
    read_everything(&mut o);
    o.player.at = Errand::Task(Job::Network).stand(&o);
    o.open_panel(Job::Network);
    press(&mut o, Controls { phone_pressed: true, ..Controls::default() });
    assert!(o.panel.is_none() && o.player.handset.is_out && o.player.handset.page == PhonePage::Home);
}

#[test]
fn phone_panel_has_its_clue_beside_it_once_read() {
    let mut o = night();
    assert!(JOBS.iter().all(|job| o.clue_card(*job).is_none()));
    // Saber o que procurar não é saber a resposta.
    o.open_panel(Job::Network);
    o.close_panel();
    assert!(o.clue_card(Job::Network).is_none());
    read_everything(&mut o);
    for job in JOBS_ON_THE_FLOOR {
        assert!(o.clue_card(job).is_some_and(|e| e.job == Some(job) && !e.text.is_empty()), "{job:?}");
    }
}
