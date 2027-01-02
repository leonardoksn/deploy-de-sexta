//! O segundo lugar do jogo, do lado do Bevy: em qual a partida começa, e a troca do que está montado quando ela passa
//! de um para o outro.

use crate::andar::{Floor, Models};
use crate::estoque::Making;
use crate::interface::{Opening, game_font};
use crate::partida::Match;
use crate::personagens::Sculpted;
use crate::vitrine::{Boards, Showcase};
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Map, Plan};

/// `DEPLOY_ATO=treino`, ou a palavra `treino`, abre a sala de treino. `DEPLOY_ATO=2`, ou a palavra `mercado` ao abrir o programa, começa a partida já no mercado: só para testar, enquanto
/// o fim do primeiro ato não leva até ele.
pub fn first_map() -> Map {
    if std::env::var("DEPLOY_ATO").is_ok_and(|act| act == "2") { Map::Market } else { Map::Office }
}

/// O lugar em que se começa, já construído.
pub fn first_plan() -> Plan {
    if std::env::var("DEPLOY_ATO").is_ok_and(|act| act == "treino") {
        return Plan::training(game_font());
    }
    Plan::of(first_map(), game_font())
}

/// O que está montado na placa é de um lugar só. Se a partida passou para o outro, tudo sai, e o novo é feito na outra
/// linha de execução, como na abertura.
pub fn change_place(
    mut commands: Commands,
    now: Res<Match>,
    mut built: Local<Option<Map>>,
    floor: Single<Entity, With<Floor>>,
    mut models: ResMut<Models>,
    mut showcase: ResMut<Showcase>,
    mut boards: ResMut<Boards>,
    mut opening: ResMut<Opening>,
) {
    let place = now.office().map;
    let before = *built.get_or_insert(place);
    if before == place {
        return;
    }
    *built = Some(place);
    commands.entity(*floor).despawn_children();
    commands.remove_resource::<Sculpted>();
    models.0.clear();
    *showcase = Showcase::default();
    *boards = Boards::default();
    *opening = Opening::default();
    commands.insert_resource(Making::start(jogo::Plan::clone(&now.session.plan)))
}
