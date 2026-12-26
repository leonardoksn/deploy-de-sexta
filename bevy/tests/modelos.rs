//! Os arquivos de `modelos/`, abertos pelo próprio Bevy, sem placa de vídeo.

use bevy::animation::AnimationClip;
use bevy::app::App;
use bevy::asset::{AssetApp, AssetPlugin, AssetServer, Assets, Handle, LoadState};
use bevy::gltf::{Gltf, GltfMesh, GltfNode, GltfSkin};
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::{MinimalPlugins, PluginGroup, StandardMaterial, default};
use std::time::Instant;

fn open(who: &'static str) -> (App, Handle<Gltf>) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins.build()).add_plugins((
        AssetPlugin { file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/modelos").into(), ..default() },
        bevy::world_serialization::WorldSerializationPlugin,
        bevy::image::ImagePlugin::default(),
        bevy::mesh::MeshPlugin,
        bevy::animation::AnimationPlugin,
        bevy::gltf::GltfPlugin::default(),
    ));
    app.init_asset::<StandardMaterial>();
    app.finish();
    let file: Handle<Gltf> = app.world().resource::<AssetServer>().load(format!("{who}.glb"));
    let started = Instant::now();
    while !app.world().resource::<AssetServer>().is_loaded_with_dependencies(&file) {
        if let LoadState::Failed(why) = app.world().resource::<AssetServer>().load_state(&file) {
            panic!("{who}.glb: {why}")
        }
        assert!(started.elapsed().as_secs() < 60, "{who}.glb demorou demais");
        app.update();
        std::thread::sleep(std::time::Duration::from_millis(1))
    }
    (app, file)
}

/// Os movimentos têm os nomes e os tempos que `gente` espera, e há um osso para cada parte.
#[test]
fn everybody_has_a_skeleton_and_the_movements() {
    for (who, clips) in [
        ("daniel", &["parado", "andando", "correndo"][..]),
        ("michel", &["parado", "andando", "correndo"]),
        ("monstro", &["parado", "andando", "correndo", "agarrando"]),
    ] {
        let (app, file) = open(who);
        let gltf = app.world().resource::<Assets<Gltf>>().get(&file).unwrap();
        assert_eq!(gltf.named_animations.len(), clips.len(), "{who}");
        for clip in clips {
            let long = app.world().resource::<Assets<AnimationClip>>().get(&gltf.named_animations[*clip]).unwrap().duration();
            assert!((0.5..=4.1).contains(&long), "{who} {clip}: {long} s")
        }
        let skins = app.world().resource::<Assets<GltfSkin>>();
        assert_eq!(gltf.skins.len(), 1, "{who}");
        assert_eq!(skins.get(&gltf.skins[0]).unwrap().joints.len(), 52, "{who}");
        for bone in ["pelvis", "head", "hand_l", "hand_r", "foot_l", "foot_r"] {
            assert!(gltf.named_nodes.contains_key(bone), "{who} sem {bone}")
        }
        assert!(app.world().resource::<Assets<GltfNode>>().len() > 52)
    }
}

/// De pé na origem, do tamanho de gente, com números de verdade e pesos que somam um.
#[test]
fn the_meshes_are_whole() {
    for (who, tall) in [("daniel", 1.65..1.85), ("michel", 1.8..1.95), ("monstro", 2.0..2.25)] {
        let (app, file) = open(who);
        let gltf = app.world().resource::<Assets<Gltf>>().get(&file).unwrap();
        let meshes = app.world().resource::<Assets<Mesh>>();
        let (mut low, mut high, mut count) = (f32::INFINITY, f32::NEG_INFINITY, 0);
        for primitive in gltf.meshes.iter().flat_map(|m| &app.world().resource::<Assets<GltfMesh>>().get(m).unwrap().primitives) {
            let mesh = meshes.get(&primitive.mesh).unwrap();
            let numbers = |attribute| match mesh.attribute(attribute) {
                Some(VertexAttributeValues::Float32x3(all)) => all.clone(),
                other => panic!("{who}: {other:?}"),
            };
            let (at, normals) = (numbers(Mesh::ATTRIBUTE_POSITION), numbers(Mesh::ATTRIBUTE_NORMAL));
            count += at.len();
            for p in &at {
                assert!(p.iter().all(|c| c.is_finite()), "{who}");
                low = low.min(p[1]);
                high = high.max(p[1])
            }
            for n in &normals {
                let long = n.iter().map(|c| c * c).sum::<f32>();
                assert!((0.9..1.1).contains(&long), "{who}: normal {n:?}")
            }
            let Some(VertexAttributeValues::Float32x4(weights)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT) else {
                panic!("{who} sem pesos")
            };
            assert!(weights.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 0.01), "{who}")
        }
        assert!((-0.02..0.03).contains(&low), "{who}: o pé está a {low} m do chão");
        assert!(tall.contains(&high), "{who}: {high} m de altura");
        assert!(count < 100_000, "{who}: {count} vértices")
    }
}
