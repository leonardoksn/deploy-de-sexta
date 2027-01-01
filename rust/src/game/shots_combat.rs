//! A arma, o pé de cabra e as criaturas menores.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    /// A arma no armário da Vigilância, os tiros nele até os joelhos, e o empurrão do pé de cabra, jogados de verdade.
    pub(super) fn arms(&mut self) {
        self.pose(STASHES[ST_WATCH].stand.point(v3(1.4, 0.0, 1.3)), WEAPON_AT, true);
        self.office().without_villain();
        self.office().hold_only(Thing::Crowbar);
        self.office().open_stash(ST_WATCH);
        self.wait(50);
        self.look(WEAPON_AT);
        self.session().hud = Hud::default();
        self.save("60-arma-no-armario");
        let (him, me) = (v3(7.4, 0.0, -34.4), v3(7.4, 0.0, -38.0));
        self.pose(me, him.add(v3(0.0, 1.3, 0.0)), true);
        self.office().take_gun();
        self.office().summon(him, 0.0);
        let aim = Controls { aim: true, ..Controls::default() };
        for hit in 1..=4 {
            self.office().arms.rounds = 4;
            self.office().arms.stun_left = 0.05;
            (0..12).for_each(|_| self.session().play(TICK, aim));
            self.session().play(TICK, Controls { fire_pressed: true, ..aim });
            (0..9).for_each(|_| self.session().play(TICK, aim));
            self.session().hud = Hud::default();
            match hit {
                1 => self.save("61-acerto"),
                4 => {
                    (0..60).for_each(|_| self.session().play(TICK, aim));
                    self.session().hud = Hud::default();
                    self.save("62-de-joelhos")
                }
                _ => {}
            }
            (0..40).for_each(|_| self.session().play(TICK, aim))
        }
        self.all_saved &= self.office().arms.kneels;
        self.pose(me, him.add(v3(0.0, 1.3, 0.0)), true);
        let o = self.office();
        o.hold_only(Thing::Crowbar);
        o.summon(me.add(v3(0.0, 0.0, 1.3)), PI);
        self.look(me.add(v3(0.0, 1.3, 1.3)));
        self.office().start_swing();
        for i in 0..8 {
            self.session().hud = Hud::default();
            self.save(&format!("63-pe-de-cabra-{i}"));
            (0..6).for_each(|_| self.session().play(TICK, Controls::default()))
        }
        // As caixas de cartuchos, onde estão.
        for (i, at) in AMMO_AT.into_iter().enumerate() {
            let from = self.office().grid.nearest_point(at.add(v3(0.0, 0.0, 1.4)));
            self.pose(from, at, true);
            self.office().without_villain();
            self.wait(20);
            self.look(at);
            self.session().hud = Hud::default();
            self.save(&format!("64-cartuchos-{i}"))
        }
    }

    /// O golpe do pé de cabra quadro a quadro, um a cada décimo de segundo: num Glitch Man e no monstro.
    pub(super) fn blow(&mut self) {
        let (me, him) = (v3(7.4, 0.0, -38.0), v3(7.4, 0.0, -36.7));
        for name in ["glitch", "chefe"] {
            self.pose(me, him.add(v3(0.0, 1.2, 0.0)), true);
            let o = self.office();
            o.without_villain();
            o.hold_only(Thing::Crowbar);
            if name == "glitch" {
                let yaw = yaw_of(me.sub(him));
                o.cloths.all[0] = Cloth { state: ClothState::Awake, at: him, yaw, rest: 30.0, ..Cloth::default() };
            } else {
                o.summon(him, yaw_of(me.sub(him)));
                o.arms.stun_left = 30.0;
            }
            self.wait(30);
            self.look(him.add(v3(0.0, 1.2, 0.0)));
            for i in 0..16 {
                self.session().hud = Hud::default();
                self.save(&format!("66-golpe-{name}-{i:02}"));
                // O clique entra depois do primeiro quadro, que é o de antes.
                for tick in 0..6 {
                    let fire_pressed = i == 0 && tick == 0;
                    self.session().play(TICK, Controls { fire_pressed, ..Controls::default() });
                }
            }
        }
    }

    /// A luta na sala dele, em tiras: o robô jogando, e a pancada repetida andando de lado, colada nele.
    pub(super) fn duel(&mut self) {
        let stage = |s: &mut Self| {
            s.pose(MACHINE.point(v3(0.0, 0.0, 1.0)), MACHINE.point(v3(0.0, 1.2, 0.0)), true);
            let o = s.office();
            o.with_villain = true;
            for job in JOBS_IN_ORDER {
                o.finish_job(job)
            }
            o.pockets.take(Find::Card);
            o.mark(Marco::Crowbar);
            o.hold_only(Thing::Crowbar);
            o.mark(Marco::FirstDrive);
            o.reading = Reading::Doors(0.0);
            s.wait(270);
        };
        stage(self);
        let mut robot = Robot::default();
        for i in 0..32 {
            robot.play(self.office(), 0.25);
            self.session().hud = Hud::default();
            self.save(&format!("68-luta-robo-{i:02}"));
        }
        stage(self);
        let o = self.office();
        let him = o.grid.nearest_point(MACHINE.point(v3(0.0, 0.0, 4.0)));
        o.player.at = o.grid.nearest_point(him.add(v3(0.0, 0.0, 1.3)));
        o.summon(him, yaw_of(o.player.at.sub(him)));
        o.grace = 30.0;
        self.look(him.add(v3(0.0, 1.2, 0.0)));
        for i in 0..24 {
            self.session().hud = Hud::default();
            self.save(&format!("69-luta-golpes-{i:02}"));
            for tick in 0..5 {
                let fire_pressed = tick == 0 && i % 2 == 0;
                self.session().play(TICK, Controls { fire_pressed, right: 1.0, ..Controls::default() });
            }
        }
        // O aviso de uma criatura menor, no chão, antes de a pancada chegar.
        let (me, him) = (v3(47.5, 0.0, -22.0), v3(47.5, 0.0, -23.2));
        self.pose(me, him.add(v3(0.0, 1.0, 0.0)), true);
        let o = self.office();
        o.without_villain();
        o.cloths.all[0] = Cloth { state: ClothState::Awake, at: him, yaw: PI, ..Cloth::default() };
        self.wait(2);
        for i in 0..8 {
            self.session().hud = Hud::default();
            self.save(&format!("71-aviso-glitch-{i}"));
            self.wait(8);
        }
        // Numa sala larga, batendo e andando: de lado, de costas e para a frente, para ver as pernas.
        let (me, him) = (v3(47.5, 0.0, -22.0), v3(47.5, 0.0, -24.4));
        for (name, ahead, right) in [("lado", 0.0, 1.0), ("costas", -1.0, 0.0), ("frente", 1.0, 0.0)] {
            self.pose(me, him.add(v3(0.0, 1.2, 0.0)), true);
            let o = self.office();
            o.without_villain();
            o.hold_only(Thing::Crowbar);
            self.wait(30);
            for i in 0..8 {
                self.session().hud = Hud::default();
                self.save(&format!("70-andando-{name}-{i}"));
                for tick in 0..4 {
                    let fire_pressed = tick == 0 && i % 3 == 0;
                    self.session().play(TICK, Controls { fire_pressed, ahead, right, ..Controls::default() });
                }
            }
        }
    }

    /// As criaturas menores: onde aparecem, como andam, como batem e como caem, jogadas de verdade.
    pub(super) fn cloths(&mut self) {
        let head = v3(0.0, 1.2, 0.0);
        let mut shot = |name: &str, i: usize, me: Vec3, at: Vec3, cloth: Cloth, seconds: f32, blows: usize| {
            self.pose(me, at.add(head), true);
            self.office().without_villain();
            self.wait(20);
            let yaw = yaw_of(me.sub(at));
            let turn = if cloth.state == ClothState::Still { cloth.yaw } else { yaw };
            self.office().cloths.all[i] = Cloth { at, yaw: turn, ..cloth };
            (0..(seconds / TICK) as usize).for_each(|_| self.session().play(TICK, Controls::default()));
            for _ in 0..blows {
                self.office().hit_cloth(i, Hit::Crowbar);
                (0..12).for_each(|_| self.session().play(TICK, Controls::default()));
            }
            let there = self.office().cloths.all[i].at;
            self.look(there.add(head));
            self.session().hud = Hud::default();
            self.save(&format!("65-{name}"))
        };
        let is = |state| Cloth { state, ..Cloth::default() };
        // No Mostruário, a câmera vê os dois de lado.
        let (me, near, far) = (v3(47.5, 0.0, -20.0), v3(47.5, 0.0, -22.4), v3(47.5, 0.0, -26.0));
        shot("no-corredor", 0, v3(7.9, 0.0, -29.2), CLOTHS[0].at, is(ClothState::Awake), 0.05, 0);
        for (i, seconds) in [0.8, 1.6, 2.3].into_iter().enumerate() {
            shot(&format!("levantando-{i}"), 0, me, near, is(ClothState::Rising), seconds, 0)
        }
        let after = Cloth { is_after: true, ..is(ClothState::Awake) };
        for (i, seconds) in [0.5, 0.9, 1.3, 1.7].into_iter().enumerate() {
            shot(&format!("andando-{i}"), 0, me, far, after.clone(), seconds, 0)
        }
        for (i, time) in [0.3, 0.85, 0.95, 1.1, 1.4].into_iter().enumerate() {
            let close = me.add(v3(0.0, 0.0, -1.1));
            shot(&format!("golpe-{i}"), 0, me, close, Cloth { blow: Some(time - TICK), ..after.clone() }, TICK * 1.5, 0)
        }
        // De costas para a parede, a câmera sobe para cima de quem joga: a cabeça dela tem de caber.
        for (i, far) in [1.1, 2.0].into_iter().enumerate() {
            let wall = v3(6.4, 0.0, -29.0);
            let close = wall.add(v3(far, 0.0, 0.0));
            shot(&format!("encurralado-{i}"), 0, wall, close, Cloth { blow: Some(0.5), ..after.clone() }, TICK * 1.5, 0)
        }
        // Sem ninguém por perto, a câmera de costas para a parede é a de sempre.
        shot("parede-sem-ameaca", 0, v3(6.4, 0.0, -29.0), v3(8.4, 0.0, -29.0), is(ClothState::Away), 0.05, 0);
        shot("ferida", 0, me, near, after.clone(), 0.05, 1);
        shot("murchando", 0, me, near, after.clone(), 0.05, 3);
        shot("murcha", 0, me, near, Cloth { hits: 2, time: 9.0, ..is(ClothState::Fallen) }, 0.05, 0);
        for (i, me) in [(1, v3(47.5, 0.0, -21.5)), (2, v3(50.5, 0.0, -20.5)), (3, v3(68.0, 0.0, -26.5))] {
            let still = Cloth { yaw: radians(CLOTHS[i].yaw), ..is(ClothState::Still) };
            shot(&format!("manequim-{i}"), i, me, CLOTHS[i].at, still, 0.05, 0)
        }
        let waking = Cloth { waking: 1.0, ..is(ClothState::Awake) };
        shot("acordando", 1, v3(47.5, 0.0, -23.5), CLOTHS[1].at, waking, 0.05, 0);
        shot("arquivo-morto", 4, v3(41.0, 0.0, -73.5), CLOTHS[4].at, after.clone(), 0.05, 0);
        for i in [6, 7] {
            shot(&format!("data-center-{i}"), i, CLOTHS[i].at.add(v3(-2.5, 0.0, 1.6)), CLOTHS[i].at, after.clone(), 1.2, 0)
        }
    }
}
