//! The floor: its geometry, who walks on it and what happens there. Nothing here draws or plays.

mod acts;
mod aid;
mod arms;
mod cloth_body;
mod cloths;
#[cfg(test)]
mod cloths_tests;
#[cfg(test)]
mod arms_tests;
#[cfg(test)]
mod aid_tests;
mod answer;
#[cfg(test)]
mod acts_tests;
#[cfg(test)]
mod signals_tests;
#[cfg(test)]
mod aim_tests;
mod assist;
mod bake;
mod balloons;
mod boss;
#[cfg(test)]
mod boss_tests;
#[cfg(test)]
mod revide_tests;
#[cfg(test)]
mod block_tests;
mod bot;
mod breakers;
#[cfg(test)]
mod closed_tests;
mod collision;
#[cfg(test)]
mod collision_tests;
mod crescer;
mod daemons;
#[cfg(test)]
mod daemons_tests;
#[cfg(test)]
mod crescer_tests;
mod cupboards;
mod discs;
mod evidence;
#[cfg(test)]
mod evidence_tests;
mod notebook;
#[cfg(test)]
mod discs_tests;
mod machine;
mod descent;
#[cfg(test)]
mod descent_tests;
mod scenes;
#[cfg(test)]
mod scenes_tests;
#[cfg(test)]
mod machine_tests;
#[cfg(test)]
mod cupboards_tests;
mod upstairs;
mod villain;
mod encaixe;
#[cfg(test)]
mod encaixe_tests;
mod errands;
mod exam;
#[cfg(test)]
mod exam_tests;
#[cfg(test)]
mod escape_tests;
mod fixtures;
mod floor;
#[cfg(test)]
mod floor_tests;
mod forms;
mod furniture;
#[cfg(test)]
mod blows_tests;
#[cfg(test)]
mod strike_tests;
mod growl;
mod hunt;
mod habits;
#[cfg(test)]
mod habits_tests;
#[cfg(test)]
mod circling_tests;
mod hands;
mod handset;
#[cfg(test)]
mod handset_tests;
mod panel_hand;
#[cfg(test)]
mod panel_hand_tests;
mod paper_map;
mod papers;
#[cfg(test)]
mod paper_map_tests;
mod phone_pages;
#[cfg(test)]
mod phone_pages_tests;
mod salvar;
#[cfg(test)]
mod salvar_tests;
mod hiding;
#[cfg(test)]
mod hiding_tests;
mod interest;
#[cfg(test)]
mod interest_tests;
mod light;
mod locks;
#[cfg(test)]
mod locks_tests;
mod pry;
#[cfg(test)]
mod pry_tests;
#[cfg(test)]
mod light_tests;
mod look;
#[cfg(test)]
mod masking_tests;
mod marcos;
#[cfg(test)]
mod marcos_tests;
mod marks;
mod market;
mod market_build;
mod market_doors;
mod market_locks;
mod market_map;
mod market_marcos;
mod market_props;
mod market_quest;
mod market_robot;
#[cfg(test)]
mod market_quest_tests;
mod market_rooms;
mod market_round;
mod market_shapes;
#[cfg(test)]
mod market_tests;
mod mesh;
#[cfg(test)]
mod mesh_tests;
#[cfg(test)]
mod mission_tests;
mod monster;
#[cfg(test)]
mod monster_tests;
mod navigation;
#[cfg(test)]
mod noise_tests;
#[cfg(test)]
mod night_tests;
mod obstruction;
mod office;
#[cfg(test)]
mod office_tests;
#[cfg(test)]
mod orders_tests;
#[cfg(test)]
mod overlap_tests;
mod pack;
#[cfg(test)]
mod pack_tests;
mod pe_de_cabra;
mod pe_de_cabra_malha;
mod pieces;
mod plan;
#[cfg(test)]
mod plan_tests;
mod player;
mod puzzles;
mod reaching;
#[cfg(test)]
mod reaching_tests;
#[cfg(test)]
mod puzzles_tests;
#[cfg(test)]
mod reach_tests;
mod search;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod through_wall_tests;
mod reform;
#[cfg(test)]
mod reform_tests;
// Fora dos testes, só a versão no Bevy joga com ele.
mod revolver;
mod revolver_atlas;
mod revolver_atlas_malha;
mod revolver_malha;
mod robot;
#[cfg(test)]
mod robot_tests;
mod sabotagem;
#[cfg(test)]
mod sabotagem_tests;
mod scenery;
#[cfg(test)]
mod scenery_tests;
mod script;
mod snapshot;
#[cfg(test)]
mod snapshot_tests;
mod shard;
mod sounds;
mod speech;
mod stairs;
mod stuck;
mod susto;
#[cfg(test)]
mod susto_tests;
#[cfg(test)]
mod stuck_tests;
#[cfg(test)]
mod stairs_tests;
mod strike;
mod threat;
mod training;
#[cfg(test)]
mod training_tests;
#[cfg(test)]
mod speech_tests;
mod tricks;
#[cfg(test)]
mod tricks_tests;
mod passos_dele;
mod visitas;
mod vislumbre;
#[cfg(test)]
mod visitas_tests;
mod voices;
mod walls;
mod undoing;
mod way_out;

pub use acts::*;
pub use aid::*;
pub use answer::*;
pub use bake::*;
pub use balloons::*;
pub use bot::*;
pub use breakers::*;
pub use collision::*;
pub use villain::*;
pub use encaixe::*;
pub use errands::*;
pub use exam::*;
pub use fixtures::*;
pub use boss::*;
pub use susto::Scare;
pub use crescer::*;
pub use cupboards::*;
pub use discs::*;
pub use evidence::*;
pub use notebook::*;
pub use machine::*;
pub use descent::*;
pub use scenes::*;
pub use floor::*;
pub use forms::*;
pub use furniture::*;
pub use growl::*;
pub use hunt::*;
pub use habits::*;
pub use hands::*;
pub use handset::*;
pub use paper_map::*;
pub use papers::*;
pub use phone_pages::*;
pub use salvar::*;
pub use hiding::*;
// Só o desenho do Bevy usa.
#[allow(unused_imports)]
pub use arms::*;
pub use cloth_body::*;
pub use cloths::*;
pub use interest::*;
pub use light::*;
pub use locks::*;
pub use pry::*;
pub use look::*;
pub use marcos::*;
pub use market::*;
pub use market_rooms::*;
pub use market_locks::*;
pub use market_map::*;
pub use market_marcos::*;
pub use market_props::*;
pub use market_quest::*;
pub use market_robot::*;
pub use market_round::*;
pub use mesh::*;
pub use monster::*;
pub use navigation::*;
pub use obstruction::standing_place;
pub use office::*;
pub use pack::*;
pub use pieces::*;
pub use plan::*;
pub use player::*;
pub use panel_hand::*;
pub use puzzles::*;
pub use reaching::*;
#[cfg_attr(not(test), allow(unused_imports))]
pub use reform::*;
pub use revolver::*;
pub use revolver_atlas::*;
pub use robot::*;
pub use search::*;
pub use sabotagem::*;
pub use scenery::*;
pub use stairs::*;
pub use stuck::*;
pub use upstairs::*;
pub use script::*;
pub use shard::*;
pub use sounds::*;
pub use speech::*;
pub use strike::*;
pub use threat::*;
pub use training::*;
pub use tricks::*;
pub use passos_dele::*;
pub use visitas::*;
pub use vislumbre::*;
pub use voices::*;
pub use walls::*;
pub use undoing::*;
pub use way_out::*;

/// The tests share their helpers.
#[cfg(test)]
pub use {
    mesh_tests::*, mission_tests::*, noise_tests::*, office_tests::*, plan_tests::*, puzzles_tests::*, reach_tests::*, scenery_tests::*,
    speech_tests::*, strike_tests::*, tricks_tests::*,
};
