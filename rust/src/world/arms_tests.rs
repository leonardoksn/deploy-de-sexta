//! As armas: o que cada uma faz ao monstro, quanto se ouve, o que se carrega, e quanto elas ajudam um robô com mãos de gente.
//! `cargo test --release arms_ -- --include-ignored --nocapture` diz os números.

use crate::prelude::*;

const FAR: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -36.0 };
const AIM: Controls = Controls { aim: true, ..QUIET };
const QUIET: Controls = crate::world::aim_tests::still();
const FIRE: Controls = Controls { fire_pressed: true, ..AIM };

/// Diante do monstro, com a arma na mão.
/// A mochila fica com esse tanto de cartuchos, e mais nenhum.
fn carry(o: &mut Office, cartridges: usize) {
    while o.pack.cartridges() > 0 {
        o.take_cartridge();
    }
    assert!(cartridges == 0 || o.stow_rounds(cartridges).is_some());
}

pub fn armed(seed: usize, villain: Vec3) -> Office {
    let mut o = quiet_office(seed);
    o.later.clear();
    put(&mut o, GUN_CASE.point(v3(0.1, 0.0, 1.1)));
    o.summon(villain, 0.0);
    o.take_gun();
    o.cues.clear();
    o
}

/// O mesmo, com o pé de cabra e a esta distância dele.
fn beside_him(gap: f32) -> Office {
    let mut o = quiet_office(3);
    o.hold_only(Thing::Crowbar);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.player.yaw = 0.0;
    o.summon(o.player.at.add(v3(0.0, 0.0, -gap)), PI);
    o.cues.clear();
    o
}

pub fn chest(o: &Office) -> Vec3 {
    o.villain.at.add(v3(0.0, 1.2, 0.0))
}

fn go_on(o: &mut Office, seconds: f32, c: Controls) {
    for _ in 0..(seconds / STEP).round().max(1.0) as usize {
        o.tick(STEP, c)
    }
}

/// Acerta tantas vezes, sem gastar munição.
fn hit(o: &mut Office, times: usize) {
    for _ in 0..times {
        let at = chest(o);
        o.shoot_him(at)
    }
}

#[test]
fn arms_the_gun_is_only_there_with_the_cupboard_forced_and_taking_it_starts_nothing() {
    let mut o = quiet_office(3);
    o.stashes[ST_WATCH] = false;
    assert!(!o.is_gun_offered());
    o.hold_only(Thing::Crowbar);
    o.open_stash(ST_WATCH);
    assert!(o.is_gun_offered());
    let at = Errand::Gun.stand(&o);
    put(&mut o, at);
    use_at(&mut o, WEAPON_AT);
    assert!(o.has_gun() && !o.is_gun_offered() && !o.villain.active);
    assert_eq!((o.arms.rounds, o.pack.cartridges()), (4, 0));
    assert!(o.can_save(), "com a arma ainda se salva")
}

#[test]
fn arms_there_are_sixteen_shots_in_the_whole_act() {
    let mut o = armed(3, FAR);
    o.without_villain();
    let boxes: Vec<usize> = (0..o.pickups.len()).filter(|i| o.pickups[*i].spot.item == Item::Rounds).collect();
    assert_eq!(boxes.len(), 3);
    for i in boxes {
        let at = o.pickups[i].spot.at;
        let near = o.grid.nearest_point(at);
        assert!(flat_distance(near, at) < 1.2, "{at:?}");
        o.take(i)
    }
    for _ in 0..40 {
        go_on(&mut o, 1.0, FIRE);
        if o.arms.rounds == 0 {
            go_on(&mut o, STEP, Controls { throw_pressed: true, ..AIM });
            while o.arms.is_reloading() {
                go_on(&mut o, STEP, AIM)
            }
        }
    }
    assert_eq!((o.arms.shots, o.arms.rounds, o.pack.cartridges()), (16, 0, 0));
}

#[test]
fn arms_reloading_takes_time_and_waits_for_whoever_runs() {
    let mut o = armed(3, FAR);
    o.without_villain();
    o.arms.rounds = 1;
    carry(&mut o, 4);
    go_on(&mut o, STEP, AIM);
    // `R`, com a arma erguida.
    go_on(&mut o, STEP, Controls { throw_pressed: true, ..AIM });
    assert!(o.arms.is_reloading());
    go_on(&mut o, STEP, FIRE);
    assert_eq!(o.arms.shots, 0);
    let left = o.arms.reload_left;
    o.player.running = true;
    o.tick_arms(1.0);
    assert_eq!(o.arms.reload_left, left);
    // Uma bala por vez, até onde houver cartucho.
    o.player.running = false;
    let mut seen = vec![o.arms.rounds];
    while o.arms.is_reloading() {
        go_on(&mut o, STEP, AIM);
        if seen.last() != Some(&o.arms.rounds) {
            seen.push(o.arms.rounds)
        }
        assert_eq!(o.arms.rounds + o.pack.cartridges(), 5)
    }
    assert_eq!(seen, [1, 2, 3, 4, 5]);
    // E nunca mais do que as seis câmaras.
    carry(&mut o, 8);
    o.reload();
    go_on(&mut o, 2.0, AIM);
    assert_eq!((o.arms.rounds, o.pack.cartridges()), (6, 7));
}

#[test]
fn arms_an_empty_drum_only_clicks_until_r_is_pressed() {
    let mut o = armed(3, FAR);
    o.without_villain();
    o.arms.rounds = 1;
    carry(&mut o, 4);
    go_on(&mut o, STEP, AIM);
    // O último tiro não começa recarga, e o gatilho em seco também não.
    go_on(&mut o, STEP, FIRE);
    assert!(o.arms.trail().is_some());
    go_on(&mut o, 1.0, AIM);
    assert!(o.arms.trail().is_none());
    go_on(&mut o, STEP, FIRE);
    go_on(&mut o, 1.0, AIM);
    assert!(!o.arms.is_reloading() && o.arms.trail().is_none());
    assert_eq!((o.arms.shots, o.arms.rounds, o.pack.cartridges()), (1, 0, 4));
    // Com a arma na mão, sem mirar, `R` também vale.
    go_on(&mut o, STEP, Controls { throw_pressed: true, ..QUIET });
    go_on(&mut o, 2.5, QUIET);
    assert_eq!((o.arms.rounds, o.pack.cartridges()), (4, 0));
}

#[test]
fn arms_a_shot_is_heard_at_forty_metres_and_the_crowbar_at_nine() {
    let mut o = quiet_office(3);
    let t = o.arms.tuning;
    // Sem parede no meio, no corredor principal.
    o.summon(v3(7.4, 0.0, -20.0), 0.0);
    for (gap, shot, swing) in [(8.0, true, true), (10.0, true, false), (39.0, true, false), (41.0, false, false)] {
        let at = v3(7.4, 0.0, -20.0 - gap);
        assert_eq!(can_hear(o.villain.tuning, o.villain.at, at, t.shot_noise, false), shot, "{gap}");
        assert_eq!(can_hear(o.villain.tuning, o.villain.at, at, t.swing_noise, false), swing, "{gap}");
    }
    let mut o = armed(3, v3(7.4, 0.0, -14.0));
    o.villain.yaw = PI;
    go_on(&mut o, STEP, AIM);
    o.shoot();
    assert!(o.villain.noise.is_some() || o.arms.wounds > 0)
}

#[test]
fn arms_each_hit_takes_the_blow_away_and_pushes_him_a_step_back() {
    let mut o = armed(3, FAR);
    o.player.at = FAR.add(v3(0.0, 0.0, 3.0));
    o.villain.brain.start_chase(Reason::Sight);
    o.warn(BlowKind::Claw);
    let from = o.villain.at;
    hit(&mut o, 1);
    assert!(o.villain.strike.blow.is_none() && !o.arms.kneels);
    let back = flat_distance(from, o.villain.at);
    assert!((back - o.arms.tuning.step_back).abs() < 0.05 && o.villain.at.z < from.z, "{back}");
    // E logo volta a andar.
    stay(&mut o, 0.5);
    assert!(o.arms.stun_left == 0.0 && o.villain.brain.mood == Mood::Chase);
}

#[test]
fn arms_four_in_a_row_put_him_on_his_knees_for_six_seconds_and_he_rises_whole() {
    let mut o = armed(3, FAR);
    hit(&mut o, 3);
    assert!(!o.arms.kneels);
    hit(&mut o, 1);
    assert!(o.arms.kneels && o.arms.wounds == 4);
    let from = o.villain.at;
    let mut seen = Vec::new();
    let mut seconds = 0.0;
    while o.arms.kneels {
        o.tick(STEP, Controls::default());
        seconds += STEP;
        if seen.last() != Some(&o.villain.pose.stance) {
            seen.push(o.villain.pose.stance)
        }
        // Mais tiros não o seguram mais tempo.
        if (2.0..2.01).contains(&seconds) {
            hit(&mut o, 2)
        }
        assert!(o.villain.active && seconds < 7.0);
    }
    assert!((seconds - 6.0).abs() < 0.1, "{seconds}");
    assert!(seen.contains(&Stance::Kneel) && seen.last() == Some(&Stance::Rise), "{seen:?}");
    assert!(o.villain.at == from && o.arms.wounds == 0 && o.arms.streak == 0 && o.running);
    let comes = wait_for(&mut o, 4.0, |o| o.villain.at.distance(from) > 0.5 || o.villain.strike.blow.is_some());
    assert!(comes, "de pé, ele volta a vir");
}

#[test]
fn arms_hits_far_apart_do_not_add_up_and_nothing_ever_kills_him() {
    let mut o = armed(3, FAR);
    for _ in 0..12 {
        hit(&mut o, 1);
        o.player.at = v3(7.4, 0.0, -10.0);
        o.villain.at = FAR;
        o.arms.stun_left = 0.0;
        for _ in 0..(5.1 / STEP) as usize {
            o.tick_arms(STEP)
        }
        assert!(!o.arms.kneels);
    }
    for _ in 0..40 {
        hit(&mut o, 4);
        assert!(o.arms.kneels);
        for _ in 0..(6.1 / STEP) as usize {
            o.tick_arms(STEP)
        }
        assert!(o.villain.active && !o.arms.kneels);
    }
}

/// Aperta e espera o acerto, sem a parada dele.
fn press_and_land(o: &mut Office) {
    o.start_swing();
    let mut seconds = 0.0;
    while o.arms.swing.is_none_or(|swing| swing.time < o.arms.tuning.swing.lands) {
        go_on(o, STEP, QUIET);
        seconds += STEP;
        assert!(seconds < 1.0, "o golpe não chegou: {:?}", o.arms.swing);
    }
}

#[test]
fn arms_one_press_is_one_blow_and_a_press_in_the_middle_is_lost() {
    let mut o = beside_him(1.2);
    let blow = o.arms.tuning.swing;
    press_and_land(&mut o);
    let way = o.arms.swing.map(|swing| swing.way);
    // No meio dele, outro aperto não guarda nem troca nada.
    o.start_swing();
    assert_eq!(o.arms.swing.map(|swing| swing.way), way);
    go_on(&mut o, blow.seconds - blow.lands + blow.stop + 0.1, QUIET);
    assert!(o.arms.swing.is_none());
}

#[test]
fn arms_the_variation_is_drawn_and_never_repeats() {
    let mut o = beside_him(1.2);
    let (mut seen, mut last) = ([0; 3], 9);
    for _ in 0..90 {
        o.start_swing();
        let way = o.arms.swing.expect("há golpe").way;
        assert_ne!(way, last);
        (seen[way], last, o.arms.swing) = (seen[way] + 1, way, None);
    }
    assert!(seen.iter().all(|times| *times > 10), "{seen:?}");
}

#[test]
fn arms_no_variation_cuts_or_moves_him_and_every_one_shows() {
    for way in 0..3 {
        let mut o = beside_him(1.2);
        o.start_swing();
        if let Some(swing) = &mut o.arms.swing {
            swing.way = way
        }
        o.warn(BlowKind::Claw);
        let at = o.villain.at;
        // Só as armas: pelo relógio todo, ele andaria.
        for _ in 0..(o.arms.tuning.swing.lands / STEP) as usize + 2 {
            o.tick_arms(STEP)
        }
        assert!(o.villain.strike.is_warning() && o.arms.stun_left == 0.0 && o.villain.at == at, "variação {way}");
        assert!(o.arms.flinch() > 0.5 && !o.arms.specks.is_empty() && o.arms.shake() != (0.0, 0.0), "variação {way}");
    }
}

#[test]
fn arms_the_crowbar_turns_to_who_is_near_and_misses_only_from_afar() {
    for (gap, turn, hits) in [(1.3, 120.0, true), (1.6, 180.0, true), (2.2, 0.0, false)] {
        let mut o = beside_him(gap);
        o.player.yaw = radians(turn);
        o.start_swing();
        for _ in 0..12 {
            o.tick_arms(STEP)
        }
        assert_eq!(o.arms.flinch() > 0.0, hits, "{gap} {turn}");
    }
}

#[test]
fn arms_walking_while_swinging_goes_at_six_tenths() {
    for (ahead, right) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let mut o = armed(3, FAR);
        o.hold_only(Thing::Crowbar);
        o.player.at = v3(7.4, 0.0, -20.0);
        let walk = Controls { ahead, right, run: true, ..QUIET };
        o.start_swing();
        go_on(&mut o, 0.25, walk);
        let speed = flat_distance(Vec3::ZERO, o.player.velocity) / o.player.tuning.walk_speed;
        assert!((speed - 0.6).abs() < 0.02, "{ahead} {right}: {speed}");
    }
}

#[test]
fn arms_with_the_button_up_the_click_is_of_what_is_in_the_hand() {
    let mut o = armed(3, v3(-9.0, 0.0, -14.1));
    o.pick_up(0);
    go_on(&mut o, STEP, FIRE);
    assert!(o.held() == Some(Thing::Gun) && o.arms.shots == 1);
    // Sem mirar, o clique com ela na mão não atira.
    let click = Controls { fire_pressed: true, ..QUIET };
    go_on(&mut o, STEP, click);
    assert_eq!(o.arms.shots, 1);
    let slot = 1 - o.pack.hand.expect("na mão");
    o.choose_slot(slot);
    go_on(&mut o, STEP, click);
    assert!(o.held().is_none() && o.arms.shots == 1);
}

#[test]
fn arms_a_click_inside_a_hiding_place_says_why_nothing_comes_out() {
    let mut o = armed(4, v3(-9.0, 0.0, -14.1));
    o.enter_hiding(3);
    go_on(&mut o, STEP, FIRE);
    assert!(notices(&o).contains("para atirar") && o.arms.shots == 0);
}

#[test]
fn arms_walls_and_bad_aim_waste_the_shot() {
    let mut o = armed(6, FAR);
    o.sees_in_the_dark = false;
    let at = chest(&o).add(v3(1.2, 0.0, 0.0));
    let look = Bot::look_at(&o, at);
    (o.player.yaw, o.player.pitch) = (o.player.yaw + look.turn, o.player.pitch + look.tilt);
    o.player.aiming = false;
    o.shoot();
    assert!(o.arms.shots == 1 && o.arms.wounds == 0 && o.arms.specks[0].stuff == Stuff::Hole);
}

/// Encostado numa porta fechada, a caixa que leva os tiros sai do outro lado dela.
#[test]
fn arms_no_shot_goes_through_a_shut_door_he_leans_on() {
    let mut pokes = 0;
    let mut o = armed(6, FAR);
    for i in 0..o.doors.len() {
        let leaf = o.solids[o.doors[i].solid];
        // Algumas começam a noite abertas; em cima, o par das escadas confunde quem é visto de onde.
        if leaf.layer == 0 || is_in_well(o.doors[i].spot.at) {
            continue;
        }
        let middle = leaf.lo.add(leaf.hi).scale(0.5);
        let across = if leaf.hi.x - leaf.lo.x < leaf.hi.z - leaf.lo.z { Vec3::X } else { Vec3::Z };
        for side in [-1.0, 1.0] {
            let at = |gap: f32| v3(middle.x, 0.0, middle.z).add(across.scale(side * gap));
            o.villain.at = at(0.025 + 0.281);
            o.villain.pose.at = o.villain.at;
            o.player.at = at(-1.2);
            let look = Bot::look_at(&o, chest(&o));
            (o.player.yaw, o.player.pitch) = (o.player.yaw + look.turn, o.player.pitch + look.tilt);
            assert_eq!(o.aim().1, None, "porta {i}, lado {side}");
            // O mesmo tiro, sem a porta.
            let layer = std::mem::replace(&mut o.solids[o.doors[i].solid].layer, 0);
            pokes += usize::from(o.aim().1.is_some());
            o.solids[o.doors[i].solid].layer = layer;
        }
    }
    assert!(pokes > 20, "{pokes}");
}

#[test]
fn arms_the_blood_is_few_squares_that_settle() {
    let mut o = armed(7, FAR);
    hit(&mut o, 12);
    assert_eq!(o.arms.specks.len(), MAX_SPECKS);
    o.arms.stun_left = 9.0;
    stay(&mut o, 2.0);
    assert!(o.arms.specks.iter().all(|s| s.rests && s.at.y >= 0.0));
}

/// Quantos tiros restam só se vê com ela diante dos olhos, no exame.
#[test]
fn arms_only_the_exam_tells_how_many_shots_are_left() {
    let mut o = armed(5, FAR);
    let told = |o: &Office, back: bool| {
        let mut exam = Exam::of(Kept::Carried(Thing::Gun), false);
        if back {
            exam.flip()
        }
        o.exam_told(&exam)
    };
    o.arms.rounds = 3;
    carry(&mut o, 8);
    assert_eq!(told(&o, false), "No tambor: três. Cartuchos na mochila: oito.");
    let same = [told(&o, true), Kept::Carried(Thing::Gun).told(false), crate::gfx::pockets(&o)];
    o.arms.rounds = 0;
    carry(&mut o, 0);
    assert_eq!(told(&o, false), "No tambor: nenhum. Cartuchos na mochila: nenhum.");
    assert_eq!(same, [told(&o, true), Kept::Carried(Thing::Gun).told(false), crate::gfx::pockets(&o)]);
    let mut mesh = Mesh::default();
    mesh.ammo_box(HERE);
    assert!(mesh.vertices.iter().all(|c| c.glow == Vec3::ZERO));
}

/// A arma e os cartuchos ocupam uma vaga cada: com a mochila cheia, ficam onde estão.
#[test]
fn arms_the_gun_and_its_rounds_are_items_of_the_pack() {
    let mut o = quiet_office(3);
    o.stashes[ST_WATCH] = true;
    (0..BARE_SLOTS).for_each(|_| assert!(o.stow(Carried { thing: Thing::Mug }).is_some()));
    let at = Errand::Gun.stand(&o);
    put(&mut o, at);
    use_at(&mut o, WEAPON_AT);
    assert!(!o.has_gun() && o.is_gun_offered() && o.arms.rounds == 0);
    assert_eq!(o.prompt(), "Mochila cheia: revólver");
    assert!(!o.is_prompt_plain());
    let ammo = (0..o.pickups.len()).filter(|i| o.pickups[*i].spot.item == Item::Rounds).collect::<Vec<_>>();
    o.take(ammo[0]);
    assert!(!o.pickups[ammo[0]].taken && !o.pack.has(Thing::Rounds));
    // Com uma vaga livre, a caixa entra, e a arma já não.
    o.put_down(1);
    o.take(ammo[0]);
    assert!(o.pickups[ammo[0]].taken && o.pack.slot_of(Thing::Rounds) == Some(1) && o.is_pack_full());
    assert_eq!(o.gun_and_rounds(), (false, 0, 4));
    o.take_gun();
    assert!(!o.has_gun() && o.is_gun_offered());
    // A segunda caixa soma na pilha, mesmo com a mochila cheia.
    o.take(ammo[1]);
    assert_eq!((o.pack.amount(1), o.pack.cartridges()), (8, 8));
    o.put_down(0);
    o.take_gun();
    assert!(o.pack.slot_of(Thing::Gun) == Some(0) && o.arms.rounds == 4);
    // Mirar a põe na mão. Largada, não atira, e volta como estava.
    assert!(o.pack.hand == Some(0));
    go_on(&mut o, STEP, AIM);
    assert!(o.held() == Some(Thing::Gun) && o.player.aiming);
    o.arms.rounds = 2;
    o.put_down(0);
    go_on(&mut o, STEP, FIRE);
    assert!(!o.player.aiming && o.arms.shots == 0 && !o.is_gun_offered());
    let i = o.loose.iter().position(|l| l.thing == Thing::Gun).expect("largada");
    o.pick_up(i);
    assert_eq!((o.has_gun(), o.arms.rounds, o.pack.cartridges()), (true, 2, 8))
}

/// Com outra coisa na mão, a recarga espera.
#[test]
fn arms_reloading_waits_for_the_gun_to_be_in_the_hand() {
    let mut o = armed(3, FAR);
    o.without_villain();
    o.stow(Carried { thing: Thing::Crowbar });
    o.arms.rounds = 1;
    carry(&mut o, 4);
    go_on(&mut o, STEP, AIM);
    o.reload();
    o.choose_slot(1);
    let left = o.arms.reload_left;
    go_on(&mut o, 3.0, QUIET);
    assert_eq!((o.arms.reload_left, o.arms.rounds), (left, 1));
    // A mira, com o pé de cabra na mão, é a da guarda: a arma volta pela vaga dela.
    o.choose_slot(0);
    go_on(&mut o, 3.0, AIM);
    assert_eq!(o.arms.rounds, 5)
}

// --- Os robôs
/// Perseguido de perto num lugar aberto, com quatro tiros: por quanto tempo cada um se livra dele, e quanto vale.
fn chased(kind: Fighter, rounds: usize) -> (f32, f32) {
    const NIGHTS: usize = 36;
    let starts = [v3(7.4, 0.0, -43.6), v3(7.4, 0.0, -40.0), FAR, v3(7.4, 0.0, -28.0), v3(1.5, 0.0, -45.6), v3(-9.0, 0.0, -30.9)];
    let night = |i: usize| {
        let mut o = armed(700 + i, starts[i % starts.len()]);
        o.arms.rounds = rounds;
        o.villain.brain.start_chase(Reason::Sight);
        let mut hands = Gunslinger::new(kind, i);
        let limit = o.elapsed + 40.0;
        let mut has_kneeled = false;
        while o.running && o.elapsed < limit {
            let c = hands.controls(&o);
            o.tick(STEP, c);
            has_kneeled |= o.arms.kneels
        }
        (o.running, has_kneeled, o.arms.shots)
    };
    let all: Vec<(bool, bool, usize)> = std::thread::scope(|s| {
        let parts: Vec<_> = (0..6).map(|k| s.spawn(move || (k..NIGHTS).step_by(6).map(night).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    let alive = all.iter().filter(|night| night.0).count();
    let kneeled = all.iter().filter(|night| night.1).count();
    let shots: usize = all.iter().map(|night| night.2).sum();
    let part = |n: usize| n as f32 / NIGHTS as f32;
    eprintln!(
        "{kind:?} com {rounds} tiros: de pé depois de 40 s em {:.0}%; joelhos em {:.0}%; {:.1} tiros",
        part(alive) * 100.0,
        part(kneeled) * 100.0,
        part(shots)
    );
    (part(alive), part(kneeled))
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn arms_the_gun_buys_time_and_does_not_win_the_night() {
    let moves = chased(Fighter::Moves, 4);
    let clumsy = chased(Fighter::Clumsy, 4);
    let stands = chased(Fighter::Stands, 4);
    assert!(moves.0 > clumsy.0 && moves.1 > 0.3 && clumsy.1 < moves.1);
    assert!(stands.0 < 0.5, "quem fica parado e atira acaba pego")
}

/// Até 24 por vaga: o que passa abre outra pilha, e largada a pilha vai inteira ao chão.
#[test]
fn arms_rounds_stack_in_the_pack_and_go_to_the_floor_together() {
    let mut o = quiet_office(3);
    let limit = o.arms.tuning.rounds_stack;
    assert_eq!(o.stow_rounds(limit - 2), Some(0));
    assert!(o.pack.hand.is_none(), "cartuchos não vão sozinhos para a mão");
    assert!(o.stow(Carried { thing: Thing::Rounds }).is_some());
    assert_eq!((o.pack.amount(0), o.pack.amount(1), o.pack.cartridges()), (limit, 2, limit + 2));
    // Sem lugar para todos, nenhum entra.
    (2..BARE_SLOTS).for_each(|_| assert!(o.stow(Carried { thing: Thing::Mug }).is_some()));
    assert!(o.stow_rounds(limit - 1).is_none() && o.pack.cartridges() == limit + 2);
    o.put_down(0);
    assert_eq!((o.pack.cartridges(), o.loose.iter().filter(|l| l.thing == Thing::Rounds).count()), (2, 1));
    let i = o.loose.iter().position(|l| l.thing == Thing::Rounds).expect("largados");
    assert_eq!(usize::from(o.loose[i].count), limit);
    assert_eq!(o.gun_and_rounds().2, limit + 2);
    o.pick_up(i);
    assert_eq!(o.pack.cartridges(), limit + 2);
}

/// A pilha largada no meio da recarga: entram só as que já tinham entrado.
#[test]
fn arms_reloading_stops_when_the_rounds_leave_the_pack() {
    let mut o = armed(3, FAR);
    o.without_villain();
    o.arms.rounds = 1;
    carry(&mut o, 4);
    go_on(&mut o, STEP, AIM);
    o.reload();
    let slot = o.pack.slot_of(Thing::Rounds).expect("há cartuchos");
    o.put_down(slot);
    go_on(&mut o, 3.0, AIM);
    assert_eq!((o.arms.rounds, o.pack.cartridges(), o.arms.is_reloading()), (1, 0, false));
}
