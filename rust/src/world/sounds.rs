//! The sounds of the Godot version, and how far each one carries.

use crate::prelude::*;

pub struct SoundSpec {
    pub file: &'static str,
    /// Distance at which it plays at its own volume, and where it can no longer be heard.
    pub unit: f32,
    pub reach: f32,
    pub data: &'static [u8],
}

/// Where each recording is. Those taken from other places are in `assets/sounds_novos` (`novos`, made by
/// `tools/audios_novos.py`, listed in `docs/audios.md`); the old file of each one is still in `assets/sounds` (`godot`)
/// or `rust/sounds` (`jogo`), and changing the folder of its lines in the table brings it back.
macro_rules! folder {
    (novos) => {
        "../../../assets/sounds_novos/"
    };
    (godot) => {
        "../../../assets/sounds/"
    };
    (jogo) => {
        "../../sounds/"
    };
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn index_of(name: &str, names: &[&str]) -> usize {
    let mut i = 0;
    while !same(names[i], name) {
        i += 1;
    }
    i
}

macro_rules! constant {
    ($(#[$doc:meta])* []) => {};
    ($(#[$doc:meta])* [$id:ident]) => {
        $(#[$doc])*
        pub const $id: usize = index_of(stringify!($id), NAMES);
    };
}

/// From one line for each player, in order: `SOUNDS`, and the index of each line that has a name.
macro_rules! table {
    ($($(#[$doc:meta])* $($id:ident =)? $file:literal, $folder:ident, $unit:literal, $reach:literal;)*) => {
        /// The name of the constant of each line, empty in those without one.
        const NAMES: &[&str] = &[$(stringify!($($id)?)),*];

        $(constant!($(#[$doc])* [$($id)?]);)*

        /// Without a reach, it plays inside the player's head.
        pub const SOUNDS: [SoundSpec; NAMES.len()] = [$(SoundSpec {
            file: $file,
            unit: $unit,
            reach: $reach,
            data: include_bytes!(concat!(folder!($folder), $file, ".wav")),
        }),*];
    };
}

// The sounds. A new one is a line at the end: the file without `.wav`, its folder, `unit` and `reach`.
table! {
    S_STEP_PLAYER = "step_player_1", novos, 10.0, 60.0;
    "step_player_2", novos, 10.0, 60.0;
    "step_player_3", novos, 10.0, 60.0;
    S_STEP_MANAGER = "step_manager_1", novos, 7.0, 32.0;
    "step_manager_2", novos, 7.0, 32.0;
    "step_manager_3", novos, 7.0, 32.0;
    S_DOOR_OPEN = "door_open", novos, 5.0, 26.0;
    S_DOOR_CLOSE = "door_close", novos, 6.0, 28.0;
    S_DOOR_LOCKED = "door_locked", novos, 4.0, 14.0;
    S_LOCKER = "locker", novos, 4.0, 16.0;
    S_DENIED = "reader_denied", godot, 5.0, 24.0;
    S_EXIT_OPEN = "exit_open", novos, 8.0, 45.0;
    S_ELEVATOR = "elevator", godot, 12.0, 60.0;
    S_CRACKLE = "lamp_flicker", novos, 3.5, 18.0;
    S_LAMP_HUM = "lamp_hum", novos, 2.2, 9.0;
    S_SERVER_HUM = "server_hum", novos, 5.0, 13.0;
    S_AMBIENT = "ambient", novos, 0.0, 0.0;
    S_CHASE = "chase_loop", novos, 0.0, 0.0;
    S_HEARTBEAT = "heartbeat", godot, 0.0, 0.0;
    /// The first of the `HURT_BREATHS`.
    S_HURT_BREATH = "hurt_breath_1", novos, 0.0, 0.0;
    S_FLASHLIGHT = "flashlight", novos, 0.0, 0.0;
    S_PICKUP = "pickup", novos, 0.0, 0.0;
    S_PHONE = "phone_notify", godot, 0.0, 0.0;
    S_VIBRATE = "phone_vibrate", godot, 0.0, 0.0;
    S_SPOTTED = "sting_spotted", novos, 0.0, 0.0;
    S_CAUGHT = "sting_caught", novos, 0.0, 0.0;
    S_HELD = "door_held", novos, 7.0, 32.0;
    S_BROKEN_GROWL_2 = "glitch_7", jogo, 5.0, 28.0;
    S_BROKEN_GROWL_3 = "glitch_8", jogo, 5.0, 28.0;
    S_SWITCH = "switch_off", novos, 5.0, 24.0;
    S_MEETING_OFF = "meeting_off", novos, 12.0, 55.0;
    "phone_call", godot, 3.0, 12.0;
    /// A garra do monstro: o manto que sobe e os dedos que estalam, no aviso; a garra que desce; e ela recolhida. Feitos por `rust/sounds/generate.py`.
    S_CLAW_UP = "claw_up", jogo, 7.0, 32.0;
    S_CLAW_DOWN = "claw_down", jogo, 8.0, 36.0;
    S_CLAW_BACK = "claw_back", jogo, 5.0, 24.0;
    /// Three murmurs, from the shortest to the longest.
    S_VOICE = "murmur_1a", jogo, 0.0, 0.0;
    "murmur_1b", jogo, 0.0, 0.0;
    "murmur_1c", jogo, 0.0, 0.0;
    // After the voices, second players of the same files, each with its own place.
    S_SERVER_EAST = "server_hum", novos, 4.0, 10.0;
    S_VENDING = "lamp_hum", novos, 2.5, 11.0;
    S_DENIED_NEAR = "reader_denied", godot, 4.0, 14.0;
    S_LAMP_HUM_2 = "lamp_hum", novos, 2.2, 9.0;
    S_LAMP_HUM_3 = "lamp_hum", novos, 2.2, 9.0;
    S_CRACKLE_2 = "lamp_flicker", novos, 3.5, 18.0;
    S_CRACKLE_3 = "lamp_flicker", novos, 3.5, 18.0;
    // Only in the Rust version: `rust/sounds`.
    S_MUG = "mug_break", novos, 9.0, 40.0;
    S_STAPLER = "stapler_drop", novos, 7.0, 34.0;
    S_SHOT = "gun_shot", novos, 0.0, 0.0;
    S_SHOT_HIT = "gun_hit", novos, 9.0, 40.0;
    S_BODY_FALL = "body_fall", novos, 9.0, 40.0;
    S_VICTORY = "victory", novos, 0.0, 0.0;
    /// A gaze que se rasga e a faixa que dá voltas, enquanto se enfaixa.
    S_GAUZE = "gauze", jogo, 3.0, 12.0;
    /// A fechadura que cedeu à chave.
    S_LOCK_DONE = "lock_done", novos, 4.0, 16.0;
    /// At the instant the player is hurt.
    S_HURT_GASP = "hurt_gasp", novos, 0.0, 0.0;
    S_HURT_BREATH_2 = "hurt_breath_2", novos, 0.0, 0.0;
    S_HURT_BREATH_3 = "hurt_breath_3", novos, 0.0, 0.0;
    // Os lugares da música que as salas de salvar tinham e da voz que o monstro tinha.
    "murmur_1a", jogo, 0.0, 0.0;
    "murmur_1a", jogo, 0.0, 0.0;
    // Until a line is said, the file of a murmur holds its place.
    /// One mouth for the recorded lines: the recording changes with the line.
    S_SAID = "murmur_1a", jogo, 0.0, 0.0;
    /// The hiss of the phone while he is near.
    S_STATIC = "phone_static", novos, 0.0, 0.0;
    /// A tampa de uma caixa de primeiros socorros.
    S_AID_OPEN = "aid_open", jogo, 4.0, 14.0;
    /// O que as mãos fazem, em `acts.rs`: enquanto dura e no fim. Feitos por `tools/audios_acoes.py`.
    S_CARD_WORK = "card_work", novos, 3.0, 10.0;
    S_CARD_DONE = "card_done", novos, 4.0, 16.0;
    S_KEY_WORK = "key_work", novos, 3.0, 10.0;
    S_BAR_WORK = "bar_work", novos, 3.0, 12.0;
    S_BAR_DONE = "bar_done", novos, 5.0, 22.0;
    S_LEVER_WORK = "lever_work", novos, 4.0, 14.0;
    S_LEVER_DONE = "lever_done", novos, 6.0, 26.0;
    S_FUSE_WORK = "fuse_work", novos, 3.0, 10.0;
    S_FUSE_DONE = "fuse_done", novos, 6.0, 24.0;
    S_DRAWER_WORK = "drawer_work", novos, 3.0, 12.0;
    S_DRAWER_DONE = "drawer_done", novos, 4.0, 14.0;
    S_PRY_WORK = "pry_work", novos, 5.0, 22.0;
    S_PRY_DONE = "pry_done", novos, 7.0, 30.0;
    S_SEARCH_WORK = "search_work", novos, 3.0, 10.0;
    S_PRINT_WORK = "print_work", novos, 4.0, 14.0;
    S_PRINT_DONE = "print_done", novos, 4.0, 14.0;
    /// As peças dos painéis em close, e o que se ouve ao acertar e ao errar.
    S_PANEL_KEY = "panel_key", jogo, 3.0, 12.0;
    S_PANEL_LEVER = "panel_lever", jogo, 4.0, 18.0;
    S_PANEL_PLUG = "panel_plug", jogo, 3.0, 12.0;
    S_PANEL_UNPLUG = "panel_unplug", jogo, 3.0, 12.0;
    S_PANEL_RIGHT = "panel_right", jogo, 4.0, 18.0;
    S_PANEL_WRONG = "panel_wrong", jogo, 6.0, 30.0;
    /// As gavetas de aço e as portas de madeira do cenário. Feitos por `rust/sounds/generate.py`.
    S_DRAWER_OPEN = "drawer_open", jogo, 3.0, 12.0;
    S_DRAWER_SHUT = "drawer_shut", jogo, 3.0, 12.0;
    S_CUPBOARD_OPEN = "cupboard_open", jogo, 3.0, 12.0;
    S_CUPBOARD_SHUT = "cupboard_shut", jogo, 3.0, 12.0;
    /// A rede e a energia que voltam, e os racks que perdem o giro quando a fenda do monstro se apaga.
    S_NETWORK_BACK = "network_back", jogo, 9.0, 45.0;
    S_POWER_BACK = "power_back", jogo, 14.0, 70.0;
    S_RACKS_FALL = "racks_fall", jogo, 12.0, 60.0;
    /// O manto vazio que chega ao chão.
    S_CLOAK_FALLS = "cloak_falls", jogo, 5.0, 22.0;
    S_GROWL_1 = "glitch_1", jogo, 5.0, 28.0;
    S_SCREECH = "screech", jogo, 11.0, 48.0;
    S_BROKEN_GROWL_4 = "glitch_9", jogo, 5.0, 28.0;
    /// Os outros golpes do monstro, o aviso e o golpe de cada um; e ele se refazendo em outro lugar. Feitos por `rust/sounds/generate.py`.
    S_CHARGE_UP = "charge_up", jogo, 9.0, 40.0;
    S_CHARGE = "charge", jogo, 9.0, 42.0;
    S_CHARGE_WALL = "charge_wall", jogo, 10.0, 45.0;
    S_SWEEP_UP = "sweep_up", jogo, 7.0, 30.0;
    S_SWEEP = "sweep", jogo, 8.0, 34.0;
    S_SHARD_UP = "shard_up", jogo, 10.0, 42.0;
    S_SHARD = "shard", jogo, 9.0, 40.0;
    S_SHARD_HIT = "shard_hit", jogo, 7.0, 34.0;
    S_REFORM = "reform", jogo, 9.0, 34.0;
    /// A tomada de ar de quando o fôlego acaba, uma vez só: a volta dele é em silêncio.
    S_OUT_OF_BREATH = "out_of_breath", jogo, 0.0, 0.0;
    S_GROWL_2 = "glitch_2", jogo, 5.0, 28.0;
    S_GROWL_3 = "glitch_3", jogo, 5.0, 28.0;
    S_GROWL_4 = "glitch_4", jogo, 5.0, 28.0;
    S_GROWL_5 = "glitch_5", jogo, 5.0, 28.0;
    S_BROKEN_GROWL_1 = "glitch_6", jogo, 5.0, 28.0;
    /// Das criaturas menores, discretos: o pano que arrasta, o que se ergue do chão, o braço que sobe e o golpe que levam.
    S_CLOTH_DRAG = "cloth_drag", jogo, 3.0, 14.0;
    S_CLOTH_RISE = "cloth_rise", jogo, 4.0, 20.0;
    S_CLOTH_ARM = "cloth_arm", jogo, 4.0, 18.0;
    S_CLOTH_HIT = "cloth_hit", jogo, 5.0, 24.0;
    /// O pé de cabra: o ar que ele corta e a pancada do ferro.
    S_CROWBAR_SWING = "crowbar_swing", jogo, 0.0, 0.0;
    S_CROWBAR_HIT = "crowbar_hit", jogo, 9.0, 40.0;
    /// Um golpe aparado na barra.
    S_CROWBAR_BLOCK = "crowbar_block", jogo, 9.0, 40.0;
    /// Ele arromba uma porta: cada pancada, e a folha que cai.
    S_DOOR_RAMMED = "door_rammed", jogo, 12.0, 50.0;
    S_DOOR_FALLS = "door_falls", jogo, 12.0, 60.0;
    /// A máquina velha: a força que entra, o disco que pega giro, a chamada, o reinício, o tranco com que ela recusa e o
    /// disco girando. Feitos por `rust/sounds/generate.py`.
    S_MACHINE_POWER = "machine_power", jogo, 7.0, 40.0;
    S_MACHINE_SPIN = "machine_spin", jogo, 7.0, 26.0;
    S_MACHINE_CALL = "machine_call", jogo, 7.0, 50.0;
    S_MACHINE_RESTART = "machine_restart", jogo, 7.0, 22.0;
    S_MACHINE_THROW = "machine_throw", jogo, 7.0, 40.0;
    S_MACHINE_RUN = "machine_run", jogo, 7.0, 16.0;
    S_MACHINE_COPY = "machine_copy", jogo, 7.0, 22.0;
    /// Só da segunda forma do monstro: os três cascos, no lugar dos passos, e o guincho mais grave.
    S_HOOF = "hoof_1", jogo, 7.0, 32.0;
    "hoof_2", jogo, 7.0, 32.0;
    "hoof_3", jogo, 7.0, 32.0;
    S_SCREECH_LOW = "screech_low", jogo, 11.0, 48.0;
    /// A tela de um Glitch Man que clareia: o aviso do golpe dele.
    S_SCREEN_RISES = "screen_rises", jogo, 5.0, 20.0;
    /// Só das portas de leitor: a trava elétrica que solta, e a folha de aço que abre e que fecha. Feitos por `rust/sounds/generate.py`.
    S_STRIKE = "door_strike", jogo, 5.0, 24.0;
    S_STEEL_OPEN = "steel_open", jogo, 6.0, 30.0;
    S_STEEL_SHUT = "steel_shut", jogo, 7.0, 34.0;
    S_RELEASE_1 = "door_held", novos, 20.0, 130.0;
    S_RELEASE_2 = "door_held", novos, 20.0, 130.0;
    S_RELEASE_3 = "door_held", novos, 20.0, 130.0;
    S_RELEASE_INSIDE = "door_held", novos, 0.0, 0.0;
    /// O interfone da recepção, uma vez, quando os ramais voltam. Ouve-se dos servidores.
    S_INTERCOM = "intercom_ring", jogo, 9.0, 48.0;
}

pub const MURMURS: usize = 3;

/// The breath of whoever is hurt, one after the other so that it does not repeat.
pub const HURT_BREATHS: [usize; 3] = [S_HURT_BREATH, S_HURT_BREATH_2, S_HURT_BREATH_3];

/// O grunhido do monstro, que sai estragado: os de quem ronda e os mais quebrados, veja `growl.rs`.
pub const GROWLS: [usize; 5] = [S_GROWL_1, S_GROWL_2, S_GROWL_3, S_GROWL_4, S_GROWL_5];
pub const BROKEN_GROWLS: [usize; 4] = [S_BROKEN_GROWL_1, S_BROKEN_GROWL_2, S_BROKEN_GROWL_3, S_BROKEN_GROWL_4];

/// As portas que se soltam depois da leitura: cada uma na sua voz, em rodízio, e outra para o que se sente na cabeça. O
/// mesmo som, pedido de novo, calaria a anterior.
pub const RELEASES: [usize; 3] = [S_RELEASE_1, S_RELEASE_2, S_RELEASE_3];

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

/// The recording with this name, inside the program.
pub fn sound_file(name: &str) -> Option<&'static [u8]> {
    SOUNDS.iter().find(|spec| spec.file == name).map(|spec| spec.data)
}
