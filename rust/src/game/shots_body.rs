//! O corpo de quem joga: movimentos, gestos e o alcance da mão.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    /// The movements of the hands and of the body, picture by picture.
    pub(super) fn movements(&mut self) {
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().visited[Z_MAIN_CORRIDOR] = true;
        self.session().hud = Hud::default();
        for (i, raise) in [0.2, 0.35, 0.5, 0.65, 0.8, 0.92].into_iter().enumerate() {
            self.office().player.battery.turn_off();
            self.office().player.handset = Handset::held(raise);
            self.save(&format!("82-celular-{i}"));
        }
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        self.office().player.handset = Handset { page: PhonePage::Messages, ..Handset::held(1.0) };
        self.save("89-notas");
        self.receive(name_of(FROM_THE_TASK), line_of(FROM_THE_TASK, 0));
        self.save("89-notas-e-mensagem");
        self.session().hud = Hud::default();
        self.office().player.handset = Handset::default();
        self.pose(v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5), true);
        for thing in THINGS {
            self.office().hold_only(thing);
            self.save(&format!("85-na-mao-{thing:?}").to_lowercase());
        }
        self.office().hold_only(Thing::Bandage);
        for (i, wrapping) in [2.4, 1.5, 0.6].into_iter().enumerate() {
            self.office().pack.wrapping = wrapping;
            self.save(&format!("86-enfaixa-{i}"));
        }
        let pack = &mut self.office().pack;
        *pack = Pack { is_open: true, cursor: 1, ..Pack::default() };
        for thing in [Thing::Crowbar, Thing::Gun, Thing::Bandage, Thing::Rounds] {
            self.office().stow(Carried { thing });
        }
        self.save("87-mochila");
        self.receive(name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0));
        self.session().hud.take(&Cue::Notice("Trancada.".to_string()), 5.0);
        self.save("87-mochila-com-mensagem");
        self.session().hud = Hud::default();
        self.office().pack = Pack { is_open: true, ..Pack::default() };
        self.office().stow(Carried { thing: Thing::Stapler });
        self.office().stow(Carried { thing: Thing::Mug });
        self.save("87-mochila-meio-vazia");
        self.office().pack = Pack::default();
        for (name, fused) in [("88-setor-antes", false), ("88-setor-com-fusivel", true)] {
            self.pose(v3(-13.5, 0.0, -9.0), v3(-13.5, 1.4, -29.0), false);
            self.session().hud = Hud::default();
            if fused {
                self.office().hold_only(Thing::Fuse);
                self.office().use_breaker(0);
                self.wait(30);
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        let desk = self.office().closed_hideouts + 4;
        for (name, i) in [("83-armario", nearest_hideout(self.office(), v3(13.4, 0.0, -14.6))), ("84-mesa", desk)] {
            let place = self.office().hideouts[i].place;
            let start = placed_yaw(place.at, place.yaw).transform_point3(v3(0.35, 0.0, 1.5));
            self.pose(start, place.at.add(v3(0.0, 1.0, 0.0)), true);
            self.session().hud = Hud::default();
            self.office().start_hiding(i);
            for part in 0..6 {
                self.save(&format!("{name}-entra-{part}"));
                self.wait(14);
            }
            self.wait(30);
            self.office().start_leaving(true);
            for part in 0..4 {
                self.wait(11);
                self.save(&format!("{name}-sai-{part}"));
            }
            self.wait(30);
        }
    }

    pub(super) fn gestures(&mut self) {
        let (at, look) = (v3(-3.0, 0.0, -34.5), v3(-14.0, 1.5, -34.5));
        for (name, torch, raise, wrapping, hurt) in [
            ("g-lanterna", true, 0.0, 0.0, false),
            ("g-ler-meio", false, 0.5, 0.0, false),
            ("g-ler", false, 1.0, 0.0, false),
            ("g-curativo-1", false, 0.0, 2.6, true),
            ("g-curativo-2", false, 0.0, 1.9, true),
            ("g-curativo-3", false, 0.0, 1.2, true),
            ("g-curativo-lanterna", true, 0.0, 1.5, true),
            ("g-ferido", false, 0.0, 0.0, true),
            ("g-ferido-lanterna", true, 0.0, 0.0, true),
        ] {
            self.pose(at, look, torch);
            self.session().hud = Hud::default();
            self.office().player.handset = if raise > 0.0 { Handset::held(raise) } else { Handset::default() };
            if wrapping > 0.0 {
                self.office().hold_only(Thing::Bandage);
                self.office().pack.wrapping = wrapping;
                // De lado para a câmera: o gesto é na frente do corpo.
                self.office().player.yaw += PI * 0.55;
            }
            if hurt {
                let life = &mut self.office().life;
                life.hurt(life.quarters - 1);
            }
            self.save(name);
        }
        self.pose(at, look, false);
        let life = &mut self.office().life;
        life.hurt(life.quarters - 1);
        for i in 0..4 {
            for _ in 0..9 {
                self.office().tick(TICK, Controls { ahead: 1.0, ..Controls::default() });
            }
            self.session().hud = Hud::default();
            self.save(&format!("g-manca-{i}"));
        }
        let low = |o: &Office, open: bool| {
            (0..o.hideouts.len()).find(|i| o.hideouts[*i].place.low && o.hideouts[*i].place.open == open)
        };
        for (name, open) in [("g-mesa-aberta", true), ("g-mesa-fechada", false)] {
            let Some(i) = low(self.office(), open) else { continue };
            let place = self.office().hideouts[i].place;
            let start = placed_yaw(place.at, place.yaw).transform_point3(v3(0.35, 0.0, 1.5));
            self.pose(start, place.at.add(v3(0.0, 1.0, 0.0)), true);
            self.session().hud = Hud::default();
            self.office().start_hiding(i);
            for part in 0..4 {
                self.wait(14);
                self.save(&format!("{name}-entra-{part}"));
            }
            self.wait(60);
            self.session().hud = Hud::default();
            self.save(&format!("{name}-dentro"));
            self.office().start_leaving(true);
            for part in 0..2 {
                self.wait(16);
                self.save(&format!("{name}-sai-{part}"));
            }
        }
        // A cabeça virada para um item no chão, de cada lado, e para o vilão.
        let at_head = v3(7.5, 0.0, -29.3);
        for (name, item, villain) in [
            ("g-olha-nada", None, None),
            ("g-olha-esquerda", Some(v3(-1.6, 0.9, -0.6)), None),
            ("g-olha-direita", Some(v3(1.6, 0.9, -0.6)), None),
            ("g-olha-vilao", None, Some(v3(-3.0, 0.0, -2.5))),
        ] {
            self.pose(at_head, at_head.add(v3(0.0, 1.4, -6.0)), true);
            self.session().hud = Hud::default();
            let o = self.office();
            o.loose.clear();
            o.pickups.truncate(1);
            o.pickups[0].spot.at = at_head.add(item.unwrap_or(v3(0.0, 0.0, 40.0)));
            if let Some(villain) = villain {
                (o.arrived, o.villain.active) = (true, true);
                o.villain.pose.at = at_head.add(villain);
            }
            eprintln!("{name}: {:?}", o.interest(None));
            self.save(name);
        }
        // Agachado no aberto: parado e no meio de um passo.
        let low = Controls { crouch: true, ..Controls::default() };
        for (name, ahead) in [("g-agachado", 0.0), ("g-agachado-andando", 1.0)] {
            self.pose(at, look, false);
            for i in 0..90 {
                self.office().tick(TICK, Controls { ahead: if i < 60 { 0.0 } else { ahead }, ..low });
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        // Atrás de um móvel: parado e agachado a mesa esconde, de pé não.
        for (name, height) in [("g-atras-mesa", DESK_HEIGHT), ("g-atras-balcao", 0.96), ("g-atras-divisoria", 1.25)] {
            let found = self
                .office()
                .solids
                .iter()
                .find(|s| (s.hi.y - height).abs() < 0.01 && s.lo.y < 0.1 && s.hi.x - s.lo.x > 1.2 && s.hi.z - s.lo.z < 2.0);
            let Some(solid) = found.copied() else {
                eprintln!("{name}: nenhum móvel com essa altura");
                continue;
            };
            let x = (solid.lo.x + solid.hi.x) * 0.5;
            let at = v3(x, 0.0, solid.hi.z + 0.45);
            for (suffix, crouching) in [("abaixo", true), ("acima", false)] {
                self.pose(at, v3(x, 1.2, solid.lo.z - 2.0), false);
                for _ in 0..60 {
                    self.office().tick(TICK, Controls { crouch: crouching, ..Controls::default() });
                }
                self.session().hud = Hud::default();
                self.save(&format!("{name}-{suffix}"));
            }
        }
    }

    /// Os alcances da mão: pegar de cada altura e de cada lado, e a porta. De cada um, o toque,
    /// o braço a caminho, a mão encostando, o quadro em que ela fecha, logo depois e a volta.
    pub(super) fn reaches(&mut self) {
        // Um móvel dessa altura com lugar para ficar de pé ao lado: onde ficar e a beirada do tampo.
        let by = |o: &Office, low: f32, high: f32| {
            let solids = o.solids.iter().filter(|s| s.lo.y < 0.1 && s.hi.y > low && s.hi.y < high && s.hi.x - s.lo.x > 0.5);
            solids.copied().find_map(|s| {
                let middle = v3((s.lo.x + s.hi.x) * 0.5, 0.0, (s.lo.z + s.hi.z) * 0.5);
                let sides = [(v3(0.0, 0.0, 1.0), s.hi.z - middle.z), (v3(0.0, 0.0, -1.0), middle.z - s.lo.z)];
                sides.into_iter().find_map(|(out, half)| {
                    let stand = middle.add(out.scale(half + 0.42));
                    let top = middle.add(out.scale(half - 0.16)).add(v3(0.0, s.hi.y, 0.0));
                    let free = flat_distance(o.grid.nearest_point(stand), stand) < 0.05
                        && line_clear(&o.solids, stand.add(v3(0.0, s.hi.y + 0.2, 0.0)), top.add(v3(0.0, 0.2, 0.0)), BLOCKS_BODY);
                    free.then_some((stand, top))
                })
            })
        };
        let open = v3(-3.0, 0.0, -34.5);
        let o = self.office();
        let desk = by(o, DESK_HEIGHT - 0.02, DESK_HEIGHT + 0.02).unwrap_or((open, open.add(v3(-0.55, DESK_HEIGHT, 0.0))));
        let tall = by(o, 1.55, 1.95).unwrap_or((open, open.add(v3(-0.45, 1.75, 0.0))));
        // O nome, onde ficar, onde está a coisa, quanto o corpo está virado para o lado dela, lanterna, agachado.
        let takes: [(&str, Vec3, Vec3, f32, bool, bool); 9] = [
            ("h-chao", open, open.add(v3(-0.5, 0.0, 0.0)), 0.0, false, false),
            ("h-chao-lanterna", open, open.add(v3(-0.5, 0.0, 0.1)), 0.0, true, false),
            ("h-chao-agachado", open, open.add(v3(-0.5, 0.0, 0.0)), 0.0, false, true),
            ("h-mesa", desk.0, desk.1, 0.0, false, false),
            ("h-alto", tall.0, tall.1, 0.0, false, false),
            ("h-esquerda", desk.0, desk.1, 1.1, false, false),
            ("h-direita", desk.0, desk.1, -1.1, false, false),
            ("h-direita-lanterna", desk.0, desk.1, -1.1, true, false),
            ("h-atras", open, open.add(v3(-0.8, 0.0, 0.0)), 2.9, false, false),
        ];
        for (name, at, thing, turned, torch, crouch) in takes {
            self.pose(at, thing, torch);
            let o = self.office();
            o.without_villain();
            o.pickups.clear();
            o.loose = vec![LooseSpot { thing: Thing::Stapler, at: thing, yaw: 30.0, thrown: true, count: 1 }];
            (o.player.at, o.player.pitch) = (at, 0.0);
            o.player.yaw = yaw_of(v3(thing.x - at.x, 0.0, thing.z - at.z)) + turned;
            Shots::work_light(o);
            let c = Controls { crouch, ..Controls::default() };
            for _ in 0..if crouch { 40 } else { 2 } {
                o.tick(TICK, c)
            }
            eprintln!("{name}: alvo {:?}", o.near_target());
            o.tick(TICK, Controls { use_pressed: true, ..c });
            self.reach_frames(name, c)
        }
        // A porta: andando, correndo, de cada lado, fechando atrás de si e trancada.
        let o = self.office();
        let free = (0..o.doors.len())
            .find(|i| !o.doors[*i].locked && !o.doors[*i].spot.has_blinds && bolt_of(*i) == Bolt::Free && ROOM_DOORS.contains(i))
            .unwrap_or(0);
        // O nome, a porta, o lado, correndo, fechando, trancada, de lanterna.
        let doors: [(&str, usize, f32, bool, bool, bool, bool); 8] = [
            ("h-abrir-andando", free, 1.0, false, false, false, false),
            ("h-abrir-do-outro-lado", free, -1.0, false, false, false, false),
            ("h-abrir-lanterna", free, 1.0, false, false, false, true),
            ("h-abrir-correndo", free, 1.0, true, false, false, false),
            ("h-abrir-correndo-do-outro-lado", free, -1.0, true, false, false, false),
            ("h-fechar", free, 1.0, false, true, false, false),
            ("h-fechar-correndo", free, 1.0, true, true, false, false),
            ("h-trancada", D_PANTRY, 1.0, false, false, true, false),
        ];
        for (name, i, side, run, shut, locked, torch) in doors {
            self.pose(open, open.add(v3(-1.0, 1.4, 0.0)), torch);
            let o = self.office();
            o.without_villain();
            let spot = o.doors[i].spot;
            let side = if locked { -o.doors[i].inside } else { side };
            (o.doors[i].locked, o.doors[i].is_open, o.doors[i].angle) =
                (locked, shut, if shut { spot.open_degrees } else { 0.0 });
            o.solids[o.doors[i].solid].layer = if shut { 0 } else { ON_DOORS };
            // Fechando, ele acabou de passar: está do lado para onde a folha abre, de costas para o vão.
            let leaf = -spot.open_degrees.signum();
            let (z, x) = if shut { (0.5 * leaf, -0.2) } else { (if run { 1.5 } else { 1.05 } * side, 0.15) };
            o.player.at = placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z));
            let toward = v3(spot.at.x - o.player.at.x, 0.0, spot.at.z - o.player.at.z);
            o.player.yaw = yaw_of(if shut { toward.scale(-1.0) } else { toward });
            o.player.pitch = 0.0;
            Shots::work_light(o);
            let c = Controls { ahead: 1.0, run, ..Controls::default() };
            for _ in 0..if shut {
                1
            } else if run {
                16
            } else {
                8
            } {
                o.tick(TICK, c)
            }
            eprintln!("{name}: alvo {:?}, porta {i}", o.near_target());
            o.tick(TICK, Controls { use_pressed: true, ..c });
            self.reach_frames(name, c)
        }
    }

    /// Uma luz de trabalho por cima de quem joga, só para a foto: no escuro do jogo não se veria a mão encostar.
    pub(super) fn work_light(o: &mut Office) {
        let at = o.player.at.add(v3(0.0, 2.5, 0.0));
        o.fixed_lights.push(Light { at, color: v3(1.0, 0.9, 0.75).scale(2.2), reach: 6.0, layers: L_OPEN | L_MOVING, decay: 1.0 })
    }

    /// Seis momentos do alcance que acabou de começar.
    pub(super) fn reach_frames(&mut self, name: &str, c: Controls) {
        type Moment = fn(&Fetching) -> bool;
        let moments: [Moment; 6] = [
            |now| now.seconds > 0.0,
            |now| now.going() >= 0.5,
            |now| now.seconds + 1.5 * TICK >= now.grab,
            |now| now.has_grabbed(),
            |now| now.coming() >= 0.22,
            |now| now.coming() >= 0.5,
        ];
        for (part, is_time) in moments.into_iter().enumerate() {
            for _ in 0..240 {
                if self.office().reaching.is_none_or(|now| is_time(&now)) {
                    break;
                }
                self.office().tick(TICK, c)
            }
            self.session().hud = Hud::default();
            self.save(&format!("{name}-{part}"));
        }
    }
}
