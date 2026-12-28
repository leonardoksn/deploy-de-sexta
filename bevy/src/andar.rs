//! O que não sai do lugar: chão, paredes, vidros e móveis, tudo filho de uma entidade `Floor`.
//!
//! Um segundo andar é outra entidade destas, em outro lugar; nada aqui supõe que só exista uma.

use crate::estoque::{Chunk, Stock};
use crate::materiais::{Cut, Look, Paint};
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::camera::visibility::VisibilityRange;
use nucleo::prelude::{Reach, Shape};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
#[require(Transform, Visibility)]
pub struct Floor {
    pub id: usize,
}

/// Uma parte de um modelo já na placa.
#[derive(Clone)]
pub struct Piece {
    pub look: Look,
    pub mesh: Handle<Mesh>,
}

/// Os modelos do que se mexe.
#[derive(Resource, Default)]
pub struct Models(pub HashMap<Shape, Vec<Piece>>);

/// Põe uma parte de um modelo no mundo.
pub fn part_of(
    commands: &mut Commands,
    parent: Entity,
    piece: &Piece,
    glow: f32,
    paint: &mut Paint,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let look = if glow == 1.0 { piece.look } else { piece.look.times(glow) };
    let mut part = commands.spawn((Mesh3d(piece.mesh.clone()), MeshMaterial3d(paint.material(look, materials)), ChildOf(parent)));
    if !look.casts() {
        part.insert(NotShadowCaster);
    }
    part.id()
}

/// Até onde se desenha, do meio de cada vizinhança à câmera: os 30 m do plano e a meia vizinhança.
const SEEN: f32 = 36.0;

pub fn upload(parts: Vec<Cut>, meshes: &mut Assets<Mesh>) -> Vec<Piece> {
    parts.into_iter().map(|part| Piece { look: part.look, mesh: meshes.add(part.mesh) }).collect()
}

/// Monta um andar com o estoque pronto e devolve o que sobra dele para os outros.
pub fn raise(
    stock: &mut Stock,
    floor: Entity,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paint: &mut Paint,
    materials: &mut Assets<StandardMaterial>,
) {
    // Só para medir quanto o andar pesa.
    if crate::camera::is_off("andar") {
        stock.chunks.clear();
        stock.furniture.clear()
    }
    // A névoa fecha muito antes: o que está longe nem vai para a placa de vídeo.
    let near = VisibilityRange { use_aabb: true, ..VisibilityRange::abrupt(0.0, SEEN) };
    for Chunk { reach, parts } in std::mem::take(&mut stock.chunks) {
        for piece in upload(parts, meshes) {
            let part = part_of(commands, floor, &piece, 1.0, paint, materials);
            // Nada fica atrás do chão nem do teto para a sombra deles cair.
            if matches!(reach, Reach::Slab | Reach::Guide) {
                commands.entity(part).insert(NotShadowCaster);
            }
            // O chão e o teto custam pouco; as placas de saída guiam de longe.
            if !matches!(reach, Reach::Slab | Reach::Guide) {
                commands.entity(part).insert(near.clone());
            }
        }
    }
    for piece in upload(std::mem::take(&mut stock.furniture), meshes) {
        let part = part_of(commands, floor, &piece, 1.0, paint, materials);
        commands.entity(part).insert(near.clone());
    }
}
