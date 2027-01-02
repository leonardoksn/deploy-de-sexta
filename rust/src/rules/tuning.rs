//! Every number that affects balance. The defaults are the values of the Godot version
//! (`scripts/tuning/*.gd`, with nothing overridden in `resources/tuning/*.tres`),
//! except for the chase: his in `ManagerTuning`, set by `escape_tests.rs`.

use super::blows::BlowKind;
use crate::math::{Vec3, v3};

/// O que muda no monstro em cada etapa do ato 1. Quem joga corre a 4,6 m/s: ele nunca chega lá.
#[derive(Clone, Copy)]
pub struct Growth {
    pub chase_speed: f32,
    /// A garra desce duas vezes: a esquerda vem atrás da direita que errou.
    pub double_claw: bool,
    /// Tiros seguidos até os joelhos.
    pub hits_to_kneel: usize,
    pub breaks_doors: bool,
}

pub const GROWTH: [Growth; 4] = [
    Growth { chase_speed: 3.8, double_claw: false, hits_to_kneel: 4, breaks_doors: false },
    // A energia voltou: com as luzes, `dark_range_factor` deixa de valer e ele vê ao dobro da distância. Nada a somar aqui.
    Growth { chase_speed: 3.8, double_claw: false, hits_to_kneel: 4, breaks_doors: false },
    // O crachá 2.
    Growth { chase_speed: 4.0, double_claw: true, hits_to_kneel: 4, breaks_doors: false },
    // O primeiro pendrive.
    Growth { chase_speed: 4.2, double_claw: true, hits_to_kneel: 6, breaks_doors: true },
];
/// O que a forma do corpo muda na regra, só pelo tamanho dela.
#[derive(Clone, Copy)]
pub struct Form {
    /// Até que altura um tiro o acerta.
    pub tall: f32,
    /// Quanto a garra da varredura vai mais longe do que a da primeira.
    pub longer: f32,
}

pub const FORMS: [Form; 2] = [Form { tall: 2.05, longer: 0.0 }, Form { tall: 2.75, longer: 0.64 }];
/// Quanto uma porta fechada o segura antes de cair, na última etapa.
pub const BREAK_SECONDS: f32 = 1.0;

#[derive(Clone, Copy)]
pub struct ManagerTuning {
    pub reform: ReformTuning,
    pub patrol_speed: f32,
    pub investigate_speed: f32,
    pub search_speed: f32,
    pub chase_speed: f32,
    pub acceleration: f32,
    pub turn_speed: f32,
    pub vision_range: f32,
    pub chase_vision_range: f32,
    pub vision_angle: f32,
    pub chase_vision_angle: f32,
    /// Light that gets farther is seen from farther: the beam of the torch.
    pub flashlight_range_factor: f32,
    /// On top of it, for whoever runs with the flashlight on and is not being chased yet.
    pub running_light_factor: f32,
    /// With no battery left, the weak light of the phone.
    pub phone_range_factor: f32,
    pub crouch_range_factor: f32,
    pub lit_range_factor: f32,
    /// Where a breaker put the lights out.
    pub dark_range_factor: f32,
    /// Notices the player even from behind.
    pub proximity_range: f32,
    /// Com a luz apagada, parado há `still_seconds` e atrás de um móvel, só daqui para perto ele acha alguém.
    pub still_range: f32,
    /// O mesmo sem nada na frente do corpo: em campo aberto, mais perto do que isto ficar parado não esconde.
    pub open_still_range: f32,
    pub still_seconds: f32,
    pub notice_time_near: f32,
    pub notice_time_far: f32,
    pub awareness_decay: f32,
    /// From this doubt on he stops and stares, a warning before the chase.
    pub suspicion_level: f32,
    /// From this doubt on, he understands that the player is getting into a hiding place.
    pub hiding_notice_level: f32,
    pub wall_noise_factor: f32,
    /// Stands in the lit elevator before the first patrol.
    pub arrival_wait: f32,
    pub patrol_wait_min: f32,
    pub patrol_wait_max: f32,
    pub investigate_wait: f32,
    /// Stops and speaks before running after the player.
    pub chase_warning: f32,
    /// Still knows where the player is after losing sight.
    pub chase_grace: f32,
    /// Out of his sight for less than this, he still understands that the player got into a hiding place.
    pub hiding_grace: f32,
    pub chase_timeout: f32,
    /// Do último lugar em que viu quem joga, até onde ele segue no rumo que a pessoa levava.
    pub chase_lead: f32,
    /// Por quanto tempo depois de o perder de vista os passos de quem corre ainda o guiam.
    pub chase_hearing: f32,
    /// Dali em diante, sem ver ninguém, ele segue o rastro neste passo; vendo, corre outra vez.
    pub trail_speed: f32,
    /// Em plena caçada, de volta à vista dele, quem joga é reconhecido tantas vezes mais depressa.
    pub hunting_notice_factor: f32,
    /// Alguém correndo a esta distância, sem parede no meio, é gente: em `running_notice` segundos ele não tem mais dúvida,
    /// nem no escuro nem de costas.
    pub running_certain: f32,
    pub running_notice: f32,
    /// A lanterna que bate nele, ou no que ele tem à frente: até aqui, ele se vira e em `glare_notice` segundos persegue;
    /// daqui até `glare_far`, desconfia e, em `glint_notice`, vem conferir.
    pub glare_near: f32,
    pub glare_far: f32,
    pub glare_notice: f32,
    pub glint_notice: f32,
    /// Há quanto tempo quem joga anda em roda, em perseguição, para ele mudar de jeito; e em que roda.
    pub circling_seconds: f32,
    pub circling_radius: f32,
    /// Quanto adiante de quem roda ele mira o caminho, em segundos.
    pub circling_lead: f32,
    pub search_duration: f32,
    pub search_wait: f32,
    pub search_radius: f32,
    /// After losing the player he looks into every hiding place this near to where he last saw them.
    pub inspect_radius: f32,
    /// Stops, with a crack of the fingers, before walking to the first one, and before each of the others.
    pub inspect_warning: f32,
    pub inspect_next: f32,
    /// Under a desk he only stoops: how long each of the two parts takes.
    pub desk_step_time: f32,
    pub inspect_speed: f32,
    /// From one desk to the next.
    pub desk_speed: f32,
    pub inspect_open_time: f32,
    pub inspect_look_time: f32,
    pub inspect_timeout: f32,
    /// Chance of preferring the point nearer the region the player is in.
    pub player_bias: f32,
    /// How many recent points are not repeated.
    pub patrol_memory: usize,
    pub arrive_distance: f32,
    /// How often he checks what is between his eyes and somebody. Everything else about his senses
    /// counts at every step.
    pub sight_interval: f32,
    pub stuck_seconds: f32,
    pub stuck_distance: f32,
    pub door_reach: f32,
    pub step_distance: f32,
    pub chase_step_distance: f32,
    /// Low on purpose: stiff, stop-motion movement.
    pub pose_fps: f32,
    pub occluded_volume_db: f32,
    /// Low-pass of his steps behind a wall, in hertz.
    pub occluded_cutoff: f32,
}

impl Default for ManagerTuning {
    fn default() -> ManagerTuning {
        ManagerTuning {
            reform: ReformTuning::default(),
            patrol_speed: 1.45,
            investigate_speed: 3.2,
            search_speed: 1.7,
            chase_speed: GROWTH[0].chase_speed,
            acceleration: 9.0,
            turn_speed: 7.0,
            vision_range: 7.5,
            chase_vision_range: 10.0,
            vision_angle: 100.0,
            chase_vision_angle: 200.0,
            flashlight_range_factor: 1.45,
            running_light_factor: 1.6,
            phone_range_factor: 1.4,
            crouch_range_factor: 0.5,
            lit_range_factor: 1.35,
            dark_range_factor: 0.5,
            proximity_range: 1.4,
            still_range: 1.0,
            open_still_range: 3.0,
            still_seconds: 0.5,
            notice_time_near: 0.25,
            notice_time_far: 1.3,
            awareness_decay: 0.4,
            suspicion_level: 0.3,
            hiding_notice_level: 0.5,
            wall_noise_factor: 0.75,
            arrival_wait: 1.6,
            patrol_wait_min: 0.6,
            patrol_wait_max: 2.6,
            investigate_wait: 2.2,
            chase_warning: 0.4,
            chase_grace: 0.4,
            hiding_grace: 0.2,
            chase_timeout: 6.0,
            chase_lead: 6.0,
            chase_hearing: 1.3,
            trail_speed: 3.2,
            hunting_notice_factor: 2.5,
            running_certain: 6.0,
            running_notice: 0.8,
            glare_near: 7.5,
            glare_far: 13.0,
            glare_notice: 0.4,
            glint_notice: 0.9,
            circling_seconds: 2.5,
            circling_radius: 4.5,
            circling_lead: 0.8,
            search_duration: 10.0,
            search_wait: 1.3,
            search_radius: 9.0,
            inspect_radius: 6.0,
            inspect_warning: 2.4,
            inspect_next: 0.4,
            desk_step_time: 0.5,
            inspect_speed: 1.3,
            desk_speed: 2.0,
            inspect_open_time: 1.2,
            inspect_look_time: 1.0,
            inspect_timeout: 22.0,
            player_bias: 0.45,
            patrol_memory: 2,
            arrive_distance: 0.6,
            sight_interval: 1.0 / 15.0,
            stuck_seconds: 1.2,
            stuck_distance: 0.15,
            door_reach: 1.3,
            step_distance: 1.05,
            chase_step_distance: 1.45,
            pose_fps: 9.0,
            occluded_volume_db: -9.0,
            occluded_cutoff: 900.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct PlayerTuning {
    pub breath: BreathTuning,
    pub walk_speed: f32,
    pub run_speed: f32,
    pub crouch_speed: f32,
    pub acceleration: f32,
    pub radius: f32,
    pub stand_height: f32,
    pub crouch_height: f32,
    /// Distance from the top of the body to the eyes.
    pub eye_offset: f32,
    pub crouch_blend_speed: f32,
    pub battery_seconds: f32,
    pub battery_low_ratio: f32,
    pub battery_pickup_ratio: f32,
    pub flashlight_energy: f32,
    pub walk_noise: f32,
    pub run_noise: f32,
    pub crouch_noise: f32,
    pub hide_noise: f32,
    /// Getting out of a hiding place without crouching.
    pub leave_noise: f32,
    pub step_distance: f32,
    pub run_step_distance: f32,
    pub head_bob: f32,
    pub pitch_limit_degrees: f32,
    pub use_reach: f32,
    pub hidden_look_degrees: f32,
}

impl Default for PlayerTuning {
    fn default() -> PlayerTuning {
        PlayerTuning {
            breath: BreathTuning::default(),
            walk_speed: 2.3,
            run_speed: 4.6,
            crouch_speed: 1.15,
            acceleration: 14.0,
            radius: 0.28,
            stand_height: 1.7,
            crouch_height: 0.95,
            eye_offset: 0.12,
            crouch_blend_speed: 9.0,
            battery_seconds: 300.0,
            battery_low_ratio: 0.2,
            battery_pickup_ratio: 0.5,
            flashlight_energy: 5.5,
            walk_noise: 2.2,
            run_noise: 14.0,
            crouch_noise: 0.0,
            hide_noise: 2.0,
            leave_noise: 7.0,
            step_distance: 1.35,
            run_step_distance: 1.9,
            head_bob: 0.035,
            pitch_limit_degrees: 80.0,
            use_reach: 2.0,
            hidden_look_degrees: 38.0,
        }
    }
}

/// Quando ele se desfaz longe e se refaz perto.
#[derive(Clone, Copy)]
pub struct ReformTuning {
    /// Sem perceber quem joga por tanto tempo, e com tanto caminho até lá.
    pub after_seconds: f32,
    pub farther_than: f32,
    /// A que distância de quem joga, em linha reta; e a folga para quem andou enquanto o som tocava.
    pub nearest: f32,
    pub farthest: f32,
    pub slack: f32,
    /// O caminho dali acaba a esta distância de quem joga: escondido, não se chega em cima.
    pub gets_near: f32,
    pub warning_seconds: f32,
    /// De uma vez até a outra, no mínimo.
    pub rest_seconds: f32,
}

impl Default for ReformTuning {
    fn default() -> ReformTuning {
        ReformTuning {
            after_seconds: 90.0,
            farther_than: 25.0,
            nearest: 12.0,
            farthest: 15.0,
            slack: 2.5,
            gets_near: 2.0,
            warning_seconds: 3.0,
            rest_seconds: 120.0,
        }
    }
}

/// Quanto dura a corrida e quanto se leva para recuperar.
#[derive(Clone, Copy)]
pub struct BreathTuning {
    /// Correndo sem parar, e andando ou parado até recuperar tudo.
    pub run_seconds: f32,
    pub recovery_seconds: f32,
    /// Quem ficou sem ar só volta a correr com esta parte dele.
    pub second_wind: f32,
    /// Abaixo desta parte as pernas falham, até sobrar `tired_pace` da corrida.
    pub tires_below: f32,
    pub tired_pace: f32,
}

impl Default for BreathTuning {
    fn default() -> BreathTuning {
        BreathTuning {
            run_seconds: 6.0,
            recovery_seconds: 5.0,
            second_wind: 0.3,
            tires_below: 0.25,
            tired_pace: 0.8,
        }
    }
}

/// A máquina velha e a noite que ela refaz. Os números são propostas, medidas com os robôs.
#[derive(Clone, Copy)]
pub struct MachineTuning {
    /// Quanto dura aquela noite, e quantos segundos dela passam em cada um, devagar e depressa.
    pub night_seconds: f32,
    pub slow: f32,
    pub fast: f32,
    /// A que distância se ouve cada um.
    pub slow_noise: f32,
    pub fast_noise: f32,
    /// Quanto antes e quanto depois de um momento ainda se copia.
    pub early_seconds: f32,
    pub late_seconds: f32,
    /// Quanto ela leva para decidir sobre um disco, e para gravar um pedaço.
    pub settle_seconds: f32,
    pub write_seconds: f32,
    /// Quanto a tela leva para voltar, depois de se copiar fora de hora.
    pub refuse_seconds: f32,
    /// Quanto uma linha leva para virar palavra.
    pub line_seconds: f32,
}

impl Default for MachineTuning {
    fn default() -> MachineTuning {
        MachineTuning {
            night_seconds: 60.0,
            slow: 1.8,
            fast: 7.0,
            slow_noise: 2.5,
            fast_noise: 14.0,
            early_seconds: 0.2,
            late_seconds: 2.6,
            settle_seconds: 1.6,
            write_seconds: 1.2,
            refuse_seconds: 1.6,
            line_seconds: 0.9,
        }
    }
}

/// Pacing of the slice as a whole.
#[derive(Clone, Copy)]
pub struct SliceTuning {
    pub intro_message_delay: f32,
    pub message_seconds: f32,
    /// Sem achar nada nem avançar, em quanto tempo quem joga relê uma linha do caderno (p).
    pub stuck_seconds: f32,
    /// Quanto o leitor da saída leva para aceitar o crachá.
    pub reader_seconds: f32,
    /// E o crachá no leitor de uma porta: um toque, que quem foge também consegue dar.
    pub badge_seconds: f32,
    /// Quanto a guia do pedido leva para sair, no caixa central do mercado.
    pub order_seconds: f32,
    pub loud_noise_radius: f32,
    /// How much the racks drown his steps and voice.
    pub server_mask_db: f32,
    pub server_tension_factor: f32,
    /// His footsteps swing the balloons this near.
    pub balloon_distance: f32,
    pub flicker_distance: f32,
    pub tension_distance: f32,
    /// With a wall between them.
    pub occluded_tension_factor: f32,
    pub chase_tension: f32,
    pub tension_rise_per_second: f32,
    pub tension_fall_per_second: f32,
    pub flashlight_interference: f32,
    pub lamp_interference: f32,
    pub heartbeat_slow: f32,
    pub heartbeat_fast: f32,
    pub capture_look_seconds: f32,
    /// The end shows up with the keys of the game still down: its menu waits this long.
    pub end_look_seconds: f32,
    pub throw_speed: f32,
    pub mug_noise: f32,
    pub stapler_noise: f32,
    /// From the door, to slam it without looking.
    pub slam_reach: f32,
    pub slam_seconds: f32,
    /// Before the same door holds him again.
    pub latch_rest: f32,
    pub slam_noise: f32,
    pub breaker_seconds: f32,
    /// After the lights are back.
    pub breaker_rest: f32,
    /// The same with a new fuse: less, but never darkness without end.
    pub fused_breaker_rest: f32,
    pub breaker_noise: f32,
    /// Abrir e fechar um armário ou uma gaveta: ele ouve de perto.
    pub cupboard_open_noise: f32,
    pub cupboard_shut_noise: f32,
    /// A luz de dentro de um armário aberto: para ver o que ele guarda, sem clarear a sala.
    pub cupboard_glow: f32,
    /// From how near he sees who is under a desk without a front.
    pub open_desk_sight: f32,
    pub machine: MachineTuning,
}

impl Default for SliceTuning {
    fn default() -> SliceTuning {
        SliceTuning {
            intro_message_delay: 2.0,
            message_seconds: 7.0,
            stuck_seconds: 240.0,
            reader_seconds: 0.8,
            badge_seconds: 0.5,
            order_seconds: 40.0,
            loud_noise_radius: 60.0,
            server_mask_db: -14.0,
            server_tension_factor: 0.45,
            balloon_distance: 6.5,
            flicker_distance: 8.0,
            tension_distance: 13.0,
            occluded_tension_factor: 0.6,
            chase_tension: 0.75,
            tension_rise_per_second: 1.5,
            tension_fall_per_second: 0.35,
            flashlight_interference: 1.2,
            lamp_interference: 1.25,
            heartbeat_slow: 1.25,
            heartbeat_fast: 0.42,
            capture_look_seconds: 0.9,
            end_look_seconds: 8.0,
            throw_speed: 9.0,
            mug_noise: 15.0,
            stapler_noise: 11.0,
            slam_reach: 2.4,
            slam_seconds: 3.0,
            latch_rest: 30.0,
            slam_noise: 8.0,
            breaker_seconds: 25.0,
            breaker_rest: 45.0,
            fused_breaker_rest: 20.0,
            breaker_noise: 6.0,
            cupboard_open_noise: 3.5,
            cupboard_shut_noise: 3.0,
            cupboard_glow: 0.3,
            open_desk_sight: 2.6,
            machine: MachineTuning::default(),
        }
    }
}

/// How the tension director alternates pressure and rest.
#[derive(Clone, Copy)]
pub struct DirectorTuning {
    pub step_sign_distance: f32,
    /// Behind walls signs carry less.
    pub muffled_factor: f32,
    pub sign_nearness: f32,
    /// Without a sign for this long, he is drawn closer.
    pub quiet_seconds: f32,
    /// At arm's length, seconds until the peak.
    pub stress_seconds: f32,
    pub stress_decay: f32,
    pub hunt_stress_per_second: f32,
    /// He keeps away for at least this long after a peak.
    pub relief_seconds: f32,
    /// All the director knows about where the player is.
    pub region_size: f32,
    pub closer_radius: f32,
    pub away_radius: f32,
}

impl Default for DirectorTuning {
    fn default() -> DirectorTuning {
        DirectorTuning {
            step_sign_distance: 15.0,
            muffled_factor: 0.7,
            sign_nearness: 0.3,
            quiet_seconds: 9.0,
            stress_seconds: 16.0,
            stress_decay: 0.04,
            hunt_stress_per_second: 0.5,
            relief_seconds: 20.0,
            region_size: 12.0,
            closer_radius: 13.0,
            away_radius: 20.0,
        }
    }
}

/// O ritmo das visitas dele, do roteiro do ato 1: todos (p), medidos por `medida_da_presenca_dele`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WaveTuning {
    /// Que parte da noite ele deve passar no andar. É o alvo da medida, e nenhuma regra o lê.
    pub target: f32,
    /// Depois de cada visita, só um momento marcado o traz.
    pub truce_seconds: f32,
    /// Quanto dura cada visita marcada, na ordem de `VISITS`. A última vai até o fim.
    pub marked_seconds: [f32; 5],
    /// E a que um barulho provoca.
    pub noise_seconds: f32,
    /// Do barulho até o som de ele se refazendo, que ainda leva `warning_seconds`, e ele tem de andar até lá: ao todo,
    /// uns 15 s para um tiro e uns 30 para o resto.
    pub shot_wait: f32,
    pub forced_wait: f32,
    /// Aberto um salvamento, nem um momento marcado o traz antes disto.
    pub hold_seconds: f32,
}

impl Default for WaveTuning {
    fn default() -> WaveTuning {
        WaveTuning {
            target: 0.22,
            truce_seconds: 210.0,
            marked_seconds: [150.0, 120.0, 150.0, 90.0, f32::MAX],
            noise_seconds: 90.0,
            shot_wait: 7.0,
            forced_wait: 22.0,
            hold_seconds: 20.0,
        }
    }
}

/// Um golpe da sequência: quanto dura, quando chega e quanto para no acerto.
#[derive(Clone, Copy)]
pub struct SwingTuning {
    pub seconds: f32,
    pub lands: f32,
    pub stop: f32,
}

/// As armas de quem joga. Os (p) do roteiro do ato 1 estão aqui, e quem os mede são os robôs de `arms_tests.rs`.
#[derive(Clone, Copy)]
pub struct ArmsTuning {
    /// Quantas câmaras tem o tambor, com quantas balas a arma é achada, e quantos cartuchos há em cada caixa.
    pub magazine: usize,
    pub found_with: usize,
    pub box_rounds: usize,
    /// Quantos cartuchos se empilham numa vaga da mochila.
    pub rounds_stack: usize,
    pub shot_interval: f32,
    /// Recarregar é bala a bala: quanto leva cada uma, e quanto levam o tambor para sair e para voltar.
    pub round_seconds: f32,
    pub drum_seconds: f32,
    pub range: f32,
    /// Até onde se ouve um tiro.
    pub shot_noise: f32,
    /// Cada tiro no monstro: quanto ele recua, e quanto fica sem fazer nada.
    pub step_back: f32,
    pub stun_seconds: f32,
    /// Tantos acertos seguidos o põem de joelhos por tanto tempo, contando os últimos segundos, em que se levanta. Um acerto
    /// é seguido do outro se vem antes de `streak_seconds`: dá para recarregar no meio.
    pub hits_to_kneel: usize,
    pub streak_seconds: f32,
    pub kneel_seconds: f32,
    pub rise_seconds: f32,
    pub drops_per_hit: usize,
    /// O pé de cabra: a sequência de três golpes, o último mais forte.
    pub swings: [SwingTuning; 3],
    /// Pedido o seguinte durante um golpe, ele começa tanto depois do acerto; e, largado o último, até quando um
    /// novo aperto ainda conta como o seguinte.
    pub swing_chain: f32,
    pub swing_window: f32,
    /// Até onde pega, e até onde o corpo se vira sozinho para quem está perto. De lado nenhum se erra.
    pub swing_reach: f32,
    pub swing_seeks: f32,
    /// Com o alvo além de `swing_lunge_to`, o corpo avança até lá enquanto o golpe não chega, nesta velocidade.
    pub swing_lunge_to: f32,
    pub swing_lunge_speed: f32,
    /// Por quanto a câmera treme no acerto.
    pub swing_shake: f32,
    /// O bloqueio com o pé de cabra: de cada lado da frente, até quantos graus o golpe ainda bate na barra.
    pub guard_arc_degrees: f32,
    /// Com que parte do passo de sempre se anda com ele erguido.
    pub guard_pace: f32,
    /// Daqui para perto o corpo se vira para o inimigo, e com que pressa.
    pub guard_seeks: f32,
    pub guard_turn: f32,
    /// Quanto dura o tranco de um golpe aparado, que só se vê.
    pub parry_seconds: f32,
    /// Até onde se ouve um golpe que acertou.
    pub swing_noise: f32,
    /// Só o terceiro golpe desequilibra: o empurrão que corta até o golpe erguido, e até ele ceder a outro, para que não
    /// baste não parar de bater. Os dois primeiros só se veem e se ouvem.
    pub shove_seconds: f32,
    pub shove_back: f32,
    pub shove_rest: f32,
    /// Fora da luta, depois de um tiro que o desequilibrou, quanto até ele ceder a outro.
    pub shot_rest: f32,
}

impl Default for ArmsTuning {
    fn default() -> ArmsTuning {
        ArmsTuning {
            magazine: 6,
            found_with: 4,
            box_rounds: 4,
            rounds_stack: 24,
            shot_interval: 0.7,
            // Quatro balas, 1,8 s.
            round_seconds: 0.3,
            drum_seconds: 0.3,
            range: 30.0,
            shot_noise: 40.0,
            step_back: 0.7,
            stun_seconds: 0.35,
            hits_to_kneel: GROWTH[0].hits_to_kneel,
            streak_seconds: 5.0,
            kneel_seconds: 6.0,
            rise_seconds: 2.1,
            drops_per_hit: 7,
            swings: [
                SwingTuning { seconds: 0.46, lands: 0.16, stop: 0.07 },
                SwingTuning { seconds: 0.46, lands: 0.18, stop: 0.08 },
                SwingTuning { seconds: 0.72, lands: 0.30, stop: 0.15 },
            ],
            swing_chain: 0.1,
            swing_window: 0.3,
            swing_shake: 0.25,
            guard_arc_degrees: 75.0,
            guard_pace: 0.4,
            guard_seeks: 9.0,
            guard_turn: 14.0,
            parry_seconds: 0.35,
            swing_reach: 2.15,
            swing_seeks: 2.8,
            swing_lunge_to: 1.5,
            swing_lunge_speed: 3.0,
            swing_noise: 9.0,
            shove_seconds: 0.6,
            shove_back: 0.9,
            shove_rest: 8.0,
            shot_rest: 3.0,
        }
    }
}

/// Quantas criaturas menores vão atrás de quem joga ao mesmo tempo, somados os tipos.
pub const CLOTHS_TOGETHER: usize = 2;

/// Um tipo de criatura menor, de `world/cloths.rs`. Quem joga anda a 2,3 m/s: basta não parar.
#[derive(Clone, Copy)]
pub struct ClothTuning {
    /// A caixa em que um tiro acerta.
    pub body: Vec3,
    /// Atrás dele, e de volta para o lugar.
    pub speed: f32,
    pub drift: f32,
    pub turn: f32,
    /// Quanto dos sentidos do monstro elas têm.
    pub sight: f32,
    pub hearing: f32,
    /// Até onde seguem quem já viram, de onde sentem quem chega, e em quantos segundos esquecem.
    pub keeps: f32,
    pub touch: f32,
    pub forgets: f32,
    /// Até onde vão do lugar delas.
    pub leash: f32,
    /// A que distância a do corredor se mexe, e quanto uma leva para se levantar e para murchar.
    pub rises_at: f32,
    pub rise_seconds: f32,
    pub fall_seconds: f32,
    /// Tocada enquanto parecia um manequim, quanto leva até se mexer do lugar.
    pub wake_seconds: f32,
    /// Estendida no chão, de quanto em quanto tempo o pano se mexe, e por quanto.
    pub stirs_every: f32,
    pub stir_seconds: f32,
    /// O golpe: de onde começa, onde ela para, o aviso, quanto antes do fim a direção trava, até onde pega e de que lado.
    pub strikes_at: f32,
    pub stops_at: f32,
    pub warning: f32,
    pub lock: f32,
    pub reach: f32,
    pub side: f32,
    pub recover: f32,
    pub rest: f32,
    /// Em quartos de vida.
    pub damage: u8,
    /// Golpes do pé de cabra, ou tiros, até cair. E o cambaleio, do terceiro golpe ou de um tiro, e até ele ceder a outro.
    pub hits: usize,
    pub shots: usize,
    pub reel_seconds: f32,
    pub poise_seconds: f32,
    pub push: f32,
    /// Um som de pano a cada tantos metros.
    pub drag_every: f32,
    /// De até onde o que aponta começa a apontar.
    pub points_from: f32,
    /// Quanto leva para abrir uma porta destrancada, e a pressa da folha, em graus por segundo. Zero: não abre nenhuma.
    pub opens_in: f32,
    pub door_speed: f32,
}

/// Os números de cada tipo, na ordem de `ClothKind`. São propostas. Os do ato 2 só têm o que o roteiro já diz.
pub fn cloth_tunings() -> [ClothTuning; 4] {
    let glitch_man = ClothTuning::default();
    let process = ClothTuning { speed: 4.2, hits: 3, shots: 2, ..glitch_man };
    let great = ClothTuning { hits: 6, shots: 1, ..glitch_man };
    // Não bate: `warning` é quanto a seta leva para travar em quem ele vê, e `keeps`, até onde ele mantém quem já aponta.
    let small_daemon = ClothTuning {
        body: v3(0.6, 0.9, 0.6),
        speed: 3.0,
        drift: 1.2,
        hits: 1,
        shots: 1,
        warning: 1.5,
        points_from: 9.0,
        keeps: 12.0,
        leash: 40.0,
        opens_in: 0.0,
        ..glitch_man
    };
    [glitch_man, small_daemon, process, great]
}

/// O Glitch Man.
impl Default for ClothTuning {
    fn default() -> ClothTuning {
        ClothTuning {
            body: v3(0.7, 2.4, 0.6),
            speed: 1.6,
            drift: 0.7,
            turn: 4.0,
            sight: 0.5,
            hearing: 0.5,
            keeps: 7.0,
            touch: 1.7,
            forgets: 3.0,
            leash: 12.0,
            rises_at: 8.5,
            rise_seconds: 2.6,
            fall_seconds: 1.6,
            wake_seconds: 2.0,
            stirs_every: 9.0,
            stir_seconds: 2.5,
            strikes_at: 1.15,
            stops_at: 0.85,
            warning: 0.9,
            lock: 0.25,
            reach: 1.35,
            side: 50.0,
            recover: 0.75,
            rest: 0.9,
            damage: 1,
            hits: 9,
            shots: 3,
            reel_seconds: 0.6,
            poise_seconds: 4.0,
            push: 0.6,
            drag_every: 1.3,
            points_from: 0.0,
            opens_in: 1.8,
            door_speed: 45.0,
        }
    }
}

/// The life of the player and what gives it back.
#[derive(Clone, Copy)]
pub struct LifeTuning {
    /// In quarters: nothing on the screen counts them.
    pub full: u8,
    pub bandage_heal: u8,
    /// Quantos curativos se empilham numa vaga da mochila.
    pub bandage_stack: u8,
}

impl Default for LifeTuning {
    fn default() -> LifeTuning {
        LifeTuning {
            full: 4,
            bandage_heal: 2,
            bandage_stack: 3,
        }
    }
}

/// O golpe do monstro, do aviso à garra recolhida. Medido pelos robôs de `escape_tests.rs`.
#[derive(Clone, Copy)]
pub struct StrikeTuning {
    /// Daqui para perto, em perseguição e sem nada no meio, ele ergue a garra.
    pub start_distance: f32,
    /// Com quanta antecedência ele julga o passo de quem joga: para quem vem correndo na direção dele, ergue antes.
    pub foresight_seconds: f32,
    /// O mesmo, do lugar em que ele para diante de um esconderijo.
    pub hideout_distance: f32,
    pub warning_seconds: f32,
    /// O fim do aviso, em que a direção já não muda.
    pub lock_seconds: f32,
    /// O começo dele, em que ainda avança atrás de quem ia mais depressa do que `lunge_after`. Contra quem estava parado
    /// ele se planta: avançando, ninguém teria como recuar.
    pub lunge_seconds: f32,
    pub lunge_after: f32,
    /// Do meio dele até a ponta da garra, medido na pose do modelo.
    pub arm: f32,
    /// O passo à frente no fim do aviso, já com a direção travada: é o corpo que leva a garra até quem joga.
    pub step: f32,
    /// Atrás de quem corria, ele não freia para golpear.
    pub running_step: f32,
    /// Em graus, à frente de onde ele travou a direção.
    pub arc: f32,
    /// Em quartos da vida.
    pub damage: u8,
    /// Atingido, quem joga é empurrado e fica sem controle.
    pub helpless_seconds: f32,
    pub push_speed: f32,
    /// Parado depois de acertar.
    pub landed_seconds: f32,
    /// Desequilibrado, com a garra lá embaixo, depois de errar.
    pub missed_seconds: f32,
    /// De um acerto até poder avisar de novo.
    pub rest_seconds: f32,
    /// Sem levar outro dano, de ninguém.
    pub protection_seconds: f32,
    /// Quanto a garra que desceu fica à vista antes de ele mudar de postura.
    pub swing_seconds: f32,
    /// Do golpe que mata até o chão.
    pub fall_seconds: f32,
    /// Do golpe que mata até a noite acabar: o corpo já caiu, e ele se curva por cima.
    pub defeat_seconds: f32,
    /// Quando o corpo falha, de quanto em quanto ele trava, e por quanto tempo.
    pub stall_every: f32,
    pub stall_seconds: f32,
    /// Se a garra que errou desce outra vez, com a esquerda, quanto depois da primeira, e quanto antes disso ele deixa de
    /// se virar para quem joga. Os tempos são os da animação.
    pub double_claw: bool,
    pub second_claw: f32,
    pub second_lock: f32,
    /// Entre dois golpes de longe, seja qual for o próximo.
    pub between_seconds: f32,
    /// Quem fica isto parado num lance da escada leva o golpe ali mesmo.
    pub stairs_seconds: f32,
    pub charge: ChargeTuning,
    pub sweep: SweepTuning,
    pub shard: ShardTuning,
}

/// A investida: em linha reta, e a parede o para. Custa o mesmo que a garra.
#[derive(Clone, Copy)]
pub struct ChargeTuning {
    pub least: f32,
    pub most: f32,
    /// Em graus, quanto quem joga pode estar fora da frente dele.
    pub ahead: f32,
    pub warning_seconds: f32,
    pub lock_seconds: f32,
    pub speed: f32,
    /// De meio a meio dos dois corpos, o que já é bater.
    pub touch: f32,
    /// Sem parede nenhuma, para aqui.
    pub farthest: f32,
    pub dazed_seconds: f32,
    pub rest_seconds: f32,
}

/// A varredura, para quem está do lado ou atrás.
#[derive(Clone, Copy)]
pub struct SweepTuning {
    pub reach: f32,
    /// Em graus, a partir da frente dele.
    pub beside: f32,
    pub warning_seconds: f32,
    pub lock_seconds: f32,
    pub damage: u8,
    pub landed_seconds: f32,
    pub missed_seconds: f32,
}

/// A tira do manto, atirada em quem está à vista e não corre.
#[derive(Clone, Copy)]
pub struct ShardTuning {
    pub least: f32,
    /// Contra quem roda um móvel, com ele no meio; e a espera até a próxima.
    pub over_furniture: f32,
    pub circling_rest: f32,
    pub most: f32,
    /// Mais devagar do que isto, e há quanto tempo.
    pub slow_speed: f32,
    pub steady_seconds: f32,
    pub warning_seconds: f32,
    /// Em quanto tempo a fenda chega ao brilho inteiro.
    pub glow_seconds: f32,
    pub lock_seconds: f32,
    pub speed: f32,
    pub touch: f32,
    pub damage: u8,
    pub after_seconds: f32,
    pub rest_seconds: f32,
}

impl StrikeTuning {
    pub fn warning_of(&self, kind: BlowKind) -> f32 {
        match kind {
            BlowKind::Claw => self.warning_seconds,
            BlowKind::Charge => self.charge.warning_seconds,
            BlowKind::Sweep => self.sweep.warning_seconds,
            BlowKind::Shard => self.shard.warning_seconds,
        }
    }

    /// O fim do aviso, em que a direção já não muda.
    pub fn lock_of(&self, kind: BlowKind) -> f32 {
        match kind {
            BlowKind::Claw => self.lock_seconds,
            BlowKind::Charge => self.charge.lock_seconds,
            BlowKind::Sweep => self.sweep.lock_seconds,
            BlowKind::Shard => self.shard.lock_seconds,
        }
    }

    /// Quanto do aviso ele ainda avança: a direção trava antes do fim.
    pub fn lunge(&self) -> f32 {
        self.lunge_seconds.min(self.warning_seconds - self.lock_seconds)
    }

    pub fn step_of(&self, on_the_heels: bool) -> f32 {
        if on_the_heels { self.running_step } else { self.step }
    }

    /// Contra quem está parado, até onde o golpe chega, de onde ele travou a direção até o meio de um corpo deste raio.
    pub fn reach(&self, radius: f32) -> f32 {
        self.arm + self.step + radius
    }
}

impl Default for StrikeTuning {
    fn default() -> StrikeTuning {
        StrikeTuning {
            start_distance: 1.8,
            foresight_seconds: 0.5,
            hideout_distance: 1.0,
            warning_seconds: 0.6,
            lock_seconds: 0.2,
            lunge_seconds: 0.3,
            lunge_after: 1.0,
            arm: 1.23,
            step: 0.69,
            running_step: 0.95,
            arc: 60.0,
            damage: 2,
            helpless_seconds: 0.4,
            push_speed: 2.0,
            landed_seconds: 2.0,
            missed_seconds: 0.9,
            rest_seconds: 3.5,
            protection_seconds: 1.0,
            swing_seconds: 0.35,
            fall_seconds: 0.9,
            defeat_seconds: 2.9,
            stall_every: 3.5,
            stall_seconds: 0.4,
            double_claw: false,
            second_claw: 0.43,
            second_lock: 0.15,
            between_seconds: 3.0,
            stairs_seconds: 3.0,
            charge: ChargeTuning {
                least: 4.0,
                most: 7.0,
                ahead: 35.0,
                warning_seconds: 0.8,
                lock_seconds: 0.25,
                speed: 9.0,
                touch: 0.75,
                farthest: 14.0,
                dazed_seconds: 1.5,
                rest_seconds: 10.0,
            },
            sweep: SweepTuning {
                reach: 1.5,
                beside: 60.0,
                warning_seconds: 0.4,
                lock_seconds: 0.1,
                damage: 1,
                landed_seconds: 1.2,
                missed_seconds: 0.6,
            },
            shard: ShardTuning {
                least: 3.5,
                over_furniture: 1.5,
                circling_rest: 3.0,
                most: 12.0,
                slow_speed: 2.4,
                steady_seconds: 0.4,
                warning_seconds: 1.0,
                glow_seconds: 0.35,
                lock_seconds: 0.3,
                speed: 14.0,
                touch: 0.42,
                damage: 1,
                after_seconds: 0.6,
                rest_seconds: 8.0,
            },
        }
    }
}

/// What the sabotages teach him, and the hiss of the phone.
#[derive(Clone, Copy)]
pub struct StageTuning {
    /// Passing this near a hiding place he remembers, he goes and looks.
    pub revisit_radius: f32,
    /// This much farther before the next pass counts.
    pub rearm_margin: f32,
    /// De até aqui ele vai conferir o esconderijo a que quem joga voltou.
    pub worn_radius: f32,
    /// He forgets a hiding place this long after he last found somebody there.
    pub mark_seconds: f32,
    /// A second thing thrown within this long does not fool him.
    pub trick_window: f32,
    /// The phone starts to hiss at this distance, in a straight line, and is loudest at the other.
    pub static_begins: f32,
    pub static_full: f32,
}

impl Default for StageTuning {
    fn default() -> StageTuning {
        StageTuning {
            revisit_radius: 6.0,
            rearm_margin: 2.0,
            worn_radius: 15.0,
            mark_seconds: 180.0,
            trick_window: 60.0,
            static_begins: 15.0,
            static_full: 4.0,
        }
    }
}

/// Voltar de uma noite salva.
pub struct ReloadTuning {
    /// Closer than this to the player, he does not come back from a save where he was.
    pub distance: f32,
    /// Seconds after loading in which he cannot strike.
    pub grace: f32,
}

pub const RELOAD: ReloadTuning = ReloadTuning { distance: 15.0, grace: 5.0 };
