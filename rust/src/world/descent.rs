//! A descida, cena 10: o que há depois da porta da saída. Um corredor curto, uma porta com barra, três lances retos no
//! escuro, a sala dos funcionários e a janelinha que dá no mercado apagado. Fica fora da malha e das zonas do andar: ele
//! não entra aqui, e o andar para quando quem joga passa da porta.
//!
//! As contas são no plano, como as de `stairs.rs`: a altura sai de `fall_at`, e só serve para os olhos e os ouvidos.

use crate::prelude::*;

/// O meio do corredor e dos lances.
const LINE: f32 = -37.0;
const HALF: f32 = 1.1;
/// A porta da barra, na parede oeste da zona da escada.
pub const BAR_DOOR: Stand = Stand { at: Vec3 { x: -19.0, y: 0.0, z: LINE }, yaw: 90.0 };
/// Onde cada lance começa e acaba.
const FLIGHTS: [(f32, f32); 3] = [(-20.6, -24.6), (-25.8, -29.8), (-31.0, -35.0)];
const FLIGHT_FALLS: f32 = 2.1;
const STEPS: usize = 12;
const BOTTOM: f32 = FLIGHT_FALLS * -3.0;
/// Do degrau ao teto.
const ROOM_ABOVE: f32 = 3.1;
/// A porta comum, com o cartaz.
pub const STAFF_DOOR: Stand = Stand { at: Vec3 { x: -36.2, y: BOTTOM, z: LINE }, yaw: 90.0 };
/// A sala dos funcionários.
const STAFF: Area = Area { x: -42.2, z: -39.7, width: 6.0, depth: 5.4 };
const STREET_DOOR: Stand = Stand { at: Vec3 { x: -39.6, y: BOTTOM, z: -39.7 }, yaw: 0.0 };
/// A porta da janelinha, e o meio do vidro dela.
const WINDOW_DOOR: Stand = Stand { at: Vec3 { x: -42.2, y: BOTTOM, z: LINE }, yaw: 90.0 };
const WINDOW: Vec3 = Vec3 { x: 0.0, y: 1.62, z: 0.0 };
const WINDOW_HALF: (f32, f32) = (0.22, 0.3);
/// O que se vê do mercado, e o pano, no fundo.
const MARKET: Area = Area { x: -56.0, z: -42.0, width: 13.8, depth: 10.0 };
pub const CLOTH_AT: Vec3 = Vec3 { x: -50.6, y: BOTTOM, z: LINE };
pub const CLOTH_FRAMES: usize = 9;

/// Quanto quem joga leva para fechar a porta e pôr a barra.
const SHUTS: f32 = 0.7;
const BARS: f32 = 1.3;
const LETS_GO: f32 = 1.8;
const FIRST_BLOW: f32 = 2.7;
/// O passo nos degraus, do passo comum.
const STAIR_PACE: f32 = 0.7;
/// Entre uma pancada e a seguinte: cada vez mais longe uma da outra, até a última.
const BLOW_GAPS: [f32; 6] = [2.0, 2.8, 4.0, 5.6, 7.6, 10.0];
/// Na janelinha: o mercado parado, o pano que se levanta, e ele de pé.
const CLOTH_WAITS: f32 = 2.0;
const CLOTH_RISES: f32 = 3.6;
const CLOTH_STANDS: f32 = 2.2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Descent {
    /// Há quanto tempo a porta da barra se fecha.
    pub shut: Option<f32>,
    pub blows: usize,
    /// O tremor da última, em segundos que faltam.
    shake: f32,
    next_blow: f32,
    is_open: bool,
    staff_angle: f32,
    /// Há quanto tempo se olha pela janelinha.
    pub window: Option<f32>,
}

impl Descent {
    pub fn is_barred(&self) -> bool {
        self.shut.is_some_and(|time| time >= BARS)
    }

    /// Quantos graus a porta da barra está aberta.
    pub fn bar_angle(&self) -> f32 {
        let closed = self.shut.map_or(0.0, |time| (time / SHUTS).min(1.0));
        100.0 * (1.0 - closed * closed) + 1.4 * (self.shake * 60.0).sin() * self.shake
    }

    pub fn staff_angle(&self) -> f32 {
        self.staff_angle
    }

    /// Em que quadro o pano está, do chão até de pé. Aos trancos, como tudo aqui.
    pub fn cloth_frame(&self) -> usize {
        let rises = (self.window.unwrap_or(0.0) - CLOTH_WAITS) / CLOTH_RISES;
        (rises.clamp(0.0, 1.0) * (CLOTH_FRAMES - 1) as f32) as usize
    }
}

/// O chão da descida, medido do piso do andar. `None` fora dela.
pub fn fall_at(at: Vec3) -> Option<f32> {
    if at.x > BAR_DOOR.at.x || (at.z - LINE).abs() > 5.5 {
        return None;
    }
    Some(FLIGHTS.iter().map(|(top, end)| ((top - at.x) / (top - end)).clamp(0.0, 1.0) * -FLIGHT_FALLS).sum())
}

impl Office {
    /// Passou da porta da saída: o andar fica para trás, como está.
    pub fn begin_descent(&mut self) {
        self.descent = Some(Descent::default());
        self.villain.active = false;
        self.arrived = false;
        self.player.crouch_latched = false;
        self.close_panel();
        self.scene_shot = Some(self.descent_shot())
    }

    /// Um passo da descida. Devolve se é nela que se está.
    pub(crate) fn tick_descent(&mut self, delta: f32, controls: Controls) -> bool {
        let Some(mut now) = self.descent else { return false };
        self.player.battery.tick(delta);
        let is_shutting = now.shut.is_some_and(|time| time < LETS_GO);
        let free = !is_shutting && now.window.is_none();
        // No escuro, degrau a degrau: não se corre.
        let is_on_steps = FLIGHTS.iter().any(|(top, end)| self.player.at.x < *top && self.player.at.x > *end);
        let pace = if is_on_steps { STAIR_PACE } else { 1.0 };
        let slow = Controls { run: false, ahead: controls.ahead * pace, right: controls.right * pace, ..controls };
        let c = if free { slow } else { Controls::default() };
        self.turn_player(c.turn, c.tilt);
        if c.light_pressed {
            self.press_flashlight()
        }
        self.move_player(delta, c);
        let runs = self.player.running && self.player.velocity.length() > self.player.tuning.walk_speed;
        let _ = self.player.breath.tick(self.player.tuning.breath, runs, delta);

        self.tick_barred_door(&mut now, delta);
        if c.use_pressed {
            self.use_in_descent(&mut now)
        }
        now.staff_angle = move_toward(now.staff_angle, if now.is_open { 98.0 } else { 0.0 }, delta * 150.0);
        // As duas portas são paredes enquanto fechadas.
        let radius = self.player.tuning.radius;
        if now.shut.is_some() {
            self.player.at.x = self.player.at.x.min(BAR_DOOR.at.x - radius - 0.1)
        }
        if now.staff_angle < 60.0 {
            self.player.at.x = self.player.at.x.max(STAFF_DOOR.at.x + radius + 0.1)
        }
        let glass = WINDOW_DOOR.at;
        if now.window.is_none() && now.is_open && flat_distance(self.player.at, glass) < 0.85 {
            now.window = Some(0.0);
            self.player.velocity = Vec3::ZERO
        }
        if let Some(time) = &mut now.window {
            let before = *time;
            *time += delta;
            if before < CLOTH_WAITS && *time >= CLOTH_WAITS {
                self.sound(S_CLOAK_FALLS, CLOTH_AT.add(Vec3::Y), 2.0)
            }
        }
        self.descent = Some(now);
        self.scene_shot = Some(self.descent_shot());
        if now.window.is_some_and(|time| time >= CLOTH_WAITS + CLOTH_RISES + CLOTH_STANDS) && self.mission.win() {
            self.running = false;
            self.cues.push(Cue::Won)
        }
        self.tick_speech(delta);
        self.tick_lamps(delta);
        true
    }

    /// Quem passa da porta a fecha e põe a barra; do outro lado, a pancada.
    fn tick_barred_door(&mut self, now: &mut Descent, delta: f32) {
        let door = BAR_DOOR.at;
        now.shake = (now.shake - delta).max(0.0);
        let Some(before) = now.shut else {
            if self.player.at.x < door.x - 0.95 {
                now.shut = Some(0.0);
                now.next_blow = FIRST_BLOW
            }
            return;
        };
        let time = before + delta;
        now.shut = Some(time);
        let passed = |at: f32| before < at && time >= at;
        if time < LETS_GO {
            // Volta-se para ela, com as mãos na barra.
            let ease = 1.0 - (-9.0 * delta).exp();
            let place = v3(door.x - 0.72, 0.0, LINE);
            self.player.at = self.player.at.lerp(place, ease);
            self.player.velocity = Vec3::ZERO;
            self.player.yaw += angle_difference(self.player.yaw, yaw_of(v3(1.0, 0.0, 0.0))) * ease;
            self.player.pitch += (0.0 - self.player.pitch) * ease
        }
        let middle = door.add(v3(0.0, 1.3, 0.0));
        if passed(SHUTS) {
            self.sound(S_DOOR_CLOSE, middle, 4.0)
        }
        if passed(BARS) {
            self.sound(S_BAR_DONE, middle, 4.0)
        }
        now.next_blow -= delta;
        if now.next_blow > 0.0 || now.blows > BLOW_GAPS.len() || now.window.is_some() {
            return;
        }
        let db = 9.0 - 2.5 * now.blows as f32;
        self.sound(S_CHARGE_WALL, middle, db);
        self.sound(S_HELD, middle, db);
        now.shake = 0.3;
        now.next_blow = BLOW_GAPS.get(now.blows).copied().unwrap_or(f32::MAX);
        now.blows += 1
    }

    /// `E` só abre a porta do cartaz e tenta a da rua.
    fn use_in_descent(&mut self, now: &mut Descent) {
        let at = self.player.at;
        if !now.is_open && flat_distance(at, STAFF_DOOR.at) < 1.5 {
            now.is_open = true;
            self.sound(S_DOOR_OPEN, STAFF_DOOR.at.add(Vec3::Y), 0.0)
        } else if now.is_open && flat_distance(at, STREET_DOOR.at) < 1.4 {
            self.sound(S_DOOR_LOCKED, STREET_DOOR.at.add(Vec3::Y), 2.0)
        }
    }

    /// Uma câmera parada em cada trecho, que segue quem desce só com o olhar.
    fn descent_shot(&self) -> Shot {
        let at = self.player.at;
        let chest = lifted(at).add(v3(0.0, 1.15, 0.0));
        let shot = |x: f32, y: f32, z: f32, look: Vec3| Shot { eye: v3(x, y, z), look, is_apart: false, torch: 0.0 };
        if self.descent.is_some_and(|now| now.window.is_some()) {
            let eye = WINDOW_DOOR.point(WINDOW.add(v3(0.0, 0.04, 0.42)));
            // Quase nada de luz: só o bastante para a névoa se abrir até o fundo.
            return Shot { is_apart: true, torch: 0.02, ..shot(eye.x, eye.y, eye.z, CLOTH_AT.add(v3(0.0, 1.05, 0.0))) };
        }
        match at.x {
            // De frente para a porta da barra.
            x if x > -21.4 => shot(-22.9, 1.25, LINE - 0.55, chest.lerp(BAR_DOOR.at.add(v3(0.0, 1.35, 0.0)), 0.5)),
            x if x > -25.4 => shot(-20.0, 2.6, LINE + 0.7, chest),
            x if x > -30.6 => shot(-30.9, FLIGHT_FALLS * -2.0 + 2.5, LINE - 0.7, chest),
            x if x > STAFF_DOOR.at.x => shot(-30.2, FLIGHT_FALLS * -2.0 + 2.6, LINE + 0.7, chest),
            _ => shot(STAFF.x + STAFF.width - 0.35, BOTTOM + 2.6, STAFF.z + 0.35, chest),
        }
    }

    /// As teclas de quem desce, para os robôs e os testes.
    pub fn descent_hands(&self) -> Controls {
        let Some(now) = self.descent else { return Controls::default() };
        let is_at_the_door = !now.is_open && self.player.at.x < STAFF_DOOR.at.x + 1.2;
        let goal = if now.is_open { WINDOW_DOOR.at } else { STAFF_DOOR.at };
        let way = Vec3 { y: 0.0, ..goal.sub(self.player.at) };
        let turn = angle_difference(self.player.yaw, yaw_of(way));
        let ahead = if turn.abs() < 0.5 && !is_at_the_door { 1.0 } else { 0.0 };
        Controls { turn: turn.clamp(-0.12, 0.12), ahead, use_pressed: is_at_the_door, ..Controls::default() }
    }
}

const RAILING: Look = Look { tint: v3(0.3, 0.24, 0.12), ..IRON };
const COLD_TUBE: Look = Look { glow: v3(0.72, 0.9, 1.0), energy: 1.6, ..PAINT };
const STAFF_WALL: Look = Look { tint: v3(1.12, 1.16, 1.12), ..CONCRETE };

impl Plan {
    /// O corredor, os lances, a sala e o pedaço do mercado que se vê.
    pub fn descent(&mut self) {
        let across = |from: f32, to: f32| Area { x: from, z: LINE - HALF, width: to - from, depth: HALF * 2.0 };
        // As paredes descem com os lances, retas: da porta da saída até embaixo.
        for line in [LINE - HALF - WALL * 0.5, LINE + HALF + WALL * 0.5] {
            for (from, to, bottom) in [(BAR_DOOR.at.x, EXIT_AT.x - 0.1, 0.0), (STAFF_DOOR.at.x, BAR_DOOR.at.x, BOTTOM)] {
                self.bare_wall(WallRun { vertical: false, line, from, to, bottom, top: HEIGHT }, CONCRETE)
            }
        }
        let floors = [(-20.6, -19.05), (-25.8, -24.6), (-31.0, -29.8), (-36.2, -35.0)];
        for (i, (from, to)) in floors.into_iter().enumerate() {
            let y = -FLIGHT_FALLS * i as f32;
            self.slab(across(from, to), y, CONCRETE, L_STAIRS, false);
            self.slab(across(from, to), y + ROOM_ABOVE, CONCRETE, L_STAIRS, true)
        }
        for (i, (top, end)) in FLIGHTS.into_iter().enumerate() {
            self.flight(top, end, -FLIGHT_FALLS * i as f32)
        }
        self.thing("batente de aço", 60, BAR_DOOR.place(), L_STAIRS, Mesh::steel_frame);
        self.staff_room();
        self.dark_market()
    }

    /// Uma parede fora das zonas: as do andar só se desenham dos lados que têm zona.
    fn bare_wall(&mut self, w: WallRun, look: Look) {
        let pieces = ((w.to - w.from) / 2.5).ceil().max(1.0);
        let long = (w.to - w.from) / pieces;
        for i in 0..pieces as usize {
            let along = w.from + long * (i as f32 + 0.5);
            let y = (w.bottom + w.top) * 0.5;
            let (center, size) = match w.vertical {
                true => (v3(w.line, y, along), v3(WALL, w.top - w.bottom, long)),
                false => (v3(along, y, w.line), v3(long, w.top - w.bottom, WALL)),
            };
            self.case(size, center, look, L_STAIRS);
            self.solid(center, size)
        }
    }

    fn flight(&mut self, top: f32, end: f32, from_y: f32) {
        let run = (top - end) / STEPS as f32;
        let rise = FLIGHT_FALLS / STEPS as f32;
        for i in 0..STEPS {
            let x = top - run * (i as f32 + 0.5);
            let y = from_y - rise * (i as f32 + 0.5);
            self.case(v3(run + 0.004, 0.4, HALF * 2.0), v3(x, y - 0.2, LINE), CONCRETE, L_STAIRS);
            self.case(v3(0.05, 0.012, HALF * 2.0), v3(x - run * 0.5 + 0.025, y + 0.004, LINE), RAILING, L_STAIRS)
        }
        let chunk = self.chunk(L_STAIRS, v3((top + end) * 0.5, 0.0, LINE), Reach::Always);
        let mesh = &mut self.chunks[chunk].mesh;
        // O teto acompanha o lance, virado para baixo.
        let cuts: Vec<f32> = (0..=6).map(|i| i as f32 / 6.0).collect();
        let slope = v3(end - top, -FLIGHT_FALLS, 0.0);
        mesh.flat(v3(top, from_y + ROOM_ABOVE, LINE - HALF), Vec3::Z.scale(HALF * 2.0), slope, &cuts, &cuts, CONCRETE);
        for side in [-1.0, 1.0] {
            let z = LINE + side * (HALF - 0.08);
            mesh.wire(HERE, &[(top, from_y + 0.95, z), (end, from_y - FLIGHT_FALLS + 0.95, z)], 0.025, 6, RAILING)
        }
    }

    /// A malha do cenário em volta deste ponto, para o que só existe uma vez.
    fn built_there(&mut self, at: Vec3) -> &mut Mesh {
        let chunk = self.chunk(L_STAIRS, at, Reach::Always);
        &mut self.chunks[chunk].mesh
    }

    fn staff_room(&mut self) {
        let high = BOTTOM + 3.0;
        let (west, east, north, south) = (STAFF.x, STAFF.x + STAFF.width, STAFF.z, STAFF.z + STAFF.depth);
        self.slab(STAFF, BOTTOM, CONCRETE, L_STAIRS, false);
        self.slab(STAFF, high, CEILING, L_STAIRS, true);
        let half = DOOR_WIDTH * 0.5;
        let over = BOTTOM + DOOR_HEIGHT;
        let mut run = |vertical: bool, line: f32, from: f32, to: f32, bottom: f32| {
            self.bare_wall(WallRun { vertical, line, from, to, bottom, top: high }, STAFF_WALL)
        };
        for line in [north - 0.05, south + 0.05] {
            run(false, line, west, east, BOTTOM)
        }
        for line in [west - 0.05, east + 0.05] {
            run(true, line, north, LINE - half, BOTTOM);
            run(true, line, LINE + half, south, BOTTOM);
            run(true, line, LINE - half, LINE + half, over)
        }
        self.solid(WINDOW_DOOR.point(v3(0.0, 1.3, 0.0)), v3(0.1, 2.6, DOOR_WIDTH));
        for stand in [STAFF_DOOR, WINDOW_DOOR] {
            self.thing("batente", 0, stand.place(), L_STAIRS, Mesh::door_frame)
        }
        self.built_there(WINDOW_DOOR.at).window_door(WINDOW_DOOR.place());
        self.thing("batente de aço", 60, STREET_DOOR.place(), L_STAIRS, Mesh::steel_frame);
        let leaf = STREET_DOOR.place().mul(placed_yaw(v3(-half, 0.0, 0.06), 0.0));
        self.built_there(STREET_DOOR.at).exit_leaf(leaf);
        // Os armários dos funcionários, dos dois lados.
        let row = |from: f32, z: f32, yaw: f32| (0..4).map(move |i| (from + LOCKER_WIDTH * i as f32, z, yaw));
        let deep = LOCKER_DEPTH * 0.5 + 0.02;
        for (x, z, yaw) in row(west + 0.5, south - deep, 180.0).chain(row(west + 0.5, north + deep, 0.0).take(2)) {
            let place = v3(x, BOTTOM, z);
            self.thing("armário", 0, placed_yaw(place, yaw), L_STAIRS, Mesh::locker);
            let front = hinged(place, yaw, LOCKER_WIDTH * -0.5 + 0.02, LOCKER_DEPTH * 0.5 - 0.02, 0.0);
            self.built_there(place).locker_front(front);
            self.solid(v3(x, BOTTOM * 0.5 + 1.0, z), v3(LOCKER_WIDTH, -BOTTOM + 2.0, LOCKER_DEPTH))
        }
        let clock = Stand { at: v3(west, BOTTOM, -38.5), yaw: 90.0 };
        self.thing("relógio de ponto", 0, clock.place(), L_STAIRS, Mesh::time_clock);
        // Uma luz fria, a única da descida.
        let lamp = v3(-39.4, high, LINE);
        self.case(v3(1.3, 0.07, 0.2), lamp.sub(v3(0.0, 0.035, 0.0)), PLASTIC_LIGHT, L_STAIRS);
        self.case(v3(1.2, 0.03, 0.09), lamp.sub(v3(0.0, 0.08, 0.0)), COLD_TUBE, L_STAIRS);
        self.light(lamp.sub(v3(0.0, 0.5, 0.0)), v3(0.7, 0.88, 1.0), 2.2, 7.5, L_STAIRS);
        // O cartaz do uniforme, ao lado da porta, do lado da escada.
        self.uniform_poster(Stand { at: v3(-36.06, BOTTOM + 1.65, LINE + 0.88), yaw: 90.0 })
    }

    /// Um corpo sem rosto, com o avental e o crachá: sem letreiro, como tudo no cenário.
    fn uniform_poster(&mut self, stand: Stand) {
        let chunk = self.chunk(L_STAIRS, stand.at, Reach::Always);
        let mesh = &mut self.chunks[chunk].mesh;
        let paint = |r: f32, g: f32, b: f32| stuff(T_PAPER, v3(r, g, b), 1.0);
        let parts = [
            (v3(0.38, 0.56, 0.01), v3(0.0, 0.0, 0.0), SHEET),
            (v3(0.09, 0.1, 0.004), v3(0.0, 0.17, 0.007), paint(0.62, 0.5, 0.42)),
            (v3(0.17, 0.2, 0.004), v3(0.0, 0.01, 0.007), paint(0.75, 0.76, 0.74)),
            (v3(0.11, 0.21, 0.004), v3(0.0, -0.03, 0.01), paint(0.5, 0.12, 0.1)),
            (v3(0.03, 0.04, 0.004), v3(0.045, 0.06, 0.013), SHEET),
        ];
        for (size, center, look) in parts {
            mesh.box_of(stand.place(), size, center, look)
        }
    }

    /// Só o que cabe na janelinha: duas gôndolas, e o fundo.
    fn dark_market(&mut self) {
        self.slab(MARKET, BOTTOM, CONCRETE, L_STAIRS, false);
        self.slab(MARKET, BOTTOM + 4.2, CEILING, L_STAIRS, true);
        let (north, south) = (MARKET.z, MARKET.z + MARKET.depth);
        self.case(v3(0.1, 4.2, MARKET.depth), v3(MARKET.x, BOTTOM + 2.1, LINE), CONCRETE, L_STAIRS);
        for z in [north, south] {
            self.case(v3(MARKET.width, 4.2, 0.1), v3(MARKET.x + MARKET.width * 0.5, BOTTOM + 2.1, z), CONCRETE, L_STAIRS)
        }
        for z in [LINE - 2.3, LINE + 2.3] {
            for i in 0..3 {
                let x = -45.6 - 2.5 * i as f32;
                self.built_there(v3(x, BOTTOM, z)).shelf_run(placed_yaw(v3(x, BOTTOM, z), 0.0), i as u64)
            }
        }
        // O que sobra de luz vem de trás do pano: ele se recorta. São as luzes de emergência do teto.
        for (x, z) in [(-53.6, LINE + 0.8), (-48.4, LINE - 1.2)] {
            self.emergency_lamp(v3(x, BOTTOM + 4.2, z), L_STAIRS)
        }
        self.light(v3(-53.6, BOTTOM + 2.6, LINE + 0.8), v3(0.45, 0.62, 0.8), 9.0, 9.0, L_STAIRS);
        self.light(v3(-48.4, BOTTOM + 3.4, LINE - 1.2), v3(0.45, 0.6, 0.75), 2.4, 6.0, L_STAIRS)
    }
}

impl Mesh {
    /// A folha da porta da barra, da dobradiça para +x. Com a pancada ela estufa para o lado da escada, -z.
    pub fn bar_door(&mut self, is_bent: bool) {
        let steel = stuff(T_METAL, v3(0.7, 0.74, 0.72), 0.9);
        let (wide, high) = (DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02);
        for (corner, across) in [(v3(wide, 0.01, -0.03), -wide), (v3(0.0, 0.01, 0.03), wide)] {
            let first = self.vertices.len();
            let far = Vec2::new(0.999, 0.0);
            self.sheet(corner, v3(across, 0.0, 0.0), v3(0.0, high, 0.0), (10, 16), Vec2::new(0.0, 0.999), far, steel);
            for c in self.vertices[first..].iter_mut().filter(|_| is_bent) {
                let (x, y) = ((c.at.x - 0.66) / 0.36, (c.at.y - 1.5) / 0.52);
                let dent = 0.24 * (-(x * x + y * y)).exp();
                c.at.z -= dent;
                c.normal = c.normal.add(v3(x, y, 0.0).scale(-dent * 3.0 * c.normal.z.signum())).normalize_or_zero()
            }
        }
        for x in [0.0, wide] {
            self.box_of(HERE, v3(0.03, high, 0.07), v3(x, high * 0.5 + 0.01, 0.0), IRON)
        }
        for y in [0.3, 1.3, 2.3] {
            self.hinge(at_point(HERE, 0.03, y, -0.04), 0.14, 0.014)
        }
    }

    /// A barra, atravessada nos dois ganchos do batente. O meio da porta é a origem.
    pub fn door_bar(&mut self) {
        self.box_of(HERE, v3(DOOR_WIDTH + 0.5, 0.11, 0.05), v3(0.0, 1.08, -0.2), stuff(T_METAL, v3(0.62, 0.4, 0.26), 0.8));
        for x in [-0.74, 0.74] {
            self.box_of(HERE, v3(0.08, 0.2, 0.16), v3(x, 1.06, -0.14), IRON)
        }
    }

    fn window_door(&mut self, at: Transform) {
        let paint = stuff(T_DOOR, v3(0.9, 0.95, 0.95), 0.7);
        let (half, high) = (DOOR_WIDTH * 0.5 - 0.01, DOOR_HEIGHT - 0.02);
        let (x, y) = WINDOW_HALF;
        let (low, top) = (WINDOW.y - y, WINDOW.y + y);
        for (from, to, bottom, up) in [(-half, half, 0.01, low), (-half, half, top, high), (-half, -x, low, top), (x, half, low, top)] {
            self.box_of(at, v3(to - from, up - bottom, 0.05), v3((from + to) * 0.5, (up + bottom) * 0.5, 0.0), paint)
        }
        // O caixilho, e a barra de empurrar.
        for side in [-1.0, 1.0] {
            self.box_of(at, v3(0.025, y * 2.0, 0.08), v3(side * x, WINDOW.y, 0.0), IRON);
            self.box_of(at, v3(x * 2.0 + 0.05, 0.025, 0.08), v3(0.0, WINDOW.y + side * y, 0.0), IRON)
        }
        self.wire(at, &[(-0.4, 1.02, 0.08), (0.4, 1.02, 0.08)], 0.02, 6, METAL)
    }

    /// Uma gôndola de 2,4 m, com o que sobrou nas prateleiras.
    fn shelf_run(&mut self, at: Transform, seed: u64) {
        let mut rng = Rng::seeded(9100 + seed);
        self.box_of(at, v3(2.4, 1.75, 0.05), v3(0.0, 0.88, 0.0), IRON);
        for y in [0.12, 0.55, 0.98, 1.41] {
            self.box_of(at, v3(2.4, 0.03, 0.8), v3(0.0, y, 0.0), METAL);
            for side in [-1.0, 1.0] {
                for i in 0..9 {
                    if rng.unit_f32() < 0.25 {
                        continue;
                    }
                    let tall = rng.range_f32(0.14, 0.32);
                    let shade = rng.range_f32(0.4, 1.1);
                    let spot = v3(-1.06 + 0.265 * i as f32, y + 0.015 + tall * 0.5, side * 0.22);
                    self.box_of(at, v3(0.2, tall, 0.24), spot, stuff(T_PAPER, v3(shade, shade * 0.9, shade * 0.8), 0.8))
                }
            }
        }
    }

    /// O pano, do monte no chão (0) até de pé. Não há forma embaixo que se reconheça.
    pub fn cloth(&mut self, frame: usize) {
        let up = frame as f32 / (CLOTH_FRAMES - 1) as f32;
        let tall = 0.32.lerp(2.35, up * up * (3.0 - 2.0 * up));
        let look = stuff(T_TROUSERS, v3(3.6, 3.5, 3.2), 1.2);
        let ring = |high: f32| {
            let heap = 1.15 * (1.0 - high * high).max(0.0).sqrt();
            // De pé: a barra no chão, os ombros, e em cima algo pequeno demais para uma cabeça.
            let standing = match high {
                h if h < 0.74 => 0.66.lerp(0.54, h / 0.74),
                h if h < 0.83 => 0.54.lerp(0.24, ((h - 0.74) / 0.09).powi(2)),
                h => 0.24 * (1.0 - ((h - 0.83) / 0.17).powi(3)).max(0.0),
            };
            heap.lerp(standing, up)
        };
        let outline: Vec<(f32, f32)> = (0..=18).map(|i| i as f32 / 18.0).map(|high| (ring(high), high * tall)).collect();
        let first = self.vertices.len();
        self.turned(HERE, &outline, 22, look);
        for c in &mut self.vertices[first..] {
            let turn = c.at.z.atan2(c.at.x);
            let high = c.at.y / tall;
            // As dobras descem retas; no chão, elas se amontoam.
            let fold = 1.0 + (0.12 * (turn * 7.0 + high * 2.0).sin() + 0.06 * (turn * 13.0).sin()) * (1.0 - high * 0.7);
            let lean = 0.16 * up * high * high;
            c.at.x = c.at.x * fold + lean;
            c.at.z *= fold * 1.0.lerp(0.8, up);
            c.at.y *= 1.0 + 0.14 * (1.0 - up) * (turn * 3.0 + 1.0).sin()
        }
    }
}
