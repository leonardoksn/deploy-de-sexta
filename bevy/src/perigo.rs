//! O aviso no chão antes de cada golpe de um inimigo, e o clarão de onde o pé de cabra pegou. Só se mostra o que a
//! regra diz (`Office::threats` e `Arms::spark`).

use crate::materiais::vec;
use crate::partida::Match;
use crate::terceira::Chase;
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use nucleo::prelude as jogo;

/// Quanto o desenho fica acima do chão, e quanto o preenchimento fica acima da área.
const LIFT: f32 = 0.04;
const OVER: f32 = 0.01;
const SEGMENTS: usize = 24;
/// O clarão: o raio de um acerto comum, em metros.
const SPARK: f32 = 0.34;

/// O que é um leque (graus) ou uma faixa.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Flat {
    Fan(u32),
    Lane,
}

#[derive(Default)]
pub struct Drawn {
    meshes: HashMap<Flat, Handle<Mesh>>,
    materials: Option<[Handle<StandardMaterial>; 3]>,
    star: Option<Handle<Mesh>>,
}

#[derive(Component)]
pub struct Warning;

fn mesh(points: Vec<[f32; 3]>, indices: Vec<u32>) -> Mesh {
    let normals = vec![[0.0, 1.0, 0.0]; points.len()];
    let uvs = vec![[0.0, 0.0]; points.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

/// De raio 1, ou de 1 por 1, deitado, a partir da origem para -Z.
fn flat(shape: Flat) -> Mesh {
    match shape {
        Flat::Lane => mesh(vec![[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0], [0.5, 0.0, -1.0], [-0.5, 0.0, -1.0]], vec![0, 1, 2, 0, 2, 3]),
        Flat::Fan(degrees) => {
            let all = (degrees as f32).to_radians();
            let rim = (0..=SEGMENTS).map(|i| {
                let turn = all * (i as f32 / SEGMENTS as f32 - 0.5);
                [turn.sin(), 0.0, -turn.cos()]
            });
            let points = std::iter::once([0.0; 3]).chain(rim).collect();
            mesh(points, (1..=SEGMENTS as u32).flat_map(|i| [0, i + 1, i]).collect())
        }
    }
}

/// Uma estrela de quatro pontas, de raio 1, no plano XY.
fn star() -> Mesh {
    let points = (0..8).map(|i| {
        let turn = i as f32 * std::f32::consts::FRAC_PI_4;
        let far = if i % 2 == 0 { 1.0 } else { 0.18 };
        [turn.cos() * far, turn.sin() * far, 0.0]
    });
    let points = std::iter::once([0.0; 3]).chain(points).collect();
    mesh(points, (1..=8).flat_map(|i| [0, i, i % 8 + 1]).collect())
}

pub fn warn(
    mut commands: Commands,
    now: Res<Match>,
    chase: Res<Chase>,
    mut drawn: Local<Drawn>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    old: Query<Entity, With<Warning>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if !chase.active {
        return;
    }
    let mut paint = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        })
    };
    let [area, fill, spark] = drawn
        .materials
        .get_or_insert_with(|| {
            [
                paint(Color::linear_rgba(2.4, 0.04, 0.01, 0.45)),
                paint(Color::linear_rgba(4.0, 0.25, 0.02, 0.7)),
                paint(Color::srgb(1.0, 0.9, 0.65)),
            ]
        })
        .clone();
    let o = now.office();
    let mut put = |mesh: Handle<Mesh>, material: Handle<StandardMaterial>, at: Transform| {
        commands.spawn((Warning, Mesh3d(mesh), MeshMaterial3d(material), at, NotShadowCaster, NotShadowReceiver));
    };
    for threat in o.threats() {
        let (shape, wide) = match threat.shape {
            jogo::ThreatShape::Fan(degrees) => (Flat::Fan(degrees as u32), None),
            jogo::ThreatShape::Lane(wide) => (Flat::Lane, Some(wide)),
        };
        let handle = drawn.meshes.entry(shape).or_insert_with(|| meshes.add(flat(shape))).clone();
        let ground = jogo::rise_at(threat.at) + jogo::step_at(threat.at) + LIFT;
        let ahead = jogo::forward_of(threat.yaw);
        let at = Vec3::new(threat.at.x, ground, threat.at.z);
        let turned = Transform::from_translation(at).looking_to(Vec3::new(ahead.x, 0.0, ahead.z), Vec3::Y);
        let size = |part: f32| Vec3::new(wide.unwrap_or(threat.reach * part), 1.0, threat.reach * part);
        put(handle.clone(), area.clone(), turned.with_scale(size(1.0)));
        let grown = turned.with_translation(at + Vec3::Y * OVER).with_scale(size(threat.filled.max(0.05)));
        put(handle, fill.clone(), grown);
    }
    if let Some((at, left, weight)) = o.arms.spark() {
        let handle = drawn.star.get_or_insert_with(|| meshes.add(star())).clone();
        let toward = (chase.eye - vec(at)).normalize_or(Vec3::Z);
        let size = SPARK * weight * (0.4 + 0.6 * left);
        // Um palmo para o lado de quem olha, para o corpo dele não a esconder.
        let place = Transform::from_translation(vec(at) + toward * 0.45).looking_to(-toward, Vec3::Y);
        put(handle, spark, place.with_scale(Vec3::splat(size)));
    }
}
