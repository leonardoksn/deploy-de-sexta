//! Pure rules for what the Manager can see and hear. The caller does the raycasts.

use crate::prelude::*;

/// How the player is, as far as being seen goes.
#[derive(Clone, Copy, Default)]
pub struct Exposure {
    pub chasing: bool,
    pub flashlight_on: bool,
    /// Out of battery: what is on is only the light of the phone.
    pub phone_only: bool,
    pub running: bool,
    pub crouching: bool,
    /// The player stands in the one bright room.
    pub lit: bool,
    /// Where a breaker put the lights out. The flashlight undoes it.
    pub dark: bool,
    /// Imóvel há um instante. Só conta com a luz apagada e fora de uma perseguição.
    pub still: bool,
    /// Um móvel esconde o corpo dos olhos dele, ainda que a cabeça apareça por cima.
    pub covered: bool,
}

/// Parado no escuro, fora de uma perseguição.
fn is_quiet(how: Exposure) -> bool {
    how.still && !how.flashlight_on && !how.chasing
}

/// E atrás de um móvel: só esbarrando nele.
fn is_unnoticed(how: Exposure) -> bool {
    is_quiet(how) && how.covered
}

pub fn sight_range(tuning: ManagerTuning, how: Exposure) -> f32 {
    let mut reach = if how.chasing { tuning.chase_vision_range } else { tuning.vision_range };
    if how.flashlight_on {
        reach *= if how.phone_only { tuning.phone_range_factor } else { tuning.flashlight_range_factor };
        // The light jumps about on the walls. In a chase he already knows, and nothing changes.
        if how.running && !how.phone_only && !how.chasing {
            reach *= tuning.running_light_factor;
        }
    }
    if how.crouching {
        reach *= tuning.crouch_range_factor;
    }
    if how.lit {
        reach *= tuning.lit_range_factor;
    }
    if how.dark && !how.flashlight_on {
        reach *= tuning.dark_range_factor;
    }
    if is_unnoticed(how) {
        reach.min(tuning.still_range)
    } else if how.covered || how.chasing {
        reach
    } else if is_quiet(how) {
        tuning.open_still_range
    } else {
        // Em campo aberto, parar ou se abaixar perto dele nunca esconde.
        reach.max(tuning.open_still_range)
    }
}

/// Vision cone on the horizontal plane.
pub fn in_cone(eye: Vec3, forward: Vec3, target: Vec3, angle_degrees: f32) -> bool {
    let to_x = target.x - eye.x;
    let to_z = target.z - eye.z;
    if to_x.hypot(to_z) < 0.00001 || forward.x.hypot(forward.z) < 0.00001 {
        return true;
    }
    let cross = forward.x * to_z - forward.z * to_x;
    let dot = forward.x * to_x + forward.z * to_z;
    cross.atan2(dot).abs() <= radians(angle_degrees * 0.5)
}

/// `reachable` is false with glass in between: then being near does not count, only the cone.
pub fn can_see(
    tuning: ManagerTuning,
    eye: Vec3,
    forward: Vec3,
    target: Vec3,
    line_clear: bool,
    reachable: bool,
    how: Exposure,
) -> bool {
    if !line_clear {
        return false;
    }
    if reachable && is_too_close(tuning, eye, target, how) {
        return true;
    }
    if eye.distance(target) > sight_range(tuning, how) {
        return false;
    }
    in_cone(eye, forward, target, if how.chasing { tuning.chase_vision_angle } else { tuning.vision_angle })
}

/// O que a lanterna de quem joga conta a ele, venha de onde vier.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Glare {
    /// De perto: é alguém, e está ali.
    Near,
    /// De longe: uma luz que não devia estar acesa.
    Far,
}

/// A luz que bate nele ou no que ele tem à frente, com quem a segura a esta distância.
pub fn glare(tuning: ManagerTuning, distance: f32, how: Exposure) -> Option<Glare> {
    // A do celular mal passa dos pés.
    let weak = if how.phone_only { 0.4 } else { 1.0 };
    match distance {
        _ if !how.flashlight_on => None,
        d if d <= tuning.glare_near * weak => Some(Glare::Near),
        d if d <= tuning.glare_far * weak => Some(Glare::Far),
        _ => None,
    }
}

pub fn is_too_close(tuning: ManagerTuning, eye: Vec3, target: Vec3, how: Exposure) -> bool {
    flat_distance(eye, target) <= if is_unnoticed(how) { tuning.still_range } else { tuning.proximity_range }
}

/// Seconds of continuous sight needed to be sure of what he is seeing.
pub fn notice_time(tuning: ManagerTuning, distance: f32, reach: f32) -> f32 {
    let t = (distance / reach.max(0.01)).clamp(0.0, 1.0);
    tuning.notice_time_near.lerp(tuning.notice_time_far, t)
}

pub fn can_hear(tuning: ManagerTuning, listener: Vec3, source: Vec3, radius: f32, occluded: bool) -> bool {
    if radius <= 0.0 {
        return false;
    }
    listener.distance(source) <= radius * (if occluded { tuning.wall_noise_factor } else { 1.0 })
}
