//! What the renderer is told to draw besides the floor itself.

use crate::prelude::*;

pub fn board_texts(o: &Office) -> String {
    let mut all = String::new();
    for b in o.boards() {
        all = format!("{all}{}|", b.text);
    }
    all
}

/// Everything that is there, wherever the camera is.
pub fn scene_of(o: &Office) -> Scene {
    let mut all = Scene::default();
    o.set_scene(&mut all);
    all
}

pub fn shows(o: &Office, mesh: usize) -> bool {
    scene_of(o).clusters().any(|(_, props)| props.iter().any(|p| p.mesh == mesh))
}

fn count_lights(o: &Office) -> usize {
    let mut all = Vec::new();
    o.scenery_lights(&mut all);
    all.len()
}

#[test]
fn scenery_the_keypad_turns_off_the_projectors_the_screen_and_its_light() {
    let mut o = joined_office(3, false);
    assert!(shows(&o, P_BIG_SCREEN) && shows(&o, P_LENS));
    let before = count_lights(&o);
    o.finish_job(Job::Screen);
    assert!(!shows(&o, P_BIG_SCREEN));
    assert!(!shows(&o, P_LENS) && !shows(&o, P_SWITCH_LAMP) && count_lights(&o) == before - 1);
}

/// Só duas telas do andar têm palavra: a do deploy, na TI, e a do servidor antigo.
#[test]
fn scenery_only_the_computer_and_the_old_server_can_be_read() {
    let mut o = joined_office(3, false);
    o.powered = false;
    let places = |o: &Office| o.boards().iter().map(|b| b.how.at).collect::<Vec<_>>();
    let near = |at: Vec3, stand: Stand| flat_distance(at, stand.at) < 0.8;
    assert!(matches!(places(&o)[..], [a, b] if near(a, TERMINAL) && near(b, OLD_SERVER)));
    assert!(o.boards()[0].text.is_empty() && o.boards()[1].text.contains("resposta"));
    o.finish_job(Job::Power);
    assert!(o.boards()[0].text.contains("fora do ar"));
    o.confirm_rollback();
    assert!(o.boards()[0].text.ends_with("\nno ar"));
}

#[test]
fn scenery_the_lights_of_the_tree_take_turns_and_the_first_string_begins() {
    assert!(is_first_string(0.0, TREE_SWAP) && is_first_string(TREE_SWAP * 0.9, TREE_SWAP));
    assert!(!is_first_string(TREE_SWAP * 1.1, TREE_SWAP) && is_first_string(TREE_SWAP * 2.1, TREE_SWAP));
}
