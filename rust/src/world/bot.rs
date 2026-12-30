//! A player that walks by itself: used by the tests, the screenshots and the benchmark.

use crate::prelude::*;

pub struct Bot {
    pub path: Vec<Vec3>,
    pub goal: Option<Vec3>,
    pub door_rest: f32,
    /// Standing where the errand is done, and until the key is pressed again.
    pub working: bool,
    pub press_left: f32,
}

impl Default for Bot {
    fn default() -> Bot {
        Bot { path: Vec::new(), goal: None, door_rest: 0.0, working: false, press_left: 0.0 }
    }
}

impl Bot {
    /// The controls that take the player towards the point, opening the doors on the way.
    pub fn walk_to(&mut self, o: &Office, goal: Vec3, run: bool, delta: f32) -> Controls {
        if self.goal != Some(goal) {
            self.goal = Some(goal);
            self.path = o.path(o.player.at, goal);
        }
        // Destrancando ou tirando a barra: outro toque largaria.
        if o.working.is_some() {
            return Controls::default();
        }
        self.door_rest -= delta;
        if self.path.is_empty() {
            return Controls::default();
        }
        // Wider than what a step with its swing goes past, or it turns back and loses the door it came through.
        if flat_distance(o.player.at, beside(o.player.at, self.path[self.path.len() - 1])) < 0.2 {
            let _ = self.path.pop();
        }
        if self.path.is_empty() {
            return Controls::default();
        }
        let next = beside(o.player.at, self.path[self.path.len() - 1]);
        let mut c = Bot::look_at(o, v3(next.x, o.eye().y, next.z));
        // A closed door ahead: opens it and gives it time to swing.
        if let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
            // A mão também acha a porta trancada ao lado do caminho, que não é a dele.
            && (!o.is_locked_to_player(i) || o.pockets.opens(bolt_of(i)))
            && self.door_rest <= 0.0
        {
            self.door_rest = 0.8;
            c.use_pressed = true;
        }
        if self.door_rest > 0.0 {
            return c;
        }
        // Turns before walking, so as not to hug the corners.
        if c.turn.abs() < 0.5 {
            c.ahead = 1.0;
            c.run = run;
        }
        c
    }

    /// Turns the view to a point at once.
    pub fn look_at(o: &Office, point: Vec3) -> Controls {
        let to = point.sub(o.eye());
        let pitch = to.y.atan2(to.x.hypot(to.z));
        Controls { turn: angle_difference(o.player.yaw, yaw_of(to)), tilt: pitch - o.player.pitch, ..Default::default() }
    }

    /// Whether the player is standing there.
    pub fn is_at(o: &Office, goal: Vec3) -> bool {
        flat_distance(o.player.at, goal) < 0.25
    }
}
