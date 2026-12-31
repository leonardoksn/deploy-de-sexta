//! The sounds of the Godot version, and how far each one carries.

use crate::prelude::*;

pub struct SoundSpec {
    pub file: &'static str,
    /// Distance at which it plays at its own volume, and where it can no longer be heard.
    pub unit: f32,
    pub reach: f32,
}

const fn spec(file: &'static str, unit: f32, reach: f32) -> SoundSpec {
    SoundSpec { file, unit, reach }
}

pub const S_STEP_PLAYER: usize = 0;
pub const S_STEP_MANAGER: usize = 3;
pub const S_DOOR_OPEN: usize = 6;
pub const S_DOOR_CLOSE: usize = 7;
pub const S_DOOR_LOCKED: usize = 8;
pub const S_LOCKER: usize = 9;
pub const S_DENIED: usize = 10;
pub const S_EXIT_OPEN: usize = 11;
pub const S_ELEVATOR: usize = 12;
pub const S_CRACKLE: usize = 13;
pub const S_LAMP_HUM: usize = 14;
pub const S_SERVER_HUM: usize = 15;
pub const S_AMBIENT: usize = 16;
pub const S_CHASE: usize = 17;
pub const S_HEARTBEAT: usize = 18;
/// The first of the `HURT_BREATHS`.
pub const S_HURT_BREATH: usize = 19;
pub const S_FLASHLIGHT: usize = 20;
pub const S_PICKUP: usize = 21;
pub const S_PHONE: usize = 22;
pub const S_VIBRATE: usize = 23;
pub const S_SPOTTED: usize = 24;
pub const S_CAUGHT: usize = 25;
pub const S_HELD: usize = 26;
pub const S_SWITCH: usize = 29;
pub const S_MEETING_OFF: usize = 30;
/// Three murmurs, from the shortest to the longest.
/// A garra do monstro: o manto que sobe e os dedos que estalam, no aviso; a garra que desce; e ela recolhida. Feitos por `rust/sounds/generate.py`.
pub const S_CLAW_UP: usize = 32;
pub const S_CLAW_DOWN: usize = 33;
pub const S_CLAW_BACK: usize = 34;
pub const S_VOICE: usize = 35;
pub const MURMURS: usize = 3;

// After the voices, second players of the same files, each with its own place.
pub const S_SERVER_EAST: usize = 38;
pub const S_VENDING: usize = 39;
pub const S_DENIED_NEAR: usize = 40;
pub const S_LAMP_HUM_2: usize = 41;
pub const S_LAMP_HUM_3: usize = 42;
pub const S_CRACKLE_2: usize = 43;
pub const S_CRACKLE_3: usize = 44;

// Only in the Rust version: `rust/sounds`.
pub const S_MUG: usize = 45;
pub const S_STAPLER: usize = 46;
pub const S_SHOT: usize = 47;
pub const S_SHOT_HIT: usize = 48;
pub const S_BODY_FALL: usize = 49;
pub const S_VICTORY: usize = 50;
/// A gaze que se rasga e a faixa que dá voltas, enquanto se enfaixa.
pub const S_GAUZE: usize = 51;
/// A fechadura que cedeu à chave.
pub const S_LOCK_DONE: usize = 52;

/// One mouth for the recorded lines: the recording changes with the line.
pub const S_SAID: usize = 58;

/// The hiss of the phone while he is near.
pub const S_STATIC: usize = 59;

/// A tampa de uma caixa de primeiros socorros.
pub const S_AID_OPEN: usize = 60;

/// O que as mãos fazem, em `acts.rs`: enquanto dura e no fim. Feitos por `tools/audios_acoes.py`.
pub const S_CARD_WORK: usize = 61;
pub const S_CARD_DONE: usize = 62;
pub const S_KEY_WORK: usize = 63;
pub const S_BAR_WORK: usize = 64;
pub const S_BAR_DONE: usize = 65;
pub const S_LEVER_WORK: usize = 66;
pub const S_LEVER_DONE: usize = 67;
pub const S_FUSE_WORK: usize = 68;
pub const S_FUSE_DONE: usize = 69;
pub const S_DRAWER_WORK: usize = 70;
pub const S_DRAWER_DONE: usize = 71;
pub const S_PRY_WORK: usize = 72;
pub const S_PRY_DONE: usize = 73;
pub const S_SEARCH_WORK: usize = 74;
pub const S_PRINT_WORK: usize = 75;
pub const S_PRINT_DONE: usize = 76;

/// As peças dos painéis em close, e o que se ouve ao acertar e ao errar.
pub const S_PANEL_KEY: usize = 77;
pub const S_PANEL_LEVER: usize = 78;
pub const S_PANEL_PLUG: usize = 79;
pub const S_PANEL_UNPLUG: usize = 80;
pub const S_PANEL_RIGHT: usize = 81;
pub const S_PANEL_WRONG: usize = 82;

/// As gavetas de aço e as portas de madeira do cenário. Feitos por `rust/sounds/generate.py`.
pub const S_DRAWER_OPEN: usize = 83;
pub const S_DRAWER_SHUT: usize = 84;
pub const S_CUPBOARD_OPEN: usize = 85;
pub const S_CUPBOARD_SHUT: usize = 86;

/// At the instant the player is hurt.
pub const S_HURT_GASP: usize = 53;
/// The breath of whoever is hurt, one after the other so that it does not repeat.
pub const HURT_BREATHS: [usize; 3] = [S_HURT_BREATH, 54, 55];

/// A rede e a energia que voltam, e os racks que perdem o giro quando a fenda do monstro se apaga.
pub const S_NETWORK_BACK: usize = 87;
pub const S_POWER_BACK: usize = 88;
pub const S_RACKS_FALL: usize = 89;
/// O manto vazio que chega ao chão.
pub const S_CLOAK_FALLS: usize = 90;

/// O grunhido do monstro, que sai estragado: os de quem ronda e os mais quebrados, veja `growl.rs`; e o guincho de quando ele
/// começa a perseguir.
pub const GROWLS: [usize; 5] = [91, 104, 105, 106, 107];
pub const BROKEN_GROWLS: [usize; 4] = [108, 27, 28, 93];
pub const S_SCREECH: usize = 92;

/// Os outros golpes do monstro, o aviso e o golpe de cada um; e ele se refazendo em outro lugar. Feitos por `rust/sounds/generate.py`.
pub const S_CHARGE_UP: usize = 94;
pub const S_CHARGE: usize = 95;
pub const S_CHARGE_WALL: usize = 96;
pub const S_SWEEP_UP: usize = 97;
pub const S_SWEEP: usize = 98;
pub const S_SHARD_UP: usize = 99;
pub const S_SHARD: usize = 100;
pub const S_SHARD_HIT: usize = 101;
pub const S_REFORM: usize = 102;
/// A tomada de ar de quando o fôlego acaba, uma vez só: a volta dele é em silêncio.
pub const S_OUT_OF_BREATH: usize = 103;
/// Das criaturas menores, discretos: o pano que arrasta, o que se ergue do chão, o braço que sobe e o golpe que levam.
pub const S_CLOTH_DRAG: usize = 109;
pub const S_CLOTH_RISE: usize = 110;
pub const S_CLOTH_ARM: usize = 111;
pub const S_CLOTH_HIT: usize = 112;
/// Ele arromba uma porta: cada pancada, e a folha que cai.
pub const S_DOOR_RAMMED: usize = 113;
pub const S_DOOR_FALLS: usize = 114;

/// A máquina velha: a força que entra, o disco que pega giro, a chamada, o reinício, o tranco com que ela recusa e o
/// disco girando. Feitos por `rust/sounds/generate.py`.
pub const S_MACHINE_POWER: usize = 115;
pub const S_MACHINE_SPIN: usize = 116;
pub const S_MACHINE_CALL: usize = 117;
pub const S_MACHINE_RESTART: usize = 118;
pub const S_MACHINE_THROW: usize = 119;
pub const S_MACHINE_RUN: usize = 120;
pub const S_MACHINE_COPY: usize = 121;
/// Só da segunda forma do monstro: os três cascos, no lugar dos passos, e o guincho mais grave.
pub const S_HOOF: usize = 122;
pub const S_SCREECH_LOW: usize = 125;
/// A tela de um Glitch Man que clareia: o aviso do golpe dele.
pub const S_SCREEN_RISES: usize = 126;
/// Só das portas de leitor: a trava elétrica que solta, e a folha de aço que abre e que fecha. Feitos por `rust/sounds/generate.py`.
pub const S_STRIKE: usize = 127;
pub const S_STEEL_OPEN: usize = 128;
pub const S_STEEL_SHUT: usize = 129;
/// As portas que se soltam depois da leitura: cada uma na sua voz, em rodízio, e outra para o que se sente na cabeça. O
/// mesmo som, pedido de novo, calaria a anterior.
pub const RELEASES: [usize; 3] = [130, 131, 132];
pub const S_RELEASE_INSIDE: usize = 133;
/// O interfone da recepção, uma vez, quando os ramais voltam. Ouve-se dos servidores.
pub const S_INTERCOM: usize = 134;

/// The players of the crackle, shared by all the lamps.
pub const CRACKLES: [usize; 3] = [S_CRACKLE, S_CRACKLE_2, S_CRACKLE_3];

/// The murmur of a line, by how long it is said.
pub fn murmur_of(seconds: f32) -> usize {
    let long = if seconds < 2.3 {
        0
    } else if seconds < 3.5 {
        1
    } else {
        2
    };
    S_VOICE + long
}

/// Without a reach, it plays inside the player's head.
pub const SOUNDS: [SoundSpec; 135] = [
    spec("step_player_1", 10.0, 60.0),
    spec("step_player_2", 10.0, 60.0),
    spec("step_player_3", 10.0, 60.0),
    spec("step_manager_1", 7.0, 32.0),
    spec("step_manager_2", 7.0, 32.0),
    spec("step_manager_3", 7.0, 32.0),
    spec("door_open", 5.0, 26.0),
    spec("door_close", 6.0, 28.0),
    spec("door_locked", 4.0, 14.0),
    spec("locker", 4.0, 16.0),
    spec("reader_denied", 5.0, 24.0),
    spec("exit_open", 8.0, 45.0),
    spec("elevator", 12.0, 60.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("server_hum", 5.0, 13.0),
    spec("ambient", 0.0, 0.0),
    spec("chase_loop", 0.0, 0.0),
    spec("heartbeat", 0.0, 0.0),
    spec("hurt_breath_1", 0.0, 0.0),
    spec("flashlight", 0.0, 0.0),
    spec("pickup", 0.0, 0.0),
    spec("phone_notify", 0.0, 0.0),
    spec("phone_vibrate", 0.0, 0.0),
    spec("sting_spotted", 0.0, 0.0),
    spec("sting_caught", 0.0, 0.0),
    spec("door_held", 7.0, 32.0),
    spec("glitch_7", 5.0, 28.0),
    spec("glitch_8", 5.0, 28.0),
    spec("switch_off", 5.0, 24.0),
    spec("meeting_off", 12.0, 55.0),
    spec("phone_call", 3.0, 12.0),
    spec("claw_up", 7.0, 32.0),
    spec("claw_down", 8.0, 36.0),
    spec("claw_back", 5.0, 24.0),
    spec("murmur_1a", 0.0, 0.0),
    spec("murmur_1b", 0.0, 0.0),
    spec("murmur_1c", 0.0, 0.0),
    spec("server_hum", 4.0, 10.0),
    spec("lamp_hum", 2.5, 11.0),
    spec("reader_denied", 4.0, 14.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("mug_break", 9.0, 40.0),
    spec("stapler_drop", 7.0, 34.0),
    spec("gun_shot", 0.0, 0.0),
    spec("gun_hit", 9.0, 40.0),
    spec("body_fall", 9.0, 40.0),
    spec("victory", 0.0, 0.0),
    spec("gauze", 3.0, 12.0),
    spec("lock_done", 4.0, 16.0),
    spec("hurt_gasp", 0.0, 0.0),
    spec("hurt_breath_2", 0.0, 0.0),
    spec("hurt_breath_3", 0.0, 0.0),
    // Os lugares da música que as salas de salvar tinham e da voz que o monstro tinha.
    spec("murmur_1a", 0.0, 0.0),
    spec("murmur_1a", 0.0, 0.0),
    // Until a line is said, the file of a murmur holds its place.
    spec("murmur_1a", 0.0, 0.0),
    spec("phone_static", 0.0, 0.0),
    spec("aid_open", 4.0, 14.0),
    spec("card_work", 3.0, 10.0),
    spec("card_done", 4.0, 16.0),
    spec("key_work", 3.0, 10.0),
    spec("bar_work", 3.0, 12.0),
    spec("bar_done", 5.0, 22.0),
    spec("lever_work", 4.0, 14.0),
    spec("lever_done", 6.0, 26.0),
    spec("fuse_work", 3.0, 10.0),
    spec("fuse_done", 6.0, 24.0),
    spec("drawer_work", 3.0, 12.0),
    spec("drawer_done", 4.0, 14.0),
    spec("pry_work", 5.0, 22.0),
    spec("pry_done", 7.0, 30.0),
    spec("search_work", 3.0, 10.0),
    spec("print_work", 4.0, 14.0),
    spec("print_done", 4.0, 14.0),
    spec("panel_key", 3.0, 12.0),
    spec("panel_lever", 4.0, 18.0),
    spec("panel_plug", 3.0, 12.0),
    spec("panel_unplug", 3.0, 12.0),
    spec("panel_right", 4.0, 18.0),
    spec("panel_wrong", 6.0, 30.0),
    spec("drawer_open", 3.0, 12.0),
    spec("drawer_shut", 3.0, 12.0),
    spec("cupboard_open", 3.0, 12.0),
    spec("cupboard_shut", 3.0, 12.0),
    spec("network_back", 9.0, 45.0),
    spec("power_back", 14.0, 70.0),
    spec("racks_fall", 12.0, 60.0),
    spec("cloak_falls", 5.0, 22.0),
    spec("glitch_1", 5.0, 28.0),
    spec("screech", 11.0, 48.0),
    spec("glitch_9", 5.0, 28.0),
    spec("charge_up", 9.0, 40.0),
    spec("charge", 9.0, 42.0),
    spec("charge_wall", 10.0, 45.0),
    spec("sweep_up", 7.0, 30.0),
    spec("sweep", 8.0, 34.0),
    spec("shard_up", 10.0, 42.0),
    spec("shard", 9.0, 40.0),
    spec("shard_hit", 7.0, 34.0),
    spec("reform", 9.0, 34.0),
    spec("out_of_breath", 0.0, 0.0),
    spec("glitch_2", 5.0, 28.0),
    spec("glitch_3", 5.0, 28.0),
    spec("glitch_4", 5.0, 28.0),
    spec("glitch_5", 5.0, 28.0),
    spec("glitch_6", 5.0, 28.0),
    spec("cloth_drag", 3.0, 14.0),
    spec("cloth_rise", 4.0, 20.0),
    spec("cloth_arm", 4.0, 18.0),
    spec("cloth_hit", 5.0, 24.0),
    spec("door_rammed", 12.0, 50.0),
    spec("door_falls", 12.0, 60.0),
    spec("machine_power", 7.0, 40.0),
    spec("machine_spin", 7.0, 26.0),
    spec("machine_call", 7.0, 50.0),
    spec("machine_restart", 7.0, 22.0),
    spec("machine_throw", 7.0, 40.0),
    spec("machine_run", 7.0, 16.0),
    spec("machine_copy", 7.0, 22.0),
    spec("hoof_1", 7.0, 32.0),
    spec("hoof_2", 7.0, 32.0),
    spec("hoof_3", 7.0, 32.0),
    spec("screech_low", 11.0, 48.0),
    spec("screen_rises", 5.0, 20.0),
    spec("door_strike", 5.0, 24.0),
    spec("steel_open", 6.0, 30.0),
    spec("steel_shut", 7.0, 34.0),
    spec("door_held", 20.0, 130.0),
    spec("door_held", 20.0, 130.0),
    spec("door_held", 20.0, 130.0),
    spec("door_held", 0.0, 0.0),
    spec("intercom_ring", 9.0, 48.0),
];

/// Which of the `CRACKLES` plays for the lamp at `at`, given the lamps that they still play for.
/// None when that lamp has not finished or when all of them are busy: nothing is cut halfway.
pub fn free_crackle(busy: [Option<Vec3>; 3], at: Vec3) -> Option<usize> {
    let mut free: Option<usize> = None;
    for i in 0..3 {
        if busy[i] == Some(at) {
            return None;
        }
        if busy[i].is_none() && free.is_none() {
            free = Some(CRACKLES[i]);
        }
    }
    free
}

/// The recordings, inside the program. Those taken from other places are in `assets/sounds_novos`
/// (made by `tools/audios_novos.py`, listed in `docs/audios.md`); the old file of each one is still
/// in `assets/sounds` or `rust/sounds`, and moving its name to that list brings it back.
pub fn sound_file(name: &str) -> Option<&'static [u8]> {
    macro_rules! sounds {
        ($($folder:literal: [$($name:literal),* $(,)?])*) => {
            match name {
                $($($name => Some(include_bytes!(concat!($folder, $name, ".wav")).as_slice()),)*)*
                _ => None,
            }
        };
    }
    sounds! {
        "../../../assets/sounds_novos/": [
            "ambient",
            "chase_loop",
            "door_close",
            "door_held",
            "door_locked",
            "door_open",
            "exit_open",
            "flashlight",
            "lamp_flicker",
            "lamp_hum",
            "locker",
            "meeting_off",
            "pickup",
            "server_hum",
            "step_manager_1",
            "step_manager_2",
            "step_manager_3",
            "step_player_1",
            "step_player_2",
            "step_player_3",
            "sting_caught",
            "sting_spotted",
            "switch_off",
            "body_fall",
            "gun_hit",
            "gun_shot",
            "mug_break",
            "stapler_drop",
            "victory",
            "hurt_gasp",
            "hurt_breath_1",
            "hurt_breath_2",
            "hurt_breath_3",
            "phone_static",
            "card_work",
            "card_done",
            "key_work",
            "lock_done",
            "bar_work",
            "bar_done",
            "lever_work",
            "lever_done",
            "fuse_work",
            "fuse_done",
            "drawer_work",
            "drawer_done",
            "pry_work",
            "pry_done",
            "search_work",
            "print_work",
            "print_done",        ]
        "../../../assets/sounds/": [
            "elevator",
            "heartbeat",
            "phone_call",
            "phone_notify",
            "phone_vibrate",
            "reader_denied",
        ]
        "../../sounds/": [
            "claw_up",
            "claw_down",
            "claw_back",
            "murmur_1a",
            "murmur_1b",
            "murmur_1c",
            "gauze",
            "aid_open",
            "panel_key",
            "panel_lever",
            "panel_plug",
            "panel_unplug",
            "panel_right",
            "panel_wrong",
            "drawer_open",
            "drawer_shut",
            "cupboard_open",
            "cupboard_shut",
            "machine_power",
            "machine_spin",
            "machine_call",
            "machine_restart",
            "machine_throw",
            "machine_run",
            "machine_copy",
            "door_strike",
            "steel_open",
            "steel_shut",
            "intercom_ring",
            "network_back",
            "power_back",
            "racks_fall",
            "cloak_falls",
            "glitch_1",
            "glitch_2",
            "glitch_3",
            "glitch_4",
            "glitch_5",
            "glitch_6",
            "glitch_7",
            "glitch_8",
            "glitch_9",
            "screech",
            "screech_low",
            "screen_rises",
            "hoof_1",
            "hoof_2",
            "hoof_3",
            "charge_up",
            "charge",
            "charge_wall",
            "sweep_up",
            "sweep",
            "shard_up",
            "shard",
            "shard_hit",
            "reform",
            "out_of_breath",
            "cloth_drag",
            "cloth_rise",
            "cloth_arm",
            "cloth_hit",
            "door_rammed",
            "door_falls",
        ]
    }
}
