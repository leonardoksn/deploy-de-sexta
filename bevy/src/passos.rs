//! O corpo de quem joga: em vez de trocar de animação, mistura todas, cada uma com o seu peso, que muda bem
//! depressa. As de andar, correr e andar agachado dividem a mesma volta, para os pés não brigarem na mistura.
//! A conta corre a cada quadro, mas o corpo só recebe o resultado `POSES` vezes por segundo, como no PS1.

/// Na ordem dos pesos. `agachar` é o caminho de pé até agachado: não toca sozinha, fica no ponto pedido.
pub const CLIPS: [&str; 13] = [
    "parado",
    "andando",
    "correndo",
    "agachado",
    "agachado_andando",
    "agachar",
    "mirando",
    "mirando_andando",
    "mirando_direita",
    "mirando_esquerda",
    // Ferido, no lugar de `parado`, `andando` e `correndo`.
    "mancando_parado",
    "mancando",
    "mancando_correndo",
];
const LIMPING: usize = 10;
pub const LOWERING: usize = 5;
/// Quantos metros cada volta cobre (`extras.metros` do `jogador.glb`); zero para as que não andam.
const METRES: [f32; 13] = [0.0, 1.79, 3.23, 0.0, 1.15, 0.0, 0.0, 1.79, 1.10, 1.10, 0.0, 1.75, 3.0];
/// Quantas poses por segundo, sem meio-termo entre elas. Vale para quem joga e para o gerente.
pub const POSES: f32 = 12.0;
/// Abaixo desta velocidade, em m/s, o corpo mistura o passo com o parado.
const FULL_STEP: f32 = 1.0;
/// Com que pressa o passo e a corrida chegam ao pedido.
const BLEND: f32 = 30.0;
/// Segundos para descer, e também para levantar.
const LOWER: f32 = 0.25;
/// Perto das pontas do caminho, ele se mistura com `parado` ou com `agachado`.
const EDGE: f32 = 0.12;

#[derive(Default, Clone, Copy)]
pub struct Gait {
    pub weights: [f32; 13],
    /// De 0 a 1, em que ponto da volta.
    pub phase: f32,
    /// De 0, de pé, a 1, agachado: o ponto de `agachar`.
    pub crouch: f32,
    moving: f32,
    running: f32,
    started: bool,
    /// Voltas por metro da mistura de agora.
    pace: f32,
}

/// O que o corpo está fazendo: quanto de passo e de corrida, de 0 a 1, e se quer agachar.
#[derive(Clone, Copy)]
pub struct Wanted {
    moving: f32,
    running: f32,
    crouch: bool,
    /// De arma erguida: seco, sem mistura com o resto.
    pub aim: bool,
    /// Mirando, para onde se anda em relação ao corpo, em qualquer escala: para a frente e para a direita.
    pub toward: (f32, f32),
    /// Com pouca vida: manca.
    pub hurt: bool,
}

pub fn wanted(speed: f32, walk: f32, run: f32, crouch: bool) -> Wanted {
    let moving = (speed / FULL_STEP).clamp(0.0, 1.0);
    let running = ((speed - walk) / (run - walk).max(0.1)).clamp(0.0, 1.0);
    Wanted { moving, running, crouch, aim: false, toward: (1.0, 0.0), hurt: false }
}

impl Wanted {
    /// Mirando e de costas, a volta corre ao contrário.
    pub fn backwards(&self) -> bool {
        let (ahead, right) = self.toward;
        self.aim && ahead < -0.25 * ahead.hypot(right)
    }
}

impl Gait {
    /// Um quadro: `walked` são os metros andados desde o anterior. A soma dos pesos é 1.
    pub fn step(&mut self, wanted: Wanted, walked: f32, delta: f32) {
        let target = if wanted.crouch { 1.0 } else { 0.0 };
        let near = if self.started { 1.0 - (-BLEND * delta).exp() } else { 1.0 };
        self.crouch =
            if self.started { self.crouch + (target - self.crouch).clamp(-delta / LOWER, delta / LOWER) } else { target };
        self.started = true;
        self.moving += (wanted.moving - self.moving) * near;
        self.running += (wanted.running - self.running) * near;

        let (k, m, r) = (self.crouch, self.moving, self.running);
        let low = k * k * (3.0 - 2.0 * k);
        let still = 1.0 - m;
        let between = (k.min(1.0 - k) / EDGE).clamp(0.0, 1.0);
        let ends = still * (1.0 - between);
        let (up, down) = if k < 0.5 { (ends, 0.0) } else { (0.0, ends) };
        let standing = m * (1.0 - low);
        self.weights = [0.0; 13];
        self.weights[..6].copy_from_slice(&[up, standing * (1.0 - r), standing * r, down, m * low, still * between]);
        if wanted.hurt {
            for i in 0..3 {
                self.weights[LIMPING + i] = std::mem::take(&mut self.weights[i]);
            }
        }
        if wanted.aim {
            self.weights = [0.0; 13];
            let (ahead, right) = wanted.toward;
            let side = right.abs() / (ahead.abs() + right.abs()).max(0.001);
            // Com a volta ao contrário, o passo para um lado é o clipe do outro.
            let clip = if (right > 0.0) != wanted.backwards() { 8 } else { 9 };
            (self.weights[6], self.weights[7], self.weights[clip]) = (still, m * (1.0 - side), m * side);
        }

        let steps: f32 = (0..CLIPS.len()).filter(|i| Self::is_step(*i)).map(|i| self.weights[i]).sum();
        // Um salto não é andar.
        if steps > 0.001 && walked.abs() < 0.5 {
            let metres: f32 = (0..CLIPS.len()).map(|i| self.weights[i] * METRES[i]).sum::<f32>() / steps;
            self.pace = metres.recip();
            self.phase = (self.phase + walked / metres).rem_euclid(1.0)
        }
    }

    /// A volta a mostrar numa pose que vai ficar parada por 1/`POSES` s enquanto o corpo desliza `speed` m/s:
    /// adiantada meio intervalo, para o pé escorregar metade para cada lado.
    pub fn held_phase(&self, speed: f32) -> f32 {
        (self.phase + speed * self.pace * 0.5 / POSES).rem_euclid(1.0)
    }

    pub fn is_step(clip: usize) -> bool {
        METRES[clip] > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_up_again_leaves_no_trace_of_the_crouch() {
        let mut gait = Gait::default();
        // Agacha, levanta e agacha depressa, e por fim fica de pé.
        for i in 0..40 {
            gait.step(wanted(0.0, 2.3, 3.8, i % 7 < 4), 0.0, 1.0 / 60.0)
        }
        for _ in 0..60 {
            gait.step(wanted(0.0, 2.3, 3.8, false), 0.0, 1.0 / 60.0)
        }
        assert!(
            gait.weights[0] > 0.999 && gait.weights[3] + gait.weights[4] + gait.weights[LOWERING] < 0.001,
            "{:?}",
            gait.weights
        );
        assert!((gait.weights.iter().sum::<f32>() - 1.0).abs() < 0.001)
    }

    #[test]
    fn one_turn_covers_the_metres_of_the_mix() {
        let mut gait = Gait::default();
        gait.step(wanted(2.3, 2.3, 3.8, false), 0.91, 1.0 / 60.0);
        // Um salto de meio metro ou mais não conta.
        assert_eq!(gait.phase, 0.0);
        gait.step(wanted(2.3, 2.3, 3.8, false), 0.4475, 1.0 / 60.0); // um quarto da passada de 1,79 m
        assert!((gait.phase - 0.25).abs() < 0.001, "{}", gait.phase)
    }

    #[test]
    fn a_held_pose_leads_by_half_of_its_time() {
        let mut gait = Gait::default();
        gait.step(wanted(2.3, 2.3, 3.8, false), 0.0, 1.0 / 60.0);
        gait.step(wanted(2.3, 2.3, 3.8, false), 0.179, 1.0 / 60.0); // um décimo da volta
        let lead = gait.held_phase(2.148) - gait.phase; // 2,148 m/s: 0,179 m em 1/12 s
        assert!((lead - 0.05).abs() < 0.001, "{lead}")
    }

    #[test]
    fn aiming_the_legs_follow_the_direction() {
        let mixed = |ahead, right| {
            let mut gait = Gait::default();
            let mut mix = wanted(2.3, 2.3, 4.6, false);
            (mix.aim, mix.toward) = (true, (ahead, right));
            gait.step(mix, 0.1, 1.0 / 60.0);
            gait.weights
        };
        assert!(mixed(2.0, 0.0)[7] > 0.99 && mixed(-2.0, 0.0)[7] > 0.99);
        assert!(mixed(0.0, 2.0)[8] > 0.99 && mixed(0.0, -2.0)[9] > 0.99);
        // De costas e para a direita: a volta corre ao contrário, com o clipe da esquerda.
        let back_right = mixed(-1.0, 1.0);
        assert!((back_right[7] - 0.5).abs() < 0.01 && (back_right[9] - 0.5).abs() < 0.01, "{back_right:?}")
    }

    #[test]
    fn hurt_it_limps_instead_of_standing_walking_and_running() {
        for speed in [0.0, 2.3, 4.6] {
            let weights = |hurt| {
                let mut gait = Gait::default();
                gait.step(Wanted { hurt, ..wanted(speed, 2.3, 4.6, false) }, 0.0, 1.0 / 60.0);
                gait.weights
            };
            let (well, hurt) = (weights(false), weights(true));
            assert_eq!(hurt[LIMPING..], well[..3]);
            assert!(hurt[..3].iter().all(|w| *w == 0.0));
        }
    }

    #[test]
    fn going_down_goes_through_the_whole_way() {
        let mut gait = Gait::default();
        gait.step(wanted(0.0, 2.3, 4.6, false), 0.0, 1.0 / 60.0);
        let mut last = 0.0;
        for frame in 0..30 {
            gait.step(wanted(0.0, 2.3, 4.6, true), 0.0, 1.0 / 60.0);
            assert!(gait.crouch >= last && gait.crouch - last <= 1.0 / 60.0 / LOWER + 0.001);
            assert!((gait.weights.iter().sum::<f32>() - 1.0).abs() < 0.001, "{:?}", gait.weights);
            if frame == 6 {
                assert!(gait.weights[LOWERING] > 0.999, "{:?}", gait.weights)
            }
            last = gait.crouch
        }
        assert!(gait.weights[3] > 0.999, "{:?}", gait.weights)
    }
}
