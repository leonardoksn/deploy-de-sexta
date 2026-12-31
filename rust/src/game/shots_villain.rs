//! O vilão: de perto e de longe, cada postura e cada golpe.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    pub(super) fn villain(&mut self) {
        // At three metres, with the flashlight on him.
        self.pose(v3(7.5, 0.0, -24.0), v3(7.5, 1.5, -20.0), true);
        self.office().summon(v3(7.5, 0.0, -20.8), 0.0);
        self.wait(20);
        self.office().player.flicker = 1.0;
        self.save("09-vilao");
        // Inside a locker, through the slats.
        let i = nearest_hideout(self.office(), v3(15.4, 0.0, -10.0));
        let place = self.office().hideouts[i].place;
        self.pose(place.entrance, place.at.add(v3(0.0, 1.4, 0.0)), false);
        self.office().enter_hiding(i);
        let front = place.at.lerp(place.entrance, 3.0);
        self.office().summon(front, PI * 0.5);
        self.wait(20);
        self.save("10-armario");
        // Played until he strikes, twice.
        self.pose(v3(7.5, 0.0, -20.0), v3(7.5, 1.6, -14.0), true);
        self.office().summon(v3(7.5, 0.0, -14.0), 0.0);
        self.office().villain.brain.start_chase(Reason::Sight);
        // O primeiro golpe: o aviso, a garra que desce, o empurrão e como a imagem fica depois.
        for _ in 0..900 {
            if self.office().villain.strike.is_warning() {
                break;
            }
            self.session().play(TICK, Controls::default());
        }
        for (name, steps) in [("11-aviso", 20), ("11-golpe", 18), ("11-empurrao", 14), ("11-ferido", 90)] {
            for _ in 0..steps {
                self.session().play(TICK, Controls::default());
            }
            self.save(name);
        }
        for _ in 0..1500 {
            if self.office().downed.is_some() {
                break;
            }
            self.session().play(TICK, Controls::default());
        }
        for _ in 0..40 {
            self.session().play(TICK, Controls::default());
        }
        self.save("11-queda");
        for _ in 0..1500 {
            if self.session().screen == Screen::Playing {
                self.session().play(TICK, Controls::default());
            }
        }
        self.session().locked_left = 0.0;
        self.save("11-captura");
        self.all_saved &= self.session().screen == Screen::Caught;
    }

    /// O golpe jogado de verdade, uma foto a cada décimo de segundo: um acerto, um que mata, um erro, um no vão de uma porta
    /// e um tiro que o derruba. Em sequência se vê se o corpo pula de uma pose para a outra.
    pub(super) fn strikes(&mut self) {
        const EVERY: usize = 6;
        let way = self.office().doors[4].spot.at;
        let hall = (v3(7.5, 0.0, -20.0), v3(7.5, 0.0, -14.0));
        for (name, (player, him), shots) in [
            ("acerta", hall, 24),
            ("erra", hall, 20),
            ("porta", (way.add(v3(0.0, 0.0, 1.1)), way.add(v3(0.0, 0.0, -3.0))), 18),
            ("cai", hall, 24),
            ("mata", hall, 38),
        ] {
            self.pose(player, him.add(v3(0.0, 1.5, 0.0)), true);
            if name == "porta" && !self.office().doors[4].is_open {
                self.office().doors[4].locked = false;
                self.office().use_door(4);
                self.wait(40)
            }
            self.session().hud = Hud::default();
            let o = self.office();
            o.life.heal(4);
            if name == "mata" {
                o.life.hurt(2);
            }
            o.arrived = true;
            o.summon(him, yaw_of(player.sub(him)));
            o.villain.brain.start_chase(Reason::Sight);
            if name == "cai" {
                o.villain.pose.at = him;
                for i in 0..shots {
                    self.office().villain.pose.stance = if i < 10 { Stance::Hurt } else { Stance::Fallen };
                    self.office().villain.pose.stride = ((i as f32 - 10.0) / 10.0).clamp(0.0, 1.0);
                    self.save(&format!("seq-{name}-{i:02}"))
                }
                continue;
            }
            for _ in 0..900 {
                if self.office().villain.strike.is_warning() {
                    break;
                }
                self.session().play(TICK, Controls::default());
            }
            for i in 0..shots {
                self.save(&format!("seq-{name}-{i:02}"));
                for _ in 0..EVERY {
                    // Recua até sair do alcance.
                    let back = if name == "erra" && i < 9 { -1.0 } else { 0.0 };
                    self.session().play(TICK, Controls { ahead: back, ..Default::default() });
                }
            }
            self.session().screen = Screen::Playing;
            self.session().locked_left = 0.0;
        }
    }

    /// Os golpes novos jogados de verdade, um a cada décimo de segundo: a investida que pega e a que acaba na parede, a
    /// varredura, a tira que acerta e a que crava.
    pub(super) fn blows(&mut self) {
        let (north, south) = (v3(7.5, 0.0, -26.0), v3(7.5, 0.0, -20.0));
        for (name, kind, player, him, shots) in [
            ("investida", BlowKind::Charge, north, south, 26),
            ("parede", BlowKind::Charge, v3(7.5, 0.0, -13.0), v3(7.5, 0.0, -18.5), 34),
            ("varredura", BlowKind::Sweep, north, north.add(v3(0.9, 0.0, 0.9)), 14),
            ("estilhaco", BlowKind::Shard, north, north.add(v3(0.0, 0.0, 8.0)), 18),
            ("estilhaco-longe", BlowKind::Shard, north, north.add(v3(0.0, 0.0, 11.8)), 20),
            ("cravada", BlowKind::Shard, north, north.add(v3(0.0, 0.0, 6.0)), 22),
        ] {
            self.pose(player, him.add(v3(0.0, 1.5, 0.0)), true);
            self.session().hud = Hud::default();
            let o = self.office();
            o.life.heal(4);
            o.shard = None;
            o.arrived = true;
            // Na varredura, quem joga está ao lado dele.
            let turned = if kind == BlowKind::Sweep { radians(100.0) } else { 0.0 };
            o.summon(him, yaw_of(player.sub(him)) + turned);
            o.villain.brain.start_chase(Reason::Sight);
            o.warn(kind);
            for i in 0..shots {
                self.session().hud = Hud::default();
                self.save(&format!("seq-{name}-{i:02}"));
                for _ in 0..6 {
                    // Depois de sair da frente, os olhos voltam para ele.
                    if matches!((name, i), ("parede", 13..) | ("cravada", 14..)) {
                        let o = self.office();
                        o.player.yaw = yaw_of(o.villain.at.sub(o.player.at))
                    }
                    // Quem escapa anda para o lado antes do fim do aviso.
                    let leaves = matches!((name, i), ("parede", 6..=12) | ("cravada", 8..=13));
                    self.session().play(TICK, Controls { right: f32::from(leaves), ..Default::default() });
                }
            }
            self.session().screen = Screen::Playing;
            self.session().locked_left = 0.0;
        }
    }

    /// A tira de perto: no ar, vindo para quem joga, e cravada na parede.
    pub(super) fn strips(&mut self) {
        for (name, at, look, tip, way) in [
            ("no-ar", v3(7.5, 0.0, -26.0), v3(7.5, 1.5, -20.0), v3(7.3, 1.3, -23.0), v3(0.0, 0.0, -1.0)),
            ("de-lado", v3(7.5, 0.0, -26.0), v3(7.5, 1.5, -20.0), v3(7.9, 1.3, -23.6), v3(1.0, 0.0, 0.0)),
            ("na-parede", v3(7.2, 0.0, -20.0), v3(8.7, 1.3, -22.0), v3(8.62, 1.35, -22.0), v3(0.8, -0.05, -0.6)),
        ] {
            self.pose(at, look, true);
            self.office().without_villain();
            self.session().hud = Hud::default();
            self.office().shard = Some(Shard { at: tip, velocity: Vec3::ZERO, way, time: 0.0 });
            self.save(&format!("12-tira-{name}"))
        }
    }

    /// The villain in everything he does, three metres away (a varredura e o arremesso da tira, em `blows`), from the front and from the side.
    pub(super) fn poses(&mut self) {
        let at = v3(7.5, 0.0, -26.6);
        for (name, stance, stride) in [
            ("anda", Stance::Walk, 0.4),
            ("persegue", Stance::Chase, 0.5),
            ("alcanca", Stance::Reach, 0.0),
            ("abaixa", Stance::Stoop, 0.0),
            ("ferido", Stance::Hurt, 0.0),
            ("ajoelha", Stance::Kneel, 0.0),
            ("cai", Stance::Fallen, 1.0),
            ("ergue", Stance::Raise, 0.0),
            ("golpeia", Stance::Strike, 0.0),
            ("arma", Stance::Draw, 0.0),
            ("estoca", Stance::Thrust, 0.0),
            ("erra", Stance::Missed, 0.0),
            ("levanta", Stance::Rise, 0.0),
            ("arrasta", Stance::Crawl, 0.4),
            ("derrota", Stance::Defeat, 0.0),
            ("prepara", Stance::Brace, 0.0),
            ("investe", Stance::Rush, 0.3),
            ("atordoado", Stance::Dazed, 0.0),
            ("recolhe", Stance::Coil, 0.0),
            ("mira", Stance::Aim, 0.0),
        ] {
            for (side, yaw) in [("frente", 0.0), ("lado", 100.0)] {
                self.pose(v3(7.5, 0.0, -29.3), at.add(v3(0.0, 1.0, 0.0)), true);
                self.session().hud = Hud::default();
                let o = self.office();
                (o.arrived, o.villain.active) = (true, true);
                o.villain.pose = Pose { at, yaw: radians(yaw), stance, stride, moving: stance != Stance::Reach };
                self.game.renderer.settle(&mut self.game.session.office);
                self.save(&format!("12-{name}-{side}"));
            }
        }
    }

    /// The villain down the corridor, far enough to test that he still reads. Last, so that no other number moves.
    pub(super) fn far_away(&mut self) {
        for (name, torch) in [("90-vilao-15m", true), ("90-vilao-15m-sem-lanterna", false)] {
            self.pose(v3(7.5, 0.0, -13.0), v3(7.5, 1.4, -28.0), torch);
            self.session().hud = Hud::default();
            let o = self.office();
            (o.arrived, o.villain.active) = (true, true);
            let at = v3(7.5, 0.0, -28.0);
            o.villain.pose = Pose { at, yaw: 0.0, stance: Stance::Walk, stride: 0.4, moving: true };
            self.game.renderer.settle(&mut self.game.session.office);
            self.save(name);
        }
    }

    /// O vilão de longe, no escuro, diante de uma porta, no meio dela, de perto, com o braço erguido, andando, correndo e ao
    /// lado de quem joga. `DEPLOY_GIRO` põe a câmera noutro ângulo.
    pub(super) fn standing(&mut self) {
        // A corta-fogo do corredor principal e a que sai da recepção para o norte.
        let (hall, wide) = (FIRE_DOORS, 4);
        let [shut, way] = [hall, wide].map(|i| self.office().doors[i].spot.at);
        let (calm, chase, strike) = (Stance::Walk, Stance::Chase, Stance::Reach);
        // O passo de quem está parado.
        const STILL: f32 = 0.0;
        let (near, there) = (v3(0.2, 0.0, -36.5), v3(-4.0, 0.0, -36.5));
        // O nome, quem joga, o vilão, para onde ele olha em graus, a altura olhada, a lanterna, a porta aberta, a postura e
        // o passo.
        let mut stands = vec![
            ("m-corredor-8m", v3(6.8, 0.0, -15.0), v3(7.5, 0.0, -23.0), 175.0, 1.4, true, None, calm, STILL),
            ("m-escuro", shut.add(v3(-0.7, 0.0, 4.2)), shut.add(v3(0.1, 0.0, 0.9)), 175.0, 1.7, false, None, calm, STILL),
            ("m-escuro-6m", v3(6.8, 0.0, -17.0), v3(7.5, 0.0, -23.0), 175.0, 1.4, false, None, calm, STILL),
            ("m-escuro-8m", v3(6.8, 0.0, -15.0), v3(7.5, 0.0, -23.0), 175.0, 1.4, false, None, calm, STILL),
            // Os dois lado a lado, para a escala: a câmera vem de `DEPLOY_OLHO`.
            ("m-ao-lado", v3(-2.6, 0.0, -36.3), v3(-4.0, 0.0, -36.5), 205.0, 1.2, true, None, calm, STILL),
            ("m-diante-da-porta", shut.add(v3(-0.7, 0.0, 4.8)), shut.add(v3(0.1, 0.0, 0.9)), 165.0, 1.6, true, None, calm, STILL),
            ("m-na-porta", way.add(v3(1.0, 0.0, 4.2)), way.add(v3(0.0, 0.0, -0.1)), 180.0, 1.5, true, Some(wide), calm, 0.4),
            ("m-na-porta-lado", way.add(v3(3.0, 0.0, 2.8)), way.add(v3(0.0, 0.0, 0.3)), 180.0, 1.5, true, Some(wide), calm, 1.0),
            ("m-perto", v3(7.0, 0.0, -20.6), v3(7.5, 0.0, -22.4), 172.0, 1.75, true, None, calm, STILL),
            ("m-golpe", v3(7.0, 0.0, -20.0), v3(7.5, 0.0, -22.4), 172.0, 2.1, true, None, strike, STILL),
            ("m-golpe-5m", v3(6.8, 0.0, -17.4), v3(7.5, 0.0, -22.4), 175.0, 1.7, true, None, strike, STILL),
            ("m-parede-clara", v3(8.6, 0.0, -18.0), v3(6.6, 0.0, -21.6), 205.0, 1.4, true, None, calm, STILL),
            ("m-parede-escura", v3(6.4, 0.0, -18.0), v3(8.4, 0.0, -21.6), 155.0, 1.4, true, None, calm, STILL),
            ("m-escala", v3(-1.8, 0.0, -36.5), v3(-4.0, 0.0, -36.5), 270.0, 1.5, true, None, calm, STILL),
            ("m-lado", v3(-1.6, 0.0, -37.4), v3(-4.8, 0.0, -36.7), 222.0, 1.1, true, None, calm, STILL),
            ("m-de-frente", v3(-1.5, 0.0, -36.5), v3(-4.0, 0.0, -36.5), 270.0, 1.15, true, None, calm, STILL),
            ("m-no-chao", v3(-1.9, 0.0, -36.5), v3(-4.0, 0.0, -36.5), 270.0, 0.2, true, None, calm, STILL),
            ("m-porta-perto", way.add(v3(0.5, 0.0, 3.4)), way.add(v3(0.0, 0.0, -0.1)), 180.0, 1.4, true, Some(wide), calm, 0.4),
            ("m-andando-1", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -22.4), 172.0, 1.4, true, None, calm, 0.1),
            ("m-andando-2", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -22.0), 172.0, 1.4, true, None, calm, 0.6),
            ("m-andando-3", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -21.6), 172.0, 1.4, true, None, calm, 1.1),
            ("m-correndo", v3(6.8, 0.0, -18.4), v3(7.5, 0.0, -22.4), 172.0, 1.4, true, None, chase, 0.3),
            ("m-corpo-frente", near, there, 270.0, 2.0, true, None, calm, STILL),
            ("m-corpo-perfil", near, there, 180.0, 2.0, true, None, calm, STILL),
            ("m-corpo-costas", near, there, 90.0, 2.0, true, None, calm, STILL),
            ("m-corpo-escuro-frente", near, there, 270.0, 2.0, false, None, calm, STILL),
            ("m-corpo-escuro-perfil", near, there, 180.0, 2.0, false, None, calm, STILL),
            ("m-corpo-escuro-costas", near, there, 90.0, 2.0, false, None, calm, STILL),
            ("m-ao-lado", v3(-3.4, 0.0, -36.5), v3(-4.2, 0.0, -35.2), 250.0, 1.3, true, None, calm, STILL),
        ];
        // O corte da troca de corpo, a doze poses por segundo: com `DEPLOY_ETAPA=2 DEPLOY_POSE=crescendo`, o passo é o segundo.
        let cut: Vec<String> = (0..=36).map(|i| format!("m-troca-{i:02}")).collect();
        for (i, name) in cut.iter().enumerate() {
            stands.push((name.as_str(), near, there, 270.0, 2.0, true, None, calm, i as f32 / 12.0))
        }
        for (name, player, him, yaw, height, torch, open, stance, stride) in stands {
            self.pose(player, him.add(v3(0.0, height, 0.0)), torch);
            let o = self.office();
            o.without_villain();
            if let Some(i) = open.filter(|i| !o.doors[*i].is_open) {
                o.doors[i].locked = false;
                o.use_door(i);
            }
            self.wait(40);
            self.session().hud = Hud::default();
            let o = self.office();
            o.player.flicker = 1.0;
            o.villain.active = true;
            o.arrived = true;
            // A câmera que segue só vem se ele estiver perto.
            o.villain.at = him;
            o.villain.pose = Pose { at: him, yaw: radians(yaw), stance, stride, moving: stride > STILL };
            self.game.renderer.settle(&mut self.game.session.office);
            self.save(name);
        }
    }
}
