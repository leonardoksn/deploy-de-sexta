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
}

/// Um trecho no mundo da interface, usado de novo a cada quadro.
struct Piece {
    entity: Entity,
    mesh: Handle<Mesh>,
    /// O que ele mostra; nada, se está escondido. Igual ao que se quer, não se mexe nele: malha nova vai à placa.
    shown: Option<(Sheet, Run)>,
}

/// Uma figura na placa, e o tamanho em que as anotações contam os pixels dela.
struct Figure {
    look: Handle<ColorMaterial>,
    size: Vec2,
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

/// Põe os trechos no mundo, um na frente do outro, e esconde os que sobraram do quadro anterior.
fn lay(
    all: Vec<(Sheet, Run)>,
    looks: &HashMap<Sheet, Figure>,
    pieces: &mut Vec<Piece>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
) {
    let count = all.len();
    for (i, (sheet, run)) in all.into_iter().enumerate() {
        let Some(look) = looks.get(&sheet).map(|figure| figure.look.clone()) else {
            // A figura ainda não chegou: o que estava aqui também já não vale.
            if let Some(piece) = pieces.get_mut(i) {
                hide(piece, commands)
            } else {
                let mesh = meshes.add(Run::default().mesh());
                let entity = commands.spawn((Visibility::Hidden, RenderLayers::layer(LAYER))).id();
                pieces.push(Piece { entity, mesh, shown: None })
            }
            continue;
        };
        let at = Transform::from_xyz(0.0, 0.0, i as f32 * 0.1);
        let Some(piece) = pieces.get_mut(i) else {
            let mesh = meshes.add(run.clone().mesh());
            let bundle = (Mesh2d(mesh.clone()), MeshMaterial2d(look), at, Visibility::Inherited, NoFrustumCulling);
            let entity = commands.spawn((bundle, RenderLayers::layer(LAYER))).id();
            pieces.push(Piece { entity, mesh, shown: Some((sheet, run)) });
            continue;
        };
        let was = piece.shown.replace((sheet, run));
        if was == piece.shown {
            continue;
        }
        let run = piece.shown.as_ref().map(|(_, run)| run.clone()).unwrap_or_default();
        // Só falha se a malha tiver sido jogada fora, e aqui ela é guardada.
        let _ = meshes.insert(&piece.mesh, run.mesh());
        // O número de uma figura nunca se repete: com o mesmo, a aparência é a mesma.
        if was.is_none_or(|(before, _)| before != sheet) {
            let bundle = (Mesh2d(piece.mesh.clone()), MeshMaterial2d(look), at, NoFrustumCulling, Visibility::Inherited);
            commands.entity(piece.entity).insert(bundle);
        }
    }
    for piece in pieces.iter_mut().skip(count) {
        hide(piece, commands)
    }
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
    looks.insert(Sheet::Plain, figure_of(None, Vec2::ONE, &mut materials));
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
    lay(all, &pages.looks, &mut pages.pieces, &mut commands, &mut meshes)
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
    }

    impl Desk {
        fn new() -> Desk {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()));
            app.init_asset::<Mesh>().init_asset::<Image>().init_asset::<ColorMaterial>();
            let mut looks = HashMap::default();
            looks.insert(Sheet::Plain, figure_of(None, Vec2::ONE, &mut app.world_mut().resource_mut()));
            let plan = jogo::Plan::build(game_font());
            let mut session = jogo::Session::new(&plan, 1);
            session.with_villain = false;
            session.start_attempt();
            session.hud = jogo::Hud::default();
            let mut screens = Screens::new(game_font()).expect("as figuras fazem parte do programa");
            screens.fit(Frame::of(1280.0, 720.0));
            Desk { app, pages: Pages { screens, pieces: Vec::new(), looks }, session }
        }

        /// Um quadro. Devolve quantos trechos mudaram, depois de conferir que na tela está o que se mandou
        /// desenhar agora, trecho por trecho, e mais nada.
        fn frame(&mut self, name: &str) -> usize {
            self.pages.screens.draw(&self.session);
            let world = self.app.world_mut();
            let mut state = bevy::ecs::system::SystemState::<(ResMut<Assets<Image>>, ResMut<Assets<ColorMaterial>>)>::new(world);
            let (mut images, mut materials) = state.get_mut(world).expect("os dois existem");
            self.pages.receive(&mut images, &mut materials);
            let mut wanted = Vec::new();
            for page in [self.pages.screens.phone.id, rl::SCREEN_PAGE] {
                let looks = &self.pages.looks;
                let size_of = |id: u32| looks.get(&Sheet::Picture(id)).map_or(Vec2::ONE, |figure| figure.size);
                runs(&rl::take_page(page), size_of, Vec2::new, &mut wanted)
            }
            let before: Vec<Option<(Sheet, Run)>> = self.pages.pieces.iter().map(|piece| piece.shown.clone()).collect();
            let mut state = bevy::ecs::system::SystemState::<(Commands, ResMut<Assets<Mesh>>)>::new(world);
            let (mut commands, mut meshes) = state.get_mut(world).expect("as malhas existem");
            lay(wanted.clone(), &self.pages.looks, &mut self.pages.pieces, &mut commands, &mut meshes);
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
        desk.check("exame de outra coisa", |s| s.office.pack.exam = Some(jogo::Exam::of(jogo::Kept::Badge, false)));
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
}
