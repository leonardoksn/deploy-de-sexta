//! Com `DEPLOY_ANDAR=1`, cada foto conta o que há no mundo, o que dali se desenha e quanto custa o que não se vê.
//! Sem a variável, nada disto entra no programa.

use crate::andar::Floor;
use crate::camera::Eyes;
use crate::partida::Match;
use avian3d::prelude::{Collider, Physics, PhysicsTime};
use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::camera::visibility::{CubemapVisibleEntities, VisibilityRange, VisibleEntities, VisibleMeshEntities};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::mesh::{RenderMesh, RenderMeshBufferInfo, allocator::MeshAllocator};
use bevy::render::render_asset::RenderAssets;
use bevy::render::texture::GpuImage;
use nucleo::prelude as jogo;
use std::any::TypeId;

pub fn wanted() -> bool {
    std::env::var_os("DEPLOY_ANDAR").is_some()
}

/// Triângulos e bytes na placa.
#[derive(Clone, Copy, Default)]
struct Weight {
    corners: u64,
    triangles: u64,
    bytes: u64,
}

fn weigh(meshes: &RenderAssets<RenderMesh>) -> HashMap<AssetId<Mesh>, Weight> {
    let each = meshes.iter().map(|(id, mesh)| {
        let corners = mesh.vertex_count as u64;
        let own = corners * mesh.layout.0.layout().array_stride;
        let (points, index) = match &mesh.buffer_info {
            RenderMeshBufferInfo::Indexed { count, index_format } => {
                (*count as u64, *count as u64 * index_format.byte_size() as u64)
            }
            RenderMeshBufferInfo::NonIndexed => (corners, 0),
        };
        (id, Weight { corners, triangles: points / 3, bytes: own + index })
    });
    each.collect()
}

fn picture_bytes(images: &RenderAssets<GpuImage>) -> (usize, u64) {
    let bytes = images.iter().map(|(_, image)| {
        let made = &image.texture_descriptor;
        let (wide, high) = made.format.block_dimensions();
        let block = made.format.block_copy_size(None).unwrap_or(4) as u64;
        let mips = (0..made.mip_level_count).map(|mip| {
            let blocks = |side: u32, by: u32| (side >> mip).max(1).div_ceil(by) as u64;
            blocks(made.size.width, wide) * blocks(made.size.height, high) * block
        });
        mips.sum::<u64>() * made.size.depth_or_array_layers as u64 * made.sample_count as u64
    });
    (images.iter().count(), bytes.sum())
}

const MB: f64 = 1048576.0;

/// O que há no mundo inteiro, onde quer que se esteja.
pub fn tell_stock(world: &mut World, render: &World) {
    let weights = weigh(render.resource::<RenderAssets<RenderMesh>>());
    let sum = |ids: &mut dyn Iterator<Item = AssetId<Mesh>>| {
        ids.filter_map(|id| weights.get(&id)).fold(Weight::default(), |a, b| Weight {
            corners: a.corners + b.corners,
            triangles: a.triangles + b.triangles,
            bytes: a.bytes + b.bytes,
        })
    };
    let floor = world.query_filtered::<Entity, With<Floor>>().single(world).expect("há um andar");
    let mut parts = world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &ChildOf)>();
    let fixed: Vec<_> =
        parts.iter(world).filter(|(.., on)| on.parent() == floor).map(|(mesh, look, _)| (mesh.id(), look.id())).collect();
    let meshes: HashSet<_> = fixed.iter().map(|one| one.0).collect();
    let looks: HashSet<_> = fixed.iter().map(|one| one.1).collect();
    let own = sum(&mut meshes.iter().copied());
    let all = sum(&mut weights.keys().copied());
    let say = |name: &str, count: usize, w: Weight| {
        println!("{name}: {count} malhas, {} vértices, {} triângulos, {:.1} MB", w.corners, w.triangles, w.bytes as f64 / MB)
    };
    println!("entidades: {}", world.entities().count_spawned());
    println!("peças do andar: {}, materiais delas: {}", fixed.len(), looks.len());
    say("andar", meshes.len(), own);
    say("tudo na placa", weights.len(), all);
    let slabs = render.resource::<MeshAllocator>();
    println!("blocos de malha reservados na placa: {} com {:.1} MB", slabs.slab_count(), slabs.slabs_size() as f64 / MB);
    let kept: Vec<_> = world
        .resource::<Assets<Mesh>>()
        .iter()
        .filter(|(_, mesh)| mesh.asset_usage.contains(RenderAssetUsages::MAIN_WORLD))
        .collect();
    let twice = sum(&mut kept.iter().map(|(id, _)| *id));
    say("malhas guardadas também na RAM", kept.len(), twice);
    let on_floor = kept.iter().filter(|(id, _)| meshes.contains(id)).count();
    println!("dessas, do andar: {on_floor}");
    let images = world.resource::<Assets<Image>>();
    let held: usize = images.iter().filter_map(|(_, image)| image.data.as_ref().map(Vec::len)).sum();
    let (count, bytes) = picture_bytes(render.resource::<RenderAssets<GpuImage>>());
    println!("texturas: {count} na placa com {:.1} MB; bytes ainda na RAM: {:.1} MB", bytes as f64 / MB, held as f64 / MB);
    println!("materiais: {}", world.resource::<Assets<StandardMaterial>>().len());
    println!("colisores: {}", world.query::<&Collider>().iter(world).count());
}

/// O que se desenha de onde a câmera está.
pub fn tell_view(world: &mut World, render: &World) {
    let weights = weigh(render.resource::<RenderAssets<RenderMesh>>());
    let eyes = world.query_filtered::<(&VisibleEntities, &GlobalTransform), With<Eyes>>().single(world).expect("há uma câmera");
    let seen: HashSet<Entity> = eyes.0.get(TypeId::of::<Mesh3d>()).iter().copied().collect();
    let eye = eyes.1.translation();
    let mut meshes = world.query::<&Mesh3d>();
    let triangles = |world: &World, of: &mut dyn Iterator<Item = Entity>| -> u64 {
        of.filter_map(|one| weights.get(&meshes.query(world).get(one).ok()?.id())).map(|w| w.triangles).sum()
    };
    let mut triangles = triangles;
    let drawn = triangles(world, &mut seen.iter().copied());
    let (mut casting, mut faces, mut shadows, mut shadow_triangles) = (0, 0, 0, 0);
    let mut points = world.query::<(&PointLight, &InheritedVisibility, &ViewVisibility, &CubemapVisibleEntities)>();
    let mut spots = world.query::<(&SpotLight, &InheritedVisibility, &ViewVisibility, &VisibleMeshEntities)>();
    let mut lists: Vec<Vec<Entity>> = Vec::new();
    let mut lights = (0, 0);
    for (light, on, in_view, of) in points.iter(world).filter(|one| one.1.get()) {
        lights = (lights.0 + 1, lights.1 + in_view.get() as usize);
        let _ = on;
        if light.shadow_maps_enabled {
            casting += 1;
            faces += 6;
            lists.extend(of.iter().map(|face| face.entities.clone()))
        }
    }
    for (light, on, in_view, of) in spots.iter(world).filter(|one| one.1.get()) {
        lights = (lights.0 + 1, lights.1 + in_view.get() as usize);
        let _ = on;
        if light.shadow_maps_enabled {
            casting += 1;
            faces += 1;
            lists.push(of.entities.clone())
        }
    }
    for list in lists {
        shadows += list.len();
        shadow_triangles += triangles(world, &mut list.into_iter())
    }
    let mut all =
        world
            .query::<(&InheritedVisibility, Option<&VisibilityRange>, &GlobalTransform, Option<&bevy::camera::primitives::Aabb>)>(
            );
    let mut ids = world.query_filtered::<Entity, With<Mesh3d>>();
    let every: Vec<Entity> = ids.iter(world).collect();
    let (mut hidden, mut far) = (0, 0);
    for one in &every {
        let Ok((on, range, at, aabb)) = all.get(world, *one) else { continue };
        let middle = aabb.map_or(at.translation(), |aabb| at.transform_point(aabb.center.into()));
        if !on.get() {
            hidden += 1
        } else if range.is_some_and(|range| middle.distance(eye) >= range.end_margin.end) {
            far += 1
        }
    }
    let at = world.resource::<Match>().office().player.at;
    let room = jogo::zone_of(at).map_or("nenhuma", |zone| jogo::ZONES[zone].name);
    println!(
        "VISTA;{room};{};{};{drawn};{hidden};{far};{};{};{casting};{faces};{shadows};{shadow_triangles}",
        every.len(),
        seen.len(),
        every.len().saturating_sub(seen.len() + hidden + far),
        format_args!("{}/{}", lights.1, lights.0),
    );
}

/// Tira do desenho as peças do andar que ninguém vê, nem câmera nem sombra. Devolve o que tirou, para pôr de volta.
pub fn take_unseen(world: &mut World) -> Vec<(Entity, Mesh3d)> {
    let floor = world.query_filtered::<Entity, With<Floor>>().single(world).expect("há um andar");
    let mut parts = world.query::<(Entity, &Mesh3d, &ViewVisibility, &ChildOf)>();
    let unseen: Vec<_> = parts
        .iter(world)
        .filter(|(_, _, seen, on)| on.parent() == floor && !seen.get())
        .map(|(one, mesh, ..)| (one, mesh.clone()))
        .collect();
    for (one, _) in &unseen {
        world.entity_mut(*one).remove::<Mesh3d>();
    }
    unseen
}

pub fn put_back(world: &mut World, unseen: Vec<(Entity, Mesh3d)>) {
    for (one, mesh) in unseen {
        world.entity_mut(one).insert(mesh);
    }
}

pub fn stop_physics(world: &mut World, stop: bool) {
    let mut clock = world.resource_mut::<Time<Physics>>();
    if stop { clock.pause() } else { clock.unpause() }
}

/// Segundos de processador deste programa, somadas todas as linhas de execução.
pub fn own_seconds() -> f64 {
    let read = |path: std::path::PathBuf| std::fs::read_to_string(path.join("schedstat")).ok();
    let tasks = std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten();
    let each = tasks.filter_map(|task| read(task.path())?.split(' ').next()?.parse::<f64>().ok());
    each.sum::<f64>() / 1e9
}
