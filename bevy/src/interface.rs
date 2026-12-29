//! Textos, menus, celular e mochila sobre a imagem.
//!
//! O núcleo anota o que desenhar em pixels de uma tela de uns 240 de altura (`nucleo::gfx::screens`); aqui as
//! anotações viram malhas, uma para cada trecho seguido com a mesma figura, vistas por uma segunda câmera.

use crate::camera::{Board, Onto, field_of_view};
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
#[derive(Default, Clone, PartialEq, Debug)]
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
    pieces: Vec<Piece>,
    looks: HashMap<Sheet, Figure>,
    /// As figuras que ninguém mais usa, com a textura ainda na placa: a próxima do mesmo tamanho fica com ela.
    spare: Vec<Figure>,
}

/// Figuras sem dono que se guardam. Passando disso, a mais velha sai da placa.
const SPARE: usize = 12;

/// Um trecho no mundo da interface, usado de novo a cada quadro.
struct Piece {
    entity: Entity,
    mesh: Handle<Mesh>,
    /// O que ele mostra; nada, se está escondido. Igual ao que se quer, não se mexe nele: malha nova vai à placa.
    shown: Option<(Sheet, Run)>,
    /// A aparência que ele tem na placa. Uma figura nova na textura de outra não a muda.
    look: Option<Handle<ColorMaterial>>,
}

/// Uma figura na placa, e o tamanho em que as anotações contam os pixels dela.
struct Figure {
    look: Handle<ColorMaterial>,
    image: Option<Handle<Image>>,
    size: Vec2,
    coarse: bool,
}

#[derive(Component)]
pub struct PageCamera;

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

fn figure_of(image: Option<Handle<Image>>, size: Vec2, coarse: bool, materials: &mut Assets<ColorMaterial>) -> Figure {
    let texture = image.clone();
    let look = materials.add(ColorMaterial { alpha_mode: AlphaMode2d::Blend, texture, ..default() });
    Figure { look, image, size, coarse }
}

impl Pages {
    /// As letras mudam de tamanho com a janela: as novas vão à placa, e as velhas saem dela.
    ///
    /// Uma aparência nova só é desenhada no quadro seguinte ao da chegada, e nesse meio tempo o trecho dela some.
    /// Por isso a figura que vem no lugar de outra do mesmo tamanho (o item girado, a tela do celular com outro
    /// botão aceso) fica com a textura e a aparência da que saiu, e só os pontos mudam.
    ///
    /// Devolve quantas texturas novas foram à placa.
    fn receive(&mut self, images: &mut Assets<Image>, materials: &mut Assets<ColorMaterial>) -> usize {
        let (made, gone) = rl::take_pictures();
        let mut fresh = 0;
        for id in gone {
            self.spare.extend(self.looks.remove(&Sheet::Picture(id)))
        }
        for picture in made {
            let (width, height) = (picture.width as u32, (picture.pixels.len() / picture.width) as u32);
            let whole = UVec2::new(width, height).as_vec2();
            let data = picture.pixels.as_flattened().to_vec();
            let fits = |spare: &Figure| spare.size == whole && spare.coarse == picture.coarse;
            if let Some(i) = self.spare.iter().position(fits)
                && let Some(mut image) = self.spare[i].image.as_ref().and_then(|image| images.get_mut(image))
            {
                image.data = Some(data);
                self.looks.insert(Sheet::Picture(picture.id), self.spare.remove(i));
                continue;
            }
            let size = Extent3d { width, height, depth_or_array_layers: 1 };
            let format = TextureFormat::Rgba8UnormSrgb;
            let mut image = Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD);
            if picture.coarse {
                image.sampler = bevy::image::ImageSampler::nearest()
            }
            let image = images.add(image);
            self.looks.insert(Sheet::Picture(picture.id), figure_of(Some(image), whole, picture.coarse, materials));
            fresh += 1
        }
        let over = self.spare.len().saturating_sub(SPARE);
        self.spare.drain(..over);
        fresh
    }

    /// O que as telas mandam desenhar neste quadro, e só depois as figuras que elas pintaram: a pintada agora tem
    /// de estar na placa agora. Recebida no quadro seguinte, o trecho dela ficava um quadro sem aparecer a cada
    /// giro do item e a cada botão aceso no celular. Devolve quantas texturas novas foram à placa.
    fn note(&mut self, draw: impl FnOnce(&Screens), images: &mut Assets<Image>, materials: &mut Assets<ColorMaterial>) -> usize {
        draw(&self.screens);
        self.receive(images, materials)
    }
}

/// A lente por onde o celular é visto: a da janela inteira. A do andar não serve, porque os planos das salas a fecham em
/// quem joga, e o aparelho cresceria com ela até sair do quadro.
fn hand_lens(frame: Frame, pixels: Vec2) -> Mat4 {
    use bevy::camera::CameraProjection;
    let (fov, aspect_ratio) = (field_of_view(frame, pixels.y), pixels.x / pixels.y);
    PerspectiveProjection { fov, aspect_ratio, near: 0.04, far: 60.0, ..default() }.get_clip_from_view()
}

/// Onde um ponto da tela do celular cai na janela, contado do meio dela. `glass` é o vidro visto dos olhos, com
/// `width` por `height`, e `size` é o tamanho da janela.
fn on_glass(glass: Transform, lens: Mat4, (width, height): (f32, f32), size: Vec2, (x, y): (f32, f32)) -> Vec2 {
    let (wide, tall) = jogo::PHONE_SCREEN;
    let p = Vec3::new((x / wide - 0.5) * width, (0.5 - y / tall) * height, 0.0);
    let seen = lens.project_point3(glass.transform_point(p));
    Vec2::new(seen.x, seen.y) * size * 0.5
}

/// Põe os trechos no mundo, um na frente do outro, e esconde os que sobraram do quadro anterior. Devolve quantos
/// ficaram sem aparecer por a figura deles não estar na placa: nenhum, se as figuras foram recebidas antes.
fn lay(
    all: Vec<(Sheet, Run)>,
    looks: &HashMap<Sheet, Figure>,
    pieces: &mut Vec<Piece>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
) -> usize {
    let (count, mut late) = (all.len(), 0);
    for (i, (sheet, run)) in all.into_iter().enumerate() {
        let Some(look) = looks.get(&sheet).map(|figure| figure.look.clone()) else {
            // A figura ainda não chegou: o que estava aqui também já não vale.
            late += 1;
            if let Some(piece) = pieces.get_mut(i) {
                hide(piece, commands)
            } else {
                let mesh = meshes.add(Run::default().mesh());
                let entity = commands.spawn((Visibility::Hidden, RenderLayers::layer(LAYER))).id();
                pieces.push(Piece { entity, mesh, shown: None, look: None })
            }
            continue;
        };
        let at = Transform::from_xyz(0.0, 0.0, i as f32 * 0.1);
        let Some(piece) = pieces.get_mut(i) else {
            let mesh = meshes.add(run.clone().mesh());
            let bundle = (Mesh2d(mesh.clone()), MeshMaterial2d(look.clone()), at, Visibility::Inherited, NoFrustumCulling);
            let entity = commands.spawn((bundle, RenderLayers::layer(LAYER))).id();
            pieces.push(Piece { entity, mesh, shown: Some((sheet, run)), look: Some(look) });
            continue;
        };
        let was = piece.shown.replace((sheet, run));
        if was == piece.shown {
            continue;
        }
        let run = piece.shown.as_ref().map(|(_, run)| run.clone()).unwrap_or_default();
        if was.as_ref().is_none_or(|(_, before)| *before != run) {
            // Só falha se a malha tiver sido jogada fora, e aqui ela é guardada.
            let _ = meshes.insert(&piece.mesh, run.mesh());
        }
        // Outra figura na mesma textura tem a mesma aparência: não há o que trocar na placa.
        if was.is_none() || piece.look.as_ref() != Some(&look) {
            let bundle = (Mesh2d(piece.mesh.clone()), MeshMaterial2d(look.clone()), at, NoFrustumCulling, Visibility::Inherited);
            commands.entity(piece.entity).insert(bundle);
            piece.look = Some(look)
        }
    }
    for piece in pieces.iter_mut().skip(count) {
        hide(piece, commands)
    }
    late
}

fn hide(piece: &mut Piece, commands: &mut Commands) {
    if piece.shown.take().is_some() {
        commands.entity(piece.entity).insert(Visibility::Hidden);
    }
}

pub fn raise(world: &mut World) {
    let screens = Screens::new(game_font()).expect("as figuras fazem parte do programa");
    let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
    let mut looks = HashMap::default();
    looks.insert(Sheet::Plain, figure_of(None, Vec2::ONE, false, &mut materials));
    world.insert_non_send(Pages { screens, pieces: Vec::new(), looks, spare: Vec::new() });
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
    // Os textos vão na janela inteira, qualquer que seja o tamanho em que o resto é desenhado.
    camera: Single<&Camera, With<PageCamera>>,
    mut board: ResMut<Board>,
    print: Res<crate::print::Notice>,
) {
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
    if board.0 != frame {
        board.0 = frame
    }
    // Os menus contam pixels de verdade; a câmera, os que o sistema aumenta.
    let shrink = size.x / pixels.x as f32;
    let on_screen = |x: f32, y: f32| {
        let at = Vec2::new(frame.left + x * frame.scale, frame.top + y * frame.scale) * shrink;
        Vec2::new(at.x - size.x * 0.5, size.y * 0.5 - at.y)
    };
    let told = |screens: &Screens| {
        if opening.done {
            screens.draw(&now.session)
        } else {
            // O resto da barra é da placa de vídeo, que prepara os programas dela.
            screens.loading(making.map_or(0.9, |making| making.part() * 0.9))
        }
        if print.left > 0.0 {
            screens.print_notice(print.text)
        }
    };
    pages.note(told, &mut images, &mut materials);
    let looks = &pages.looks;
    let size_of = |id: u32| looks.get(&Sheet::Picture(id)).map_or(Vec2::ONE, |figure| figure.size);
    if opening.done {
        let s = &now.session;
        // O celular está no mundo, mas é posto pela forma da janela: é por ela que o mouse conta os botões.
        if s.screen != jogo::Screen::Title
            && let Some((glass, width, height)) = jogo::phone_glass(&s.office, frame)
        {
            // A figura da tela traz a borda do aparelho em volta dela.
            let edge = jogo::PHONE_BEZEL;
            let (wide, tall) = jogo::PHONE_SCREEN;
            let page = rl::take_page(pages.screens.phone.id);
            let shifted = |m: Mark| Mark { to: Area { x: m.to.x + edge, y: m.to.y + edge, ..m.to }, ..m };
            let page: Vec<Mark> =
                page.into_iter().filter_map(|m| clipped(shifted(m), wide + edge * 2.0, tall + edge * 2.0)).collect();
            let (glass, lens) = (placed(glass), hand_lens(frame, pixels.as_vec2()));
            let on_glass = |x: f32, y: f32| on_glass(glass, lens, (width, height), size, (x - edge, y - edge));
            runs(&page, size_of, on_glass, &mut all)
        }
    }
    runs(&rl::take_page(rl::SCREEN_PAGE), size_of, on_screen, &mut all);
    lay(all, &pages.looks, &mut pages.pieces, &mut commands, &mut meshes);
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

    /// Uma janela com as telas de verdade e sem placa de vídeo.
    struct Desk {
        app: App,
        pages: Pages,
        session: jogo::Session,
        /// Trechos que ficaram um quadro sem a figura deles, e texturas novas que foram à placa.
        late: usize,
        fresh: usize,
    }

    impl Desk {
        fn new() -> Desk {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()));
            app.init_asset::<Mesh>().init_asset::<Image>().init_asset::<ColorMaterial>();
            let mut looks = HashMap::default();
            looks.insert(Sheet::Plain, figure_of(None, Vec2::ONE, false, &mut app.world_mut().resource_mut()));
            let plan = jogo::Plan::build(game_font());
            let mut session = jogo::Session::new(&plan, 1);
            session.with_villain = false;
            session.start_attempt();
            session.hud = jogo::Hud::default();
            let mut screens = Screens::new(game_font()).expect("as figuras fazem parte do programa");
            screens.fit(Frame::of(1280.0, 720.0));
            Desk { app, pages: Pages { screens, pieces: Vec::new(), looks, spare: Vec::new() }, session, late: 0, fresh: 0 }
        }

        /// Um quadro. Devolve quantos trechos mudaram, depois de conferir que na tela está o que se mandou
        /// desenhar agora, trecho por trecho, e mais nada.
        fn frame(&mut self, name: &str) -> usize {
            let world = self.app.world_mut();
            let mut state = bevy::ecs::system::SystemState::<(ResMut<Assets<Image>>, ResMut<Assets<ColorMaterial>>)>::new(world);
            let (mut images, mut materials) = state.get_mut(world).expect("os dois existem");
            // Pela mesma ordem do jogo: é ela que diz se a figura chega a tempo.
            let session = &self.session;
            self.fresh += self.pages.note(|screens| screens.draw(session), &mut images, &mut materials);
            let mut wanted = Vec::new();
            for page in [self.pages.screens.phone.id, rl::SCREEN_PAGE] {
                let looks = &self.pages.looks;
                let size_of = |id: u32| looks.get(&Sheet::Picture(id)).map_or(Vec2::ONE, |figure| figure.size);
                runs(&rl::take_page(page), size_of, Vec2::new, &mut wanted)
            }
            let before: Vec<Option<(Sheet, Run)>> = self.pages.pieces.iter().map(|piece| piece.shown.clone()).collect();
            let mut state = bevy::ecs::system::SystemState::<(Commands, ResMut<Assets<Mesh>>)>::new(world);
            let (mut commands, mut meshes) = state.get_mut(world).expect("as malhas existem");
            self.late += lay(wanted.clone(), &self.pages.looks, &mut self.pages.pieces, &mut commands, &mut meshes);
            state.apply(world);
            let mut seen: Vec<(f32, Entity)> = world
                .query::<(Entity, &Transform, &Visibility, &Mesh2d)>()
                .iter(world)
                .filter(|(_, _, visibility, _)| **visibility != Visibility::Hidden)
                .map(|(entity, at, ..)| (at.translation.z, entity))
                .collect();
            seen.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(seen.len(), wanted.len(), "{name}: sobrou ou faltou um trecho");
            for ((_, entity), (sheet, run)) in seen.into_iter().zip(&wanted) {
                let one = world.entity(entity);
                let look = &one.get::<MeshMaterial2d<ColorMaterial>>().expect("todo trecho tem aparência").0;
                assert!(*look == self.pages.looks[sheet].look, "{name}: figura trocada");
                let mesh = world.resource::<Assets<Mesh>>().get(&one.get::<Mesh2d>().expect("e malha").0).expect("guardada");
                let there = |of| format!("{:?}", mesh.attribute(of));
                let fresh = run.clone().mesh();
                for of in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_COLOR] {
                    assert!(there(of) == format!("{:?}", fresh.attribute(of)), "{name}: ficou o que havia antes")
                }
            }
            let after = self.pages.pieces.iter().map(|piece| piece.shown.as_ref());
            after.enumerate().filter(|(i, shown)| before.get(*i).and_then(|was| was.as_ref()) != *shown).count()
        }

        fn check(&mut self, name: &str, change: impl FnOnce(&mut jogo::Session)) {
            change(&mut self.session);
            assert!(self.frame(name) > 0, "{name}: nada mudou na tela");
            assert_eq!(self.frame(name), 0, "{name}: parada, a tela foi refeita")
        }
    }

    /// O contorno do que se vê do celular na janela, em pixels contados do meio dela, com a câmera do andar nesta lente.
    fn phone_seen(window: UVec2, fov: f32, change: fn(&mut jogo::Office)) -> Rect {
        let mut desk = Desk::new();
        desk.session.office.player.handset = jogo::Handset::held(1.0);
        change(&mut desk.session.office);
        // Só as figuras do celular: o véu e o resto da tela não passam pela lente.
        let mut app = desk.app;
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo { physical_size: window, scale_factor: 1.0 });
        app.world_mut().spawn((PageCamera, camera));
        app.world_mut().spawn((crate::camera::Eyes, Projection::Perspective(PerspectiveProjection { fov, ..default() })));
        app.insert_resource(Match::new(desk.session))
            .insert_resource(Opening { quiet: 0, done: true })
            .init_resource::<Board>()
            .init_resource::<crate::print::Notice>()
            .insert_non_send(desk.pages)
            .add_systems(Update, draw);
        app.update();
        let pages = app.world().non_send::<Pages>();
        let runs = pages.pieces.iter().filter_map(|piece| piece.shown.as_ref());
        // O aparelho vem primeiro: são os trechos até o véu, que começa no canto da janela.
        let corner = window.as_vec2() * 0.5;
        let points = runs
            .take_while(|(_, run)| run.at.iter().all(|p| p[0].abs() < corner.x - 0.5 || p[1].abs() < corner.y - 0.5))
            .flat_map(|(_, run)| run.at.iter().map(|p| Vec2::new(p[0], p[1])));
        points.fold(Rect::EMPTY, |all, p| all.union_point(p))
    }

    /// O defeito que o dono viu na sala dos servidores: o plano da sala fecha a lente do andar, e o celular crescia junto
    /// até sobrar meia tela dele, cortada.
    #[test]
    fn the_phone_is_whole_whatever_the_lens_of_the_room_and_the_posture() {
        let postures: [fn(&mut jogo::Office); 3] = [|_| {}, |o| o.player.crouching = true, |o| o.player.bob = 1.3];
        for window in [UVec2::new(1280, 720), UVec2::new(1920, 1080), UVec2::new(1024, 768), UVec2::new(2560, 1080)] {
            let half = window.as_vec2() * 0.5;
            for change in postures {
                let open = phone_seen(window, 1.25, change);
                assert!(open.width() > 50.0 && open.height() > open.width(), "{window}: {open:?}");
                assert!(open.min.cmpge(-half).all() && open.max.cmple(half).all(), "{window}: {open:?}");
                for fov in [0.3, 0.7, 1.0, 2.0] {
                    let seen = phone_seen(window, fov, change);
                    assert!(seen.min.distance(open.min) < 0.5 && seen.max.distance(open.max) < 0.5, "{window} {fov}: {seen:?}")
                }
            }
        }
    }

    #[test]
    fn nothing_old_stays_on_the_screen_and_nothing_still_is_made_again() {
        let say = |text: &str| jogo::Cue::Notice(text.to_string());
        let speak =
            |text: &str| jogo::Cue::Line { who: jogo::Speaker::Player, text: text.to_string(), seconds: 5.0, subtitle: true };
        let mut desk = Desk::new();
        desk.check("aviso", |s| s.hud.take(&say("Porta trancada à chave"), 5.0));
        desk.check("outro aviso, mais curto", |s| s.hud.take(&say("Pronto"), 5.0));
        desk.check("legenda por cima do aviso", |s| s.hud.take(&speak("Isso não vai subir sozinho."), 5.0));
        desk.check("outra legenda", |s| s.hud.take(&speak("Sexta."), 5.0));
        desk.check("sem legenda nem aviso", |s| s.hud = jogo::Hud::default());
        desk.check("celular", |s| s.office.player.handset = jogo::Handset::held(1.0));
        let page = jogo::PhonePage::Messages;
        desk.check("outra tela do celular", |s| s.office.player.handset = jogo::Handset { page, ..jogo::Handset::held(1.0) });
        desk.check("celular guardado", |s| s.office.player.handset = jogo::Handset::default());
        desk.check("inventário", |s| s.office.pack.is_open = true);
        desk.check("exame", |s| s.office.pack.exam = Some(jogo::Exam::of(jogo::Kept::Paper(jogo::Clue::Email), false)));
        desk.check("exame de outra coisa", |s| {
            s.office.pack.exam = Some(jogo::Exam::of(jogo::Kept::Pocket(jogo::Find::Card), false))
        });
        desk.check("de volta ao inventário", |s| s.office.pack.exam = None);
        desk.check("inventário fechado", |s| s.office.pack = jogo::Pack::default());
        desk.check("painel", |s| {
            s.office.panel = Some(jogo::Panel::Job(jogo::Job::Power));
            s.office.hand.raise = 1.0
        });
        desk.check("outro painel", |s| s.office.panel = Some(jogo::Panel::Job(jogo::Job::Mail)));
        desk.check("painel fechado", |s| s.office.close_panel());
        desk.check("pausa", |s| s.screen = jogo::Screen::Paused);
        desk.check("de volta ao jogo", |s| s.screen = jogo::Screen::Playing)
    }

    /// Um passo das regras com o que o mouse fez, e um quadro.
    fn step(desk: &mut Desk, name: &str, input: jogo::Input) {
        desk.session.advance(jogo::TICK, input);
        desk.session.office.cues.clear();
        desk.frame(name);
    }

    /// O que o dono viu piscar: a figura do item a cada degrau do giro e a cada passo de aproximar, e a tela do
    /// celular a cada botão que o cursor acende. Nenhum quadro pode ficar sem a figura dele, e girar não manda
    /// textura nova à placa: os pontos mudam na que já está lá.
    #[test]
    fn no_frame_goes_without_its_picture_while_the_mouse_turns_zooms_and_hovers() {
        let mut desk = Desk::new();
        let s = &mut desk.session;
        s.office.without_villain();
        s.office.pockets.take(jogo::Find::StorageKey);
        s.office.stow(jogo::Carried { thing: jogo::Thing::Crowbar });
        for clue in [jogo::Clue::Email, jogo::Clue::Card] {
            s.office.puzzles.read_clue(clue)
        }
        s.office.pack.is_open = true;
        desk.frame("inventário");
        // O cursor pelas vagas e pelos botões do inventário.
        for i in 0..60 {
            let (x, y) = (6.0 + 5.2 * i as f32, 24.0 + 2.4 * i as f32);
            step(&mut desk, "cursor no inventário", jogo::Input { pointer_x: x, pointer_y: y, pointer_moved: true, ..default() })
        }
        desk.session.office.examine(jogo::Kept::Pocket(jogo::Find::StorageKey), false);
        desk.frame("exame");
        let (late, fresh) = (desk.late, desk.fresh);
        // Arrastando: um degrau novo a quase todo quadro, por mais de uma volta e inclinando.
        let held = jogo::Input { pointer_x: 160.0, pointer_y: 90.0, drag: true, ..default() };
        step(&mut desk, "começo do arrasto", jogo::Input { click: true, pointer_moved: true, ..held });
        let mut poses = std::collections::BTreeSet::new();
        for i in 0..90 {
            let by = if i < 70 { (9.0, 0.0) } else { (4.0, -7.0) };
            step(&mut desk, "giro com o mouse", jogo::Input { pointer_by: by, ..held });
            poses.extend(desk.session.office.exam().map(|exam| (exam.yaw, exam.pitch)))
        }
        assert!(poses.len() > 80, "o item devia ter passado por muitos lados: {}", poses.len());
        step(&mut desk, "solta", jogo::Input::default());
        // A roda, os botões e as teclas de aproximar e de virar.
        for i in 0..24 {
            let wheel = if i % 12 < 6 { 1 } else { -1 };
            step(&mut desk, "roda do mouse", jogo::Input { wheel, flip: i % 5 == 0, spin: (1, 0), ..default() })
        }
        assert_eq!(desk.late - late, 0, "quadros em que o item ficou sem a figura dele");
        assert_eq!(desk.fresh - fresh, 0, "girar e aproximar não mandam textura nova à placa");
        // Um papel, que tem verso: o mesmo.
        desk.session.office.examine(jogo::Kept::Paper(jogo::Clue::Card), false);
        for i in 0..40 {
            step(&mut desk, "papel girando", jogo::Input { spin: (1, 0), flip: i == 20, ..default() })
        }
        assert_eq!(desk.late, 0, "quadros sem a figura no inventário e no exame");
        desk.session.office.pack = jogo::Pack::default();
        // O celular: o cursor de canto a canto em cada tela, e a escolha pelo teclado.
        let frame = Frame::of(1280.0, 720.0);
        let corner = jogo::phone_corner_in_block(frame.middle());
        for page in [jogo::PhonePage::Home, jogo::PhonePage::Objectives, jogo::PhonePage::Messages, jogo::PhonePage::Lamp] {
            desk.session.office.player.handset = jogo::Handset { page, ..jogo::Handset::held(1.0) };
            desk.frame("celular");
            let fresh = desk.fresh;
            for i in 0..120 {
                let part = (i % 60) as f32 / 59.0;
                let (wide, tall) = jogo::PHONE_SCREEN;
                let x = corner.0 + wide * if i < 60 { part } else { 1.0 - part };
                let at = jogo::Input { pointer_x: x, pointer_y: corner.1 + tall * part, pointer_moved: true, ..default() };
                step(&mut desk, "cursor no celular", jogo::Input { margin: frame.middle(), side: i32::from(i % 17 == 0), ..at })
            }
            assert_eq!(desk.late, 0, "{page:?}: quadros em que a tela do celular sumiu");
            // Na primeira tela vão à placa as poucas figuras que o aparelho guarda e a luva do cursor. Daí em
            // diante, cada figura nova entra na textura de uma que saiu.
            let limit = if page == jogo::PhonePage::Home { 4 } else { 0 };
            assert!(desk.fresh - fresh <= limit, "{page:?}: {} texturas novas com o cursor andando", desk.fresh - fresh);
        }
        desk.session.office.player.handset = jogo::Handset::default();
        // A planta de papel, de ala em ala, e os painéis.
        desk.session.office.player.paper.is_open = true;
        for wing in 0..6 {
            let plan = jogo::Controls { wing_pressed: wing % 2 == 0, here_pressed: wing % 2 == 1, ..default() };
            step(&mut desk, "planta de papel", jogo::Input { controls: plan, ..default() });
            step(&mut desk, "planta de papel", jogo::Input::default())
        }
        desk.session.office.close_plan();
        for job in [jogo::Job::Power, jogo::Job::Mail, jogo::Job::Power] {
            desk.session.office.panel = Some(jogo::Panel::Job(job));
            desk.session.office.hand.raise = 1.0;
            for i in 0..40 {
                let (x, y) = (20.0 + 7.0 * i as f32, 40.0 + 4.0 * i as f32);
                let at = jogo::Input { pointer_x: x, pointer_y: y, pointer_moved: true, ..default() };
                step(&mut desk, "painel", jogo::Input { click: i % 9 == 0, drag: i % 9 < 3, digit: Some((i % 10) as u8), ..at })
            }
            desk.session.office.close_panel();
            desk.frame("painel fechado");
        }
        assert_eq!(desk.late, 0, "quadros sem a figura na planta e nos painéis")
    }

    /// O defeito do botão no canto: no retrô a imagem do andar tem 240 linhas, e a janela de 1080 conta 270. O
    /// aparelho posto pela imagem do andar ficava maior do que o mouse esperava, e os botões de baixo e da
    /// direita, fora de onde se clica. Posto pela janela, cada canto de cada botão cai onde o mouse o procura.
    #[test]
    fn the_phone_is_drawn_where_the_mouse_looks_for_its_buttons() {
        let plan = jogo::Plan::build(game_font());
        let mut session = jogo::Session::new(&plan, 1);
        session.start_attempt();
        let o = &mut session.office;
        o.player.handset = jogo::Handset::held(1.0);
        for window in
            [UVec2::new(1280, 720), UVec2::new(1920, 1080), UVec2::new(1366, 768), UVec2::new(2560, 1440), UVec2::new(1600, 900)]
        {
            let frame = Frame::of(window.x as f32, window.y as f32);
            let (glass, width, height) = jogo::phone_glass(o, frame).expect("o aparelho está na mão");
            // Com o retrô, em primeira pessoa, o corpo do aparelho vai na imagem pequena do andar; a tela dele, na janela.
            for picture in [crate::retro::small_size(window), window] {
                let view = Frame::of(picture.x as f32, picture.y as f32);
                let lens = hand_lens(view, picture.as_vec2());
                let size = window.as_vec2();
                for page in [jogo::PhonePage::Home, jogo::PhonePage::Objectives, jogo::PhonePage::Lamp] {
                    for (spot, a) in jogo::phone_spots(page) {
                        for at in [(a.x, a.z), (a.x + a.width, a.z), (a.x, a.z + a.depth), (a.x + a.width, a.z + a.depth)] {
                            let drawn = on_glass(placed(glass), lens, (width, height), size, at);
                            let pixel = (drawn.x + size.x * 0.5, size.y * 0.5 - drawn.y);
                            let found = o.phone_point(frame.in_block(pixel), frame.middle()).expect("diante dos olhos");
                            let off = (found.0 - at.0).abs().max((found.1 - at.1).abs());
                            assert!(off < 1.0, "{window} em {picture}, {spot:?}: desenhado em {at:?}, o mouse acha {found:?}")
                        }
                    }
                }
            }
        }
    }
}
