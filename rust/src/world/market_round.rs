//! O robô que passeia por todas as salas do mercado: para os testes e para as medições.

use crate::prelude::*;

/// Uma volta por todas as salas, na ordem em que uma leva à outra.
pub fn market_round() -> Vec<Vec3> {
    const STOPS: [(f32, f32); 50] = [
        (6.6, 51.5),
        (7.8, 46.5),
        (8.4, 41.0),
        (8.9, 34.0),
        (8.0, 24.0),
        (8.0, 17.6),
        (14.6, 8.6),
        (17.0, 7.0),
        (24.0, 5.6),
        (35.0, 7.0),
        (47.0, 7.0),
        (64.0, 7.0),
        (64.0, 15.5),
        (60.0, 19.0),
        (52.0, 20.0),
        (49.0, 24.4),
        (44.0, 18.6),
        (39.0, 19.6),
        (31.0, 18.8),
        (22.0, 19.0),
        (14.6, 19.5),
        (14.4, 25.0),
        (14.4, 31.0),
        (14.4, 36.5),
        (14.4, 42.5),
        (14.8, 50.0),
        (11.5, 57.0),
        (13.0, 62.0),
        (16.0, 57.0),
        (24.0, 57.0),
        (28.4, 41.5),
        (49.0, 41.5),
        (49.0, 57.0),
        (45.0, 62.0),
        (45.0, 69.0),
        (22.5, 68.0),
        (29.5, 67.0),
        (36.0, 67.0),
        (54.0, 67.0),
        (60.5, 67.0),
        (68.0, 67.0),
        (84.0, 63.5),
        (78.0, 51.5),
        (80.0, 42.5),
        (90.0, 45.0),
        (74.0, 18.5),
        (101.0, 14.0),
        (110.0, 12.0),
        (101.0, 26.0),
        (99.0, 36.0),
    ];
    STOPS.map(|(x, z)| v3(x, 0.0, z)).to_vec()
}

/// Sem avançar por tanto tempo, refaz o caminho.
const PATIENCE: f32 = 1.5;

#[derive(Default)]
pub struct MarketRound {
    bot: Bot,
    /// Quantas paradas já fez, contando as voltas inteiras.
    pub done: usize,
    was: Vec3,
    still: f32,
}

impl MarketRound {
    pub fn goal(&self) -> Vec3 {
        let stops = market_round();
        stops[self.done % stops.len()]
    }

    pub fn step(&mut self, o: &Office, delta: f32) -> Controls {
        if Bot::is_at(o, self.goal()) {
            self.done += 1
        }
        if flat_distance(o.player.at, self.was) > 0.3 {
            (self.was, self.still) = (o.player.at, 0.0)
        } else {
            self.still += delta;
            if self.still > PATIENCE {
                (self.bot, self.still) = (Bot::default(), 0.0)
            }
        }
        self.bot.walk_to(o, self.goal(), false, delta)
    }
}
