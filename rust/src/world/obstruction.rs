//! What stands between the player and a thing: no use goes through a wall, a pane, a shut door or a tall
//! piece of furniture, and lockers and desks are only used from their front.

use crate::prelude::*;

/// Over every desk and counter, under the lintel of every door: what is in the way at this height is a wall,
/// a pane, a shut door or something as tall as a locker.
const HEIGHT_OF_THE_LINE: f32 = 1.45;

/// Até onde, para cada lado do meio de um aparelho, se está de frente para ele.
const FRONT_HALF: f32 = 0.62;

/// Os aparelhos de tela e teclado, que só se usam em pé e de frente: onde ficam, e a que distância do meio deles
/// começa a frente.
pub fn standing_place(target: Target) -> Option<(Stand, f32)> {
    match target {
        Target::Task(job @ (Job::Mail | Job::Screen)) => Some((job.stand(), 0.2)),
        Target::Task(Job::Version) | Target::Step(Stretch::Prepare) => Some((COMPUTER, 0.4)),
        Target::Step(Stretch::Confirm) => Some((OLD_SERVER, 0.42)),
        _ => None,
    }
}

impl Office {
    /// Whether there is a way of the hand from where the player is to the place where the thing is used.
    pub fn is_unobstructed(&self, target: Target) -> bool {
        let at = self.player.at;
        let own_door = match target {
            Target::Door(i) => Some(self.doors[i].solid),
            _ => None,
        };
        if let Target::Place(i) = target {
            let h = self.hideouts[i].place;
            // Where the body is, seen from the thing: +Z is out of its front.
            let local = turn_y(at.sub(h.at), -radians(h.yaw));
            let front = if i >= self.closed_hideouts {
                0.3
            } else if h.low {
                0.44
            } else {
                0.29
            };
            if local.z < front {
                return false;
            }
        }
        if standing_place(target).is_some() && (self.player.crouching || !self.is_facing_the_keys(target)) {
            return false;
        }
        let level = |p: Vec3| v3(p.x, HEIGHT_OF_THE_LINE, p.z);
        self.use_points(target).into_iter().any(|point| {
            let (from, to) = (level(at), level(point));
            self.solids.iter().enumerate().all(|(n, s)| {
                // What holds the point is the shelf or the case the thing itself is in.
                let is_own = own_door == Some(n) || s.contains(point);
                is_own || s.layer & BLOCKS_BODY == 0 || s.hit(from, to).is_none()
            })
        })
    }

    /// Do lado do teclado, onde alguém se sentaria, e não ao lado nem atrás.
    fn is_facing_the_keys(&self, target: Target) -> bool {
        standing_place(target).is_some_and(|(stand, front)| {
            let local = turn_y(self.player.at.sub(stand.at), -radians(stand.yaw));
            local.z > front && local.x.abs() < FRONT_HALF
        })
    }

    /// Se é só ficar em pé para alcançar um aparelho.
    pub fn must_stand_for(&self) -> Option<Target> {
        if !self.player.crouching {
            return None;
        }
        let near = |(target, b): &(Target, Solid)| self.is_facing_the_keys(*target) && self.near(b.lo, b.hi, crate::world::assist::NEAR).is_some();
        self.fixtures_to_use().into_iter().find(near).map(|(target, _)| target)
    }

    /// Where the hand goes to use a thing: in front of it, clear of its own box and of the wall it is on.
    fn use_points(&self, target: Target) -> Vec<Vec3> {
        let out = |stand: Stand, x: f32, z: f32| vec![stand.point(v3(x, 0.0, z))];
        match target {
            // By either face, for it opens from both.
            Target::Door(i) => {
                let d = self.doors[i].spot;
                let face = turn_y(v3(0.0, 0.0, 0.2), radians(d.yaw));
                vec![d.at.add(face), d.at.sub(face)]
            }
            Target::Place(i) => {
                let h = self.hideouts[i].place;
                let stand = Stand { at: h.at, yaw: h.yaw };
                if i >= self.closed_hideouts {
                    return out(stand, 0.0, 0.35);
                }
                let (front, side) = if h.low { (0.59, DESK_WIDTH * 0.5 - 0.15) } else { (0.44, LOCKER_WIDTH * 0.5 - 0.1) };
                [-side, 0.0, side].map(|x| stand.point(v3(x, 0.0, front))).to_vec()
            }
            Target::Item(i) => vec![self.pickups[i].spot.at],
            Target::Loose(i) => vec![self.loose[i].at],
            Target::Task(job) => out(job.stand(), 0.0, if matches!(job, Job::Mail | Job::Version) { 0.36 } else { 0.27 }),
            Target::Aid(i) => out(AID_BOXES[i], 0.0, 0.25),
            // A sheet on a table is taken from any side; one on a wall, from the side it faces.
            Target::Clue(clue) => {
                let p = self.clue_place(clue);
                let off = if p.flat { Vec3::ZERO } else { turn_y(v3(0.0, 0.0, 0.08), radians(p.turn)) };
                vec![p.at.add(off)]
            }
            Target::Gun => out(GUN_CASE, 0.0, 0.29),
            Target::SaveSpot(i) => out(SAVE_SPOTS[i], 0.0, 0.82),
            Target::Reader => out(EXIT, 0.2, 0.29),
            Target::Breaker(i) => out(SECTORS[i].breaker, 0.0, 0.25),
            Target::Step(Stretch::Prepare) => out(COMPUTER, 0.0, 0.36),
            Target::Step(Stretch::Confirm) => out(OLD_SERVER, 0.0, 0.42),
            Target::Stash(i) => out(STASHES[i].stand, 0.0, 0.42),
            Target::Cupboard(i) => vec![self.cupboards[i].before(0.2)],
            Target::Find(find) => self.find_at(find).into_iter().collect(),
        }
    }
}
