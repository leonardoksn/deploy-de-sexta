//! Textos, menus, celular e mochila sobre a imagem.
//!
//! O núcleo anota o que desenhar em pixels de uma tela de uns 240 de altura (`nucleo::gfx::screens`); aqui as
//! anotações viram malhas, uma para cada trecho seguido com a mesma figura, vistas por uma segunda câmera.

use crate::camera::{Eyes, Onto, View};
use crate::estoque::Making;
use crate::materiais::placed;
use crate::partida::Match;
use crate::personagens::Cast;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::camera::{CameraOutputMode, ClearColorConfig, RenderTarget};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{BlendState, Extent3d, TextureDimension, TextureFormat};
use bevy::sprite_render::AlphaMode2d;
use nucleo::prelude as jogo;
use nucleo::prelude::rl::{self, Cover, Mark, Rect as Area};
use nucleo::prelude::{Font, Frame, Screens};

/// Só a câmera da interface vê o que está aqui.
const LAYER: usize = 7;

pub fn game_font() -> Font {
    Font::parse(include_str!("../../assets/fonts/deploy_pixel.fnt"))
}

/// A fonte, para o que se escreve nas paredes.
#[derive(Resource)]
pub struct Letters {
    pub font: Font,
}

/// Qual figura cobre um trecho.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Sheet {
    /// Só a cor.
    Plain,
    Picture(u32),
}

/// Um trecho da interface, já em pixels da tela.
#[derive(Default)]
struct Run {
    at: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    color: Vec<[f32; 4]>,
}

impl Run {
    fn face(&mut self, corners: [Vec2; 4], uv: [f32; 4], color: [f32; 4]) {
        let [left, top, right, bottom] = uv;
        self.at.extend(corners.map(|c| [c.x, c.y, 0.0]));
        self.uv.extend([[left, top], [right, top], [right, bottom], [left, bottom]]);
        self.color.extend([color; 4])
    }

    fn mesh(self) -> Mesh {
        let faces = self.at.len() as u32 / 4;
        let indices = (0..faces).flat_map(|i| [0, 2, 1, 0, 3, 2].map(|k| i * 4 + k)).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color)
            .with_inserted_indices(Indices::U32(indices))
    }
}

/// As telas do jogo, com as anotações, que ficam na linha de execução principal.
pub struct Pages {
    screens: Screens,
    pieces: Vec<(Entity, Handle<Mesh>)>,
    looks: HashMap<Sheet, Figure>,
}

/// Uma figura na placa, e o tamanho em que as anotações contam os pixels dela.
struct Figure {
    look: Handle<ColorMaterial>,
    size: Vec2,
}

#[derive(Component)]
pub struct PageCamera;

/// As coisas da mochila aberta, em três dimensões: cada uma longe do andar, diante de uma câmera só dela.
#[derive(Component)]
pub struct Stand {
    slot: usize,
}

#[derive(Component)]
pub struct StandCamera {
    slot: usize,
}

const STAND_SIDE: u32 = 384;

fn stand_at(slot: usize) -> Vec3 {
    Vec3::new(slot as f32 * 20.0, -200.0, 0.0)
}

/// A cor como a tela a mostra, e o quanto ela cobre. O Bevy mistura as cores antes da curva da tela, e a
/// raylib, depois: sem esta conta, um escuro a 70% deixaria ver bem mais do que lá.
fn screen_color(c: rl::Color) -> [f32; 4] {
    let part = |level: u8| f32::from(level) / 255.0;
    let (r, g, b, a) = (part(c.r), part(c.g), part(c.b), part(c.a));
    let light = r * 0.3 + g * 0.59 + b * 0.11;
    let (over_dark, over_light) = (a.powf(2.2), 1.0 - (1.0 - a).powf(2.2));
    let color = Color::srgb(r, g, b).to_linear();
    [color.red, color.green, color.blue, over_light + (over_dark - over_light) * light]
}

/// Recorta uma anotação para caber em uma folha deste tamanho.
fn clipped(mut m: Mark, width: f32, height: f32) -> Option<Mark> {
    let (left, top) = (m.to.x.max(0.0), m.to.y.max(0.0));
    let (right, bottom) = ((m.to.x + m.to.width).min(width), (m.to.y + m.to.height).min(height));
    if right <= left || bottom <= top {
        return None;
    }
    let (across, down) = (m.from.width / m.to.width, m.from.height / m.to.height);
    m.from = Area {
        x: m.from.x + (left - m.to.x) * across,
        y: m.from.y + (top - m.to.y) * down,
        width: (right - left) * across,
        height: (bottom - top) * down,
    };
    m.to = Area { x: left, y: top, width: right - left, height: bottom - top };
    Some(m)
}

/// Junta as anotações em trechos, na ordem em que foram feitas.
fn runs(marks: &[Mark], size_of: impl Fn(u32) -> Vec2, place: impl Fn(f32, f32) -> Vec2, all: &mut Vec<(Sheet, Run)>) {
    for m in marks {
        let (sheet, uv) = match m.cover {
            Cover::Plain => (Sheet::Plain, [0.0; 4]),
            Cover::Picture(id) => {
                let size = size_of(id);
                // Altura negativa: na raylib, as figuras desenhadas pela placa ficam de cabeça para baixo.
                let (top, bottom) =
                    if m.from.height < 0.0 { (0.0, -m.from.height) } else { (m.from.y, m.from.y + m.from.height) };
                (Sheet::Picture(id), [m.from.x / size.x, top / size.y, (m.from.x + m.from.width) / size.x, bottom / size.y])
            }
        };
        if all.last().is_none_or(|(last, _)| *last != sheet) {
            all.push((sheet, Run::default()))
        }
        let Area { x, y, width, height } = m.to;
        let corners = [place(x, y), place(x + width, y), place(x + width, y + height), place(x, y + height)];
        let run = all.last_mut().expect("acabou de ser posto");
        run.1.face(corners, uv, screen_color(m.color))
    }
}

fn figure_of(texture: Option<Handle<Image>>, size: Vec2, materials: &mut Assets<ColorMaterial>) -> Figure {
    Figure { look: materials.add(ColorMaterial { alpha_mode: AlphaMode2d::Blend, texture, ..default() }), size }
}

impl Pages {
    /// As letras mudam de tamanho com a janela: as novas vão à placa, e as velhas saem dela.
    fn receive(&mut self, images: &mut Assets<Image>, materials: &mut Assets<ColorMaterial>) {
        let (made, gone) = rl::take_pictures();
        for id in gone {
            self.looks.remove(&Sheet::Picture(id));
        }
        for picture in made {
            let (width, height) = (picture.width as u32, (picture.pixels.len() / picture.width) as u32);
            let size = Extent3d { width, height, depth_or_array_layers: 1 };
            let data = picture.pixels.as_flattened().to_vec();
            let format = TextureFormat::Rgba8UnormSrgb;
            let mut image = Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD);
            if picture.coarse {
                image.sampler = bevy::image::ImageSampler::nearest()
            }
            let image = images.add(image);
            let figure = figure_of(Some(image), UVec2::new(width, height).as_vec2(), materials);
            self.looks.insert(Sheet::Picture(picture.id), figure);
        }
    }
}

pub fn raise(world: &mut World) {
    let screens = Screens::new(game_font()).expect("as figuras fazem parte do programa");
    let mut images = world.resource_mut::<Assets<Image>>();
    let stands = screens
        .things
        .map(|_| images.add(Image::new_target_texture(STAND_SIDE, STAND_SIDE, TextureFormat::Rgba8UnormSrgb, None)));
    let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
    let mut looks = HashMap::default();
    looks.insert(Sheet::Plain, figure_of(None, Vec2::ONE, &mut materials));
    for (thing, target) in screens.things.iter().zip(&stands) {
        let size = Vec2::splat(thing.texture.width as f32);
        looks.insert(Sheet::Picture(thing.texture.id), figure_of(Some(target.clone()), size, &mut materials));
    }
    world.insert_non_send(Pages { screens, pieces: Vec::new(), looks });
    let onto = world.resource::<Onto>().0.clone();
    let mut camera = world.spawn((
        PageCamera,
        Camera2d,
        Camera {
            order: 10,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            ..default()
        },
        Msaa::Off,
        RenderLayers::layer(LAYER),
    ));
    if let Some(target) = onto {
        camera.insert(RenderTarget::Image(target.into()));
    }
    for (slot, target) in stands.into_iter().enumerate() {
        world.spawn((Stand { slot }, Transform::from_translation(stand_at(slot)), Visibility::default()));
        world.spawn((
            StandCamera { slot },
            Camera3d::default(),
            Camera {
                order: -1 - slot as isize,
                is_active: false,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::Image(target.into()),
            Msaa::Off,
            bevy::core_pipeline::prepass::DepthPrepass,
            bevy::core_pipeline::prepass::DeferredPrepass,
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            bevy::core_pipeline::tonemapping::DebandDither::Disabled,
            bevy::camera::Exposure { ev100: crate::camera::PLAIN_EXPOSURE },
            Projection::Perspective(PerspectiveProjection {
                fov: 38_f32.to_radians(),
                near: 0.03,
                far: 5.0,
                aspect_ratio: 1.0,
                ..default()
            }),
        ));
        for (at, color, strong) in [
            (Vec3::new(0.5, 0.9, 0.8), Color::linear_rgb(1.0, 0.93, 0.83), 60.0),
            (Vec3::new(-0.8, 0.3, 0.4), Color::linear_rgb(0.58, 0.75, 1.0), 22.0),
        ] {
            let lamp = PointLight { color, intensity: strong, range: 4.0, ..default() };
            world.spawn((lamp, Transform::from_translation(stand_at(slot) + at)));
        }
    }
}

/// Se as placas de vídeo ainda estão preparando os programas de desenho. Escrito pelo mundo que desenha.
#[derive(Resource, Clone, Default)]
pub struct Preparing(pub std::sync::Arc<std::sync::atomic::AtomicUsize>);

/// Só na abertura: depois de tudo pronto uma vez, o que faltar aparece quando chegar.
#[derive(Resource, Default)]
pub struct Opening {
    quiet: u32,
    pub done: bool,
}

/// Quadros seguidos sem nada para preparar até o jogo aparecer.
const QUIET: u32 = 4;

pub fn watch_opening(mut opening: ResMut<Opening>, preparing: Res<Preparing>, making: Option<Res<Making>>, cast: Res<Cast>) {
    if opening.done {
        return;
    }
    let waits = making.is_some() || cast.is_waiting() || preparing.0.load(std::sync::atomic::Ordering::Relaxed) > 0;
    opening.quiet = if waits { 0 } else { opening.quiet + 1 };
    opening.done = opening.quiet > QUIET
}

pub fn draw(
    mut commands: Commands,
    now: Res<Match>,
    opening: Res<Opening>,
    making: Option<Res<Making>>,
    mut pages: NonSendMut<Pages>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    eyes: Single<&Projection, With<Eyes>>,
    // Os textos vão na janela inteira, qualquer que seja o tamanho em que o resto é desenhado.
    camera: Single<&Camera, With<PageCamera>>,
    view: Res<View>,
    print: Res<crate::print::Notice>,
) {
    let projection = *eyes;
    let (Some(size), Some(pixels)) = (camera.logical_target_size(), camera.physical_target_size()) else { return };
    if pixels.min_element() == 0 {
        return;
    }
    let pages = &mut *pages;
    let mut all = Vec::new();
    let frame = Frame::of(pixels.x as f32, pixels.y as f32);
    // Quem aponta o mouse para o celular sem janela, nas fotos, conta com este tamanho.
    rl::set_window_size(pixels.x as f32, pixels.y as f32);
    pages.screens.fit(frame);
    pages.receive(&mut images, &mut materials);
    // Os menus contam pixels de verdade; a câmera, os que o sistema aumenta.
    let shrink = size.x / pixels.x as f32;
    let on_screen = |x: f32, y: f32| {
        let at = Vec2::new(frame.left + x * frame.scale, frame.top + y * frame.scale) * shrink;
        Vec2::new(at.x - size.x * 0.5, size.y * 0.5 - at.y)
    };
    let looks = &pages.looks;
    let size_of = |id: u32| looks.get(&Sheet::Picture(id)).map_or(Vec2::ONE, |figure| figure.size);
    if opening.done {
        let s = &now.session;
        pages.screens.draw(s);
        // O celular está no mundo, e é posto pela forma da imagem em que o mundo é desenhado.
        if s.screen != jogo::Screen::Title
            && let Some((glass, width, height)) = jogo::phone_glass(&s.office, view.0)
        {
            let (wide, tall) = jogo::PHONE_SCREEN;
            // A figura da tela traz a borda do aparelho em volta dela.
            let edge = jogo::PHONE_BEZEL;
            let page = rl::take_page(pages.screens.phone.id);
            let shifted = |m: Mark| Mark { to: Area { x: m.to.x + edge, y: m.to.y + edge, ..m.to }, ..m };
            let page: Vec<Mark> =
                page.into_iter().filter_map(|m| clipped(shifted(m), wide + edge * 2.0, tall + edge * 2.0)).collect();
            let (glass, lens) = (placed(glass), projection.get_clip_from_view());
            let on_glass = |x: f32, y: f32| {
                let p = Vec3::new(((x - edge) / wide - 0.5) * width, (0.5 - (y - edge) / tall) * height, 0.0);
                let seen = lens.project_point3(glass.transform_point(p));
                Vec2::new(seen.x, seen.y) * size * 0.5
            };
            runs(&page, size_of, on_glass, &mut all)
        }
    } else {
        // O resto da barra é da placa de vídeo, que prepara os programas dela.
        pages.screens.loading(making.map_or(0.9, |making| making.part() * 0.9))
    }
    if print.left > 0.0 {
        pages.screens.print_notice(print.text)
    }
    runs(&rl::take_page(rl::SCREEN_PAGE), size_of, on_screen, &mut all);
    let count = all.len();
    for (i, (sheet, run)) in all.into_iter().enumerate() {
        let Some(look) = pages.looks.get(&sheet).map(|figure| figure.look.clone()) else { continue };
        let at = Transform::from_xyz(0.0, 0.0, i as f32 * 0.1);
        let bundle = (MeshMaterial2d(look), at, Visibility::Inherited);
        match pages.pieces.get(i) {
            Some((piece, mesh)) => {
                // Só falha se a malha tiver sido jogada fora, e aqui ela é guardada.
                let _ = meshes.insert(mesh, run.mesh());
                commands.entity(*piece).insert(bundle);
            }
            None => {
                let mesh = meshes.add(run.mesh());
                let piece = commands.spawn((Mesh2d(mesh.clone()), bundle, NoFrustumCulling, RenderLayers::layer(LAYER)));
                pages.pieces.push((piece.id(), mesh))
            }
        }
    }
    for (piece, _) in pages.pieces.iter().skip(count) {
        commands.entity(*piece).insert(Visibility::Hidden);
    }
}

/// Põe diante de cada câmera o que está em cada lugar da mochila.
#[allow(clippy::too_many_arguments)]
pub fn show_things(
    mut commands: Commands,
    now: Res<Match>,
    models: Res<crate::andar::Models>,
    mut paint: ResMut<crate::materiais::Paint>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut stands: Query<(Entity, &Stand, &mut Transform), Without<StandCamera>>,
    mut cameras: Query<(&StandCamera, &mut Camera, &mut Transform), Without<Stand>>,
    mut shown: Local<[Option<jogo::Thing>; jogo::PACK_SLOTS]>,
) {
    let o = now.office();
    let is_open = o.pack.is_open && now.session.screen == jogo::Screen::Playing;
    let thing_in = |slot: usize| o.pack.slots[slot].map(|carried| carried.thing);
    for (camera, mut eye, mut at) in &mut cameras {
        let thing = thing_in(camera.slot).filter(|_| is_open);
        if eye.is_active != thing.is_some() {
            eye.is_active = thing.is_some()
        }
        let Some(thing) = thing else { continue };
        // As mesmas distâncias de `paint_things` em `rust/src/gfx/renderer.rs`.
        let (middle, away) = match thing {
            jogo::Thing::Extinguisher => (0.25, 0.95),
            jogo::Thing::Stapler => (0.04, 0.36),
            jogo::Thing::Fuse => (0.05, 0.2),
            jogo::Thing::Key => (0.0, 0.27),
            jogo::Thing::Crowbar => (0.03, 0.9),
            jogo::Thing::Mug | jogo::Thing::Coffee => (0.06, 0.29),
        };
        let ahead = Vec3::new(0.0, -0.38, -0.925).normalize();
        *at = Transform::from_translation(stand_at(camera.slot) + Vec3::Y * middle - ahead * away).looking_to(ahead, Vec3::Y)
    }
    if !is_open {
        return;
    }
    for (stand, Stand { slot }, mut at) in &mut stands {
        let thing = thing_in(*slot);
        if shown[*slot] != thing {
            shown[*slot] = thing;
            commands.entity(stand).despawn_related::<Children>();
            for piece in thing.and_then(|thing| models.0.get(&jogo::Shape::Thing(thing as usize))).into_iter().flatten() {
                crate::andar::part_of(&mut commands, stand, piece, 1.0, &mut paint, &mut materials);
            }
        }
        // A chave é deitada: aparece em pé.
        let lean = if matches!(thing, Some(jogo::Thing::Key | jogo::Thing::Crowbar)) { 60.0_f32 } else { 0.0 };
        let turn = (o.elapsed * 50.0 + *slot as f32 * 70.0).to_radians();
        at.rotation = Quat::from_rotation_y(turn) * Quat::from_rotation_x(lean.to_radians())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(cover: Cover, x: f32, width: f32) -> Mark {
        let to = Area { x, y: 0.0, width, height: 10.0 };
        Mark { cover, from: Area { x: 0.0, y: 0.0, width: 10.0, height: 10.0 }, to, color: jogo::ink(1.0, 1.0, 1.0, 1.0) }
    }

    #[test]
    fn what_leaves_the_page_is_cut_with_its_picture() {
        let half = clipped(mark(Cover::Picture(1), -10.0, 20.0), 100.0, 100.0).expect("metade aparece");
        assert!(half.to.x == 0.0 && half.to.width == 10.0 && half.from.x == 5.0 && half.from.width == 5.0);
        assert!(clipped(mark(Cover::Picture(1), 120.0, 20.0), 100.0, 100.0).is_none())
    }

    #[test]
    fn what_follows_with_the_same_picture_shares_a_run() {
        let marks = [Cover::Picture(1), Cover::Picture(1), Cover::Plain, Cover::Picture(1)].map(|cover| mark(cover, 0.0, 10.0));
        let mut all = Vec::new();
        runs(&marks, |_| Vec2::splat(16.0), Vec2::new, &mut all);
        let sheets: Vec<Sheet> = all.iter().map(|(sheet, _)| *sheet).collect();
        assert_eq!(sheets, [Sheet::Picture(1), Sheet::Plain, Sheet::Picture(1)]);
        assert_eq!(all[0].1.at.len(), 8)
    }

    #[test]
    fn a_dark_veil_hides_as_much_as_in_the_other_game() {
        let [.., veil] = screen_color(jogo::ink(0.0, 0.0, 0.0, 0.72));
        // Meio cinza por baixo: a raylib mistura depois da curva da tela.
        let here = (0.5_f32.powf(2.2) * (1.0 - veil)).powf(1.0 / 2.2);
        assert!((here - 0.5 * 0.28).abs() < 0.01, "{here}")
    }
}
