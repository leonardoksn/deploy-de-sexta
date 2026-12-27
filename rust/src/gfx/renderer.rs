//! Draws the floor and what moves on it into a picture with the shape of the window.

use super::rl::{self, Color, GpuMesh, Owner, RenderTexture, Texture};
use super::shaders::*;
use crate::prelude::*;

/// A piece of the floor in video memory, with the box that holds it.
struct GpuChunk {
    mesh: GpuMesh,
    lo: Vec3,
    hi: Vec3,
    layers: u32,
    reach: Reach,
}

/// A piece of furniture in its place.
struct GpuPiece {
    model: usize,
    at: Transform,
    middle: Vec3,
    lo: Vec3,
    hi: Vec3,
    layers: u32,
}

/// From these distances on, each kind of furniture shows one level less of detail.
const DETAIL_REACH: [f32; 3] = [0.0, 4.0, 8.5];
/// The same in the high graphics, before the reach of the quality.
const HIGH_REACH: [f32; 3] = [2.6, 5.5, 9.0];
/// What the flashlight and the lamps need of a piece to cast its shadow.
const CAST_DETAIL: usize = 2;

/// Where each uniform of the surface program is.
#[derive(Clone, Copy)]
pub struct Slots {
    view: i32,
    model: i32,
    light_at: i32,
    light_color: i32,
    light_count: i32,
    eye: i32,
    torch_at: i32,
    torch_axis: i32,
    torch_shape: i32,
    shadow_view: i32,
    glow: i32,
    smoke: i32,
    lit: i32,
    him: i32,
    /// Only in the light graphics.
    grid: i32,
}

/// The flashlight as a second camera, which only sees how far things are.
#[derive(Clone, Copy)]
pub struct Shadow {
    pub program: u32,
    pub view: i32,
    pub model: i32,
    pub buffer: u32,
    pub depth: u32,
    pub size: i32,
}

pub const SHADOW_SIZE: i32 = 384;

#[derive(Clone, Copy)]
struct Movers {
    door: GpuMesh,
    glass_door: GpuMesh,
    glass_pane: GpuMesh,
    exit: GpuMesh,
    elevator: GpuMesh,
    locker_front: GpuMesh,
    badge: GpuMesh,
    lock_bar: GpuMesh,
    fallen_plan: GpuMesh,
    drawer: GpuMesh,
    stash_door: GpuMesh,
    small_drawer: GpuMesh,
    cupboard_leaf: GpuMesh,
    kept_sheet: GpuMesh,
    /// In the order of `THINGS`.
    things: [GpuMesh; THINGS.len()],
    fist: GpuMesh,
    puff: GpuMesh,
    gun: GpuMesh,
    phone_in_hand: GpuMesh,
    gun_shutter: GpuMesh,
    ammo_box: GpuMesh,
    blood_drop: GpuMesh,
    blood_pool: GpuMesh,
    bullet_hole: GpuMesh,
    breaker_lever: GpuMesh,
    door_handle: GpuMesh,
    coffee_stream: GpuMesh,
    coffee_light: GpuMesh,
    batteries: GpuMesh,
    glint_paper: GpuMesh,
    glint_item: GpuMesh,
    /// Os objetos que se leem, na ordem de `CLUES`.
    papers: [GpuMesh; CLUES.len()],
    panel_tube: GpuMesh,
    strip_tube: GpuMesh,
}

/// One pose of Daniel, from near and from afar.
struct GpuBody {
    meshes: [GpuMesh; 2],
    wounds: [Transform; 6],
}

/// A text of a board already in video memory.
struct Written {
    board: usize,
    text: String,
    mesh: GpuMesh,
}

fn coarse_scene(frame: Frame) -> RenderTexture {
    rl::owned_by(Owner::Canvas, || rl::render_texture(frame.width as i32, frame.height as i32))
}

/// How many pixels of the finished picture there are for each one of the frame.
fn sharpness(is_high: bool, frame: Frame) -> i32 {
    if is_high { (frame.scale as i32).clamp(2, 6) } else { 1 }
}

/// The finished picture, the screen of the phone and the things of the open backpack.
fn canvas(frame: Frame, scale: i32) -> (RenderTexture, RenderTexture, [RenderTexture; PACK_SLOTS]) {
    rl::owned_by(Owner::Canvas, || {
        let sized = |width: i32, height: i32| {
            let picture = rl::render_texture(width, height);
            // In whole pixels where they can be, and never past the edges.
            crate::high::gl::filter(picture.texture.id, scale > 1);
            picture
        };
        // The things are drawn twice as large, for their edges to be smooth.
        let side = THING_PIXELS * if scale > 1 { scale * 2 } else { 1 };
        (
            sized(frame.width as i32 * scale, frame.height as i32 * scale),
            sized((PHONE_SHOWN.0 * scale as f32) as i32, (PHONE_SHOWN.1 * scale as f32) as i32),
            [(); PACK_SLOTS].map(|_| sized(side, side)),
        )
    })
}

/// What only the light graphics have: one sheet of textures, and a picture with a pixel for each one of the frame.
#[derive(Clone, Copy)]
struct Coarse {
    atlas: Texture,
    scene: RenderTexture,
    post: u32,
}

pub struct Renderer {
    surface: u32,
    slots: Slots,
    /// The textures and the last pass of the light graphics.
    light: Option<Coarse>,
    frame: Frame,
    /// How many pixels of the finished picture there are for each one of the frame.
    pub scale: i32,
    /// The finished picture, where the interface is also drawn.
    pub screen: RenderTexture,
    /// What the phone in the hand shows.
    pub phone: RenderTexture,
    /// The things in the open backpack.
    pub things: [RenderTexture; PACK_SLOTS],
    chunks: Vec<GpuChunk>,
    /// Each kind of furniture, with less and less detail.
    models: Vec<[GpuMesh; 4]>,
    pieces: Vec<GpuPiece>,
    bodies: Vec<GpuBody>,
    barriers: Vec<Barrier>,
    /// The doors that hide what is behind them in this picture.
    shut: Vec<bool>,
    movers: Movers,
    shadow: Shadow,
    /// Drawing for the flashlight and not for the player.
    casting: bool,
    /// The player's, in this picture.
    eye: Vec3,
    /// The meshes of the clusters, from near and from afar.
    catalogue: [Vec<GpuMesh>; 2],
    /// The letters of the boards.
    font: Font,
    /// What the boards have shown so far: the texts repeat, so none is built twice.
    written: Vec<Written>,
    /// Where each board is and which of the above it shows, until the texts change.
    boards: Vec<(Vec3, Option<usize>)>,
    board_state: Option<[usize; 4]>,
    /// The lists of each picture, used again in the next.
    lights: Vec<Light>,
    scenery: Scene,
    /// Which lights the program has now, to not send them again.
    sent: Vec<usize>,
    /// The chunks of this picture, then its pieces, and how far each one is.
    visible: Vec<(f32, usize)>,
    /// Draws also what is hidden or out of the picture, to check that nothing else is missing.
    pub draws_all: bool,
    /// How many meshes the last picture took.
    pub drawn: usize,
    detail_reach: [f32; 3],
    /// The high graphics; None in the light ones.
    styled: Option<Box<Styled>>,
}

/// From where the picture is drawn, and where the flashlight looks.
#[derive(Clone, Copy)]
pub struct Aim {
    pub ahead: Vec3,
    pub right: Vec3,
    pub view: Mat4,
    pub from: View,
    pub torch: Vec3,
    pub torch_view: Mat4,
}

/// Where the player's eyes are.
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub torch: f32,
    pub torch_reach: f32,
    /// Half of the cone, in degrees.
    pub torch_angle: f32,
    /// 1 with the flashlight on, less while it flickers; neither the phone nor a dead battery count.
    pub lit: f32,
}

/// A mesh of one unit, with this size.
fn stretched(at: Vec3, size: Vec3) -> Transform {
    Transform { x: Vec3::X.scale(size.x), y: Vec3::Y.scale(size.y), z: Vec3::Z.scale(size.z), translation: at }
}

/// A mesh ready to go to the video memory.
struct Packed {
    vertices: Vec<PackedVertex>,
    indices: Vec<u16>,
}

impl Packed {
    fn new(m: &Mesh) -> Packed {
        Packed { vertices: m.vertices.iter().map(PackedVertex::new).collect(), indices: m.indices.clone() }
    }

    fn upload(&self) -> GpuMesh {
        rl::upload(&self.vertices, &self.indices, &PackedVertex::PARTS)
    }
}

fn upload(m: &Mesh) -> GpuMesh {
    Packed::new(m).upload()
}

/// Builds a mesh and sends it to the video memory.
fn made(detail: u8, build: impl FnOnce(&mut Mesh)) -> GpuMesh {
    let mut m = Mesh { detail, ..Mesh::default() };
    build(&mut m);
    m.bake_parts();
    upload(&m)
}

fn build_movers(detail: u8) -> Movers {
    let made = |build: &dyn Fn(&mut Mesh)| made(detail, build);
    Movers {
        door: made(&|m| m.door_leaf(HERE)),
        glass_door: made(&|m| m.glass_door_leaf(HERE)),
        glass_pane: made(&|m| m.glass_door_pane(HERE)),
        exit: made(&|m| m.exit_leaf(HERE)),
        elevator: made(&|m| m.elevator_leaf(HERE)),
        locker_front: made(&|m| m.locker_front(HERE)),
        badge: made(&|m| m.badge(HERE)),
        lock_bar: made(&|m| m.lock_bar()),
        fallen_plan: made(&|m| m.fallen_plan()),
        drawer: made(&|m| m.drawer_front()),
        stash_door: made(&|m| m.stash_door()),
        small_drawer: made(&|m| m.small_drawer()),
        cupboard_leaf: made(&|m| m.cupboard_leaf()),
        kept_sheet: made(&|m| m.face_with(placed(Vec3::ZERO, v3(-90.0, 0.0, 0.0)), 0.21, 0.297, SHEET)),
        things: THINGS.map(|thing| made(&|m| m.thing_of(thing))),
        fist: made(&Mesh::hand_that_holds),
        puff: made(&Mesh::puff),
        gun: made(&|m| m.pistol(HERE)),
        phone_in_hand: made(&Mesh::phone_in_hand),
        gun_shutter: made(&|m| m.gun_shutter(HERE)),
        ammo_box: made(&|m| m.ammo_box(HERE)),
        blood_drop: made(&|m| m.blood_drop(HERE)),
        blood_pool: made(&|m| m.blood_pool(HERE)),
        bullet_hole: made(&|m| m.bullet_hole(HERE)),
        breaker_lever: made(&|m| m.breaker_lever()),
        door_handle: made(&|m| m.door_handle()),
        coffee_stream: made(&|m| m.coffee_stream()),
        coffee_light: made(&|m| m.coffee_light()),
        batteries: made(&|m| m.batteries(HERE)),
        glint_paper: made(&|m| m.glint(HERE, GLINT_PAPER)),
        glint_item: made(&|m| m.glint(HERE, GLINT_ITEM)),
        papers: CLUES.map(|clue| made(&|m| m.clue_object(HERE, clue))),
        panel_tube: made(&|m| m.lamp_tube(HERE, false)),
        strip_tube: made(&|m| m.lamp_tube(HERE, true)),
    }
}

pub fn build_shadow(size: i32) -> Option<Shadow> {
    let program = rl::program(SHADOW_VERTEX, SHADOW_FRAGMENT)?;
    let (buffer, depth) = rl::depth_target(size);
    rl::is_framebuffer_complete(buffer).then(|| Shadow {
        program,
        view: rl::uniform(program, c"u_view"),
        model: rl::uniform(program, c"u_model"),
        buffer,
        depth,
        size,
    })
}

/// The program of the surfaces, with the places of its numbers.
fn surface_program(style: Option<&Style>) -> Option<(u32, Slots)> {
    let surface = match style {
        Some(style) => style.surface()?,
        None => rl::program(SURFACE_VERTEX, SURFACE_FRAGMENT)?,
    };
    let slot = |name| rl::uniform(surface, name);
    let slots = Slots {
        view: slot(c"u_view"),
        model: slot(c"u_model"),
        light_at: slot(c"u_light_at"),
        light_color: slot(c"u_light_color"),
        light_count: slot(c"u_light_count"),
        eye: slot(c"u_eye"),
        torch_at: slot(c"u_torch_at"),
        torch_axis: slot(c"u_torch_axis"),
        torch_shape: slot(c"u_torch_shape"),
        shadow_view: slot(c"u_shadow_view"),
        glow: slot(c"u_glow"),
        smoke: slot(c"u_smoke"),
        lit: slot(c"u_lit"),
        him: slot(c"u_him"),
        grid: slot(c"u_grid"),
    };
    rl::enable_program(surface);
    rl::set_uniform_int(slot(c"u_shadow"), 1);
    rl::disable_program();
    Some((surface, slots))
}

/// Of the furniture in the high graphics, from near to far.
const HIGH_LEVELS: [u8; 4] = [RICH, FINE, PLAIN, ROUGH];

impl Renderer {
    /// None when the video card refuses the programs. Takes the meshes of the floor out of the plan:
    /// from here on they are only in the video memory. `quality` is of the high graphics; None makes the
    /// light ones.
    pub fn new(plan: &mut Plan, quality: Option<Quality>, frame: Frame, loading: &mut Loading) -> Option<Renderer> {
        rl::owned_by(Owner::Look, || Renderer::build(plan, quality, frame, loading))
    }

    fn build(plan: &mut Plan, quality: Option<Quality>, frame: Frame, loading: &mut Loading) -> Option<Renderer> {
        let style = quality.map(Style::of);
        let is_high = style.is_some();
        // What the card may refuse comes first: nobody waits for a bar that ends in nothing.
        let ((surface, slots), shadow) = rl::owned_by(Owner::Quality, || {
            Some((surface_program(style)?, build_shadow(style.map_or(SHADOW_SIZE, |style| style.shadow))?))
        })?;
        let pictures = match style {
            Some(style) => Some(rl::owned_by(Owner::Quality, || Pictures::new(style, surface, frame))?),
            None => None,
        };
        let light = match style {
            Some(_) => None,
            None => {
                Some(Coarse { atlas: paint_sheet()?, scene: coarse_scene(frame), post: rl::program(POST_VERTEX, POST_FRAGMENT)? })
            }
        };
        let sheet = match style {
            Some(_) => fine_sheet(&plan.font, loading, 0.46)?,
            None => 0,
        };
        let levels: &[u8] = if is_high { &HIGH_LEVELS } else { &HIGH_LEVELS[1..] };
        let count = plan.models.len() * levels.len();
        let mut models: Vec<Vec<Option<GpuMesh>>> = vec![vec![None; levels.len()]; plan.models.len()];
        let mut boxes = vec![(Vec3::ZERO, Vec3::ZERO); plan.models.len()];
        let kinds = &plan.models;
        // The one with most detail says how big it is.
        loading.each(
            0.18,
            count,
            |i| {
                let mesh = kinds[i / levels.len()].mesh(levels[i % levels.len()]);
                (mesh.lo, mesh.hi, Packed::new(&mesh))
            },
            |i, (lo, hi, mesh)| {
                let (kind, level) = (i / levels.len(), i % levels.len());
                models[kind][level] = Some(mesh.upload());
                if level == 0 {
                    boxes[kind] = (lo, hi)
                }
            },
        );
        let models = models
            .into_iter()
            .map(|m| {
                let near = m.len() - 3;
                Some([m[0]?, m[near]?, m[near + 1]?, m[near + 2]?])
            })
            .collect::<Option<Vec<_>>>()?;
        let pieces = std::mem::take(&mut plan.pieces).into_iter().map(|p| place_piece(p, boxes[p.model])).collect();
        let far = build_bodies(PLAIN);
        loading.step(0.02);
        let near = build_bodies(if is_high { RICH } else { FINE });
        loading.step(0.2);
        let living = if is_high { Some(Living::new(&near)?) } else { None };
        let bodies = near
            .iter()
            .zip(&far)
            .map(|(a, b)| {
                let far = upload(&b.mesh);
                // Up close, the high graphics have a single body, which moves.
                GpuBody { meshes: [if is_high { far } else { upload(&a.mesh) }, far], wounds: a.wounds }
            })
            .collect();
        drop((near, far));
        let chunks = std::mem::take(&mut plan.chunks)
            .iter()
            .map(|c| GpuChunk { mesh: upload(&c.mesh), lo: c.mesh.lo, hi: c.mesh.hi, layers: c.layers, reach: c.reach })
            .collect();
        loading.step(0.04);
        let near = if is_high { rich_catalogue(plan) } else { build_catalogue(plan, FINE) };
        loading.step(0.06);
        let catalogue = [near, build_catalogue(plan, PLAIN)].map(|meshes| meshes.iter().map(upload).collect());
        let movers = build_movers(if is_high { RICH } else { FINE });
        loading.step(0.04);
        let styled = match (style, pictures, living) {
            (Some(style), Some(pictures), Some(living)) => Some(Box::new(Styled::new(style, sheet, pictures, living))),
            _ => None,
        };
        // All of that went to the video memory: gives back what it took to build.
        rl::return_memory();
        let scale = sharpness(is_high, frame);
        let (screen, phone, things) = canvas(frame, scale);
        Some(Renderer {
            surface,
            slots,
            light,
            frame,
            scale,
            screen,
            phone,
            things,
            chunks,
            models,
            pieces,
            bodies,
            barriers: plan.barriers.clone(),
            shut: Vec::new(),
            movers,
            shadow,
            casting: false,
            eye: Vec3::ZERO,
            catalogue,
            font: plan.font.clone(),
            written: Vec::new(),
            boards: Vec::new(),
            board_state: None,
            lights: Vec::new(),
            scenery: Scene::default(),
            sent: Vec::new(),
            visible: Vec::new(),
            draws_all: false,
            drawn: 0,
            detail_reach: style.map_or(DETAIL_REACH, |style| HIGH_REACH.map(|reach| reach * style.reach)),
            styled,
        })
    }

    pub fn is_high(&self) -> bool {
        self.styled.is_some()
    }

    /// Another quality of the high graphics, keeping the meshes and the textures. False when the video
    /// card refuses it: then nothing can be drawn any more.
    pub fn change_quality(&mut self, quality: Quality) -> bool {
        let (style, frame) = (Style::of(quality), self.frame);
        // The pictures of the room are as fine as the quality.
        rl::release(Owner::Canvas);
        (self.screen, self.phone, self.things) = canvas(frame, self.scale);
        rl::release(Owner::Quality);
        let made = rl::owned_by(Owner::Quality, || {
            let (surface, slots) = surface_program(Some(style))?;
            Some((surface, slots, build_shadow(style.shadow)?, Pictures::new(style, surface, frame)?))
        });
        let (Some((surface, slots, shadow, pictures)), Some(styled)) = (made, &mut self.styled) else { return false };
        (self.surface, self.slots, self.shadow) = (surface, slots, shadow);
        self.detail_reach = HIGH_REACH.map(|reach| reach * style.reach);
        styled.change(style, pictures);
        true
    }

    /// Makes the picture, and what is laid over it, in the shape of the window.
    pub fn fit(&mut self, frame: Frame) {
        let scale = sharpness(self.is_high(), frame);
        let is_same = (self.scale, self.frame.width, self.frame.height) == (scale, frame.width, frame.height);
        self.frame = frame;
        if is_same {
            return;
        }
        self.scale = scale;
        rl::release(Owner::Canvas);
        (self.screen, self.phone, self.things) = canvas(frame, scale);
        if let Some(light) = &mut self.light {
            light.scene = coarse_scene(frame)
        }
        if let Some(styled) = &mut self.styled {
            styled.fit(frame)
        }
    }

    /// The textures of the surfaces, in the first slot.
    fn enable_sheet(&self) {
        match (&self.styled, &self.light) {
            (Some(styled), _) => styled.enable_sheet(),
            (None, Some(light)) => rl::enable_texture(light.atlas.id),
            _ => {}
        }
    }

    /// Works out what the picture of this moment needs, before anything is drawn.
    fn prepare(&mut self, o: &Office, camera: Camera) -> Aim {
        let flat = forward_of(camera.yaw);
        let ahead = v3(flat.x * camera.pitch.cos(), camera.pitch.sin(), flat.z * camera.pitch.cos());
        let right = v3(-flat.z, 0.0, flat.x);
        let torch = camera.eye.add(right.scale(0.18)).sub(right.cross(ahead).scale(0.16));
        let tall = self.frame.lens().1.atan() * 2.0;
        let view = Mat4::perspective(tall, self.frame.aspect(), 0.04, 60.0).mul(Mat4::look_to(camera.eye, ahead, Vec3::Y));
        let mut from = View::of_player(camera.eye, ahead, self.frame);
        if self.draws_all {
            // Everything in front.
            from.cone = (0.0, 0.0)
        }
        self.eye = camera.eye;
        self.shut.clear();
        self.shut.extend(o.doors.iter().map(|d| d.angle.abs() < 0.5));
        self.lights.clear();
        o.lights(&mut self.lights);
        self.scenery.view = Some(from);
        o.set_scene(&mut self.scenery);
        self.set_boards(o);
        self.drawn = 0;
        let torch_view = Mat4::perspective(radians(camera.torch_angle * 2.0 + 2.0), 1.0, 0.05, camera.torch_reach)
            .mul(Mat4::look_to(torch, ahead, Vec3::Y));
        Aim { ahead, right, view, from, torch, torch_view }
    }

    /// Draws the attempt as seen by the camera. `danger` reddens the edges.
    pub fn draw(&mut self, o: &Office, camera: Camera, danger: f32) {
        if self.styled.is_some() {
            return self.draw_styled(o, camera, danger);
        }
        let aim = self.prepare(o, camera);
        let Aim { ahead, right, view, from, torch, torch_view } = aim;
        if camera.torch > 0.0 {
            let light = View::of_light(torch, ahead, camera.torch_reach, radians(camera.torch_angle));
            self.cast_shadow(o, &torch_view, light, self.shadow);
        }
        let Some(scene) = self.light.as_ref().map(|light| light.scene) else { return };
        rl::begin_texture(scene);
        rl::clear(Color { r: 10, g: 13, b: 13, a: 255 });
        rl::flush();
        rl::enable_depth_test();
        rl::disable_blend();
        rl::enable_program(self.surface);
        rl::set_uniform(self.slots.grid, &[[self.frame.width * 0.5, self.frame.height * 0.5]]);
        rl::set_uniform(self.slots.view, &view.0);
        rl::set_uniform(self.slots.smoke, &[[o.fire.as_ref().map_or(0.0, Fire::smoke)]]);
        rl::set_uniform(self.slots.lit, &[[camera.lit]]);
        rl::set_uniform(self.slots.eye, &[[camera.eye.x, camera.eye.y, camera.eye.z]]);
        rl::set_uniform(self.slots.torch_at, &[[torch.x, torch.y, torch.z, camera.torch]]);
        rl::set_uniform(self.slots.torch_axis, &[[ahead.x, ahead.y, ahead.z]]);
        rl::set_uniform(self.slots.torch_shape, &[[camera.torch_reach, radians(camera.torch_angle).cos()]]);
        rl::set_uniform(self.slots.shadow_view, &torch_view.0);
        rl::texture_slot(1);
        rl::enable_texture(self.shadow.depth);
        rl::texture_slot(0);
        self.enable_sheet();
        self.sent = vec![usize::MAX];
        let him = o.daniel.pose;
        // On his back, the shadow is all under him.
        let stands = o.arrived && him.stance != Stance::Fallen;
        rl::set_uniform(self.slots.him, &[[him.at.x, 0.0, him.at.z, f32::from(stands)]]);
        self.draw_floor(from, false);
        self.draw_movers(o, from);
        self.draw_clusters(from);
        self.draw_boards(from);
        self.draw_gun(o, camera, ahead, right);
        self.draw_hand(o, camera, ahead, right);
        self.draw_phone(o, camera, ahead, right);
        rl::enable_blend();
        rl::disable_depth_mask();
        self.draw_floor(from, true);
        self.draw_panes(o, from);
        rl::enable_depth_mask();
        rl::disable_vertex_array();
        rl::disable_texture();
        rl::disable_program();
        rl::disable_depth_test();
        rl::end_texture();
        self.finish(danger, camera.lit, o.elapsed);
    }

    /// The full-screen pass, from the scene to the screen.
    fn finish(&mut self, danger: f32, lit: f32, elapsed: f32) {
        let Some(Coarse { scene, post, .. }) = self.light else { return };
        rl::begin_texture(self.screen);
        rl::disable_blend();
        rl::enable_program(post);
        rl::set_uniform(rl::uniform(post, c"u_danger"), &[[danger]]);
        rl::set_uniform(rl::uniform(post, c"u_lit"), &[[lit]]);
        rl::set_uniform(rl::uniform(post, c"u_time"), &[[(elapsed * 24.0).floor().rem_euclid(997.0)]]);
        rl::enable_texture(scene.texture.id);
        rl::draw_triangle();
        rl::disable_texture();
        rl::disable_program();
        rl::enable_blend();
        rl::end_texture();
    }

    /// The floor and what is on it as the flashlight sees them. Glass and letters cast nothing, and
    /// the furniture does it without its smallest parts.
    fn cast_shadow(&mut self, o: &Office, view: &Mat4, torch: View, onto: Shadow) {
        rl::flush();
        rl::enable_framebuffer(onto.buffer);
        rl::viewport(0, 0, onto.size, onto.size);
        rl::enable_depth_test();
        rl::enable_depth_mask();
        rl::clear_buffers();
        rl::enable_program(self.shadow.program);
        rl::set_uniform(self.shadow.view, &view.0);
        self.casting = true;
        self.draw_floor(torch, false);
        self.draw_movers(o, torch);
        self.draw_clusters(torch);
        self.casting = false;
        rl::disable_vertex_array();
        rl::disable_program();
        rl::disable_depth_test();
        rl::disable_framebuffer();
    }

    /// Sends the strongest lights that reach the box.
    fn light_up(&mut self, lo: Vec3, hi: Vec3, layers: u32) {
        if self.casting {
            return;
        }
        let mut chosen = [(0.0, 0); LIGHTS_PER_MESH];
        let mut count = 0;
        for (i, l) in self.lights.iter().enumerate() {
            if l.layers & layers == 0 {
                continue;
            }
            let near = v3(l.at.x.clamp(lo.x, hi.x), l.at.y.clamp(lo.y, hi.y), l.at.z.clamp(lo.z, hi.z));
            let gap = near.distance(l.at);
            if gap >= l.reach {
                continue;
            }
            let score = (l.color.x + l.color.y + l.color.z) * l.reach * (1.0 - gap / l.reach);
            if count < LIGHTS_PER_MESH {
                chosen[count] = (score, i);
                count += 1;
                continue;
            }
            let mut weakest = 0;
            for k in 1..count {
                if chosen[k].0 < chosen[weakest].0 {
                    weakest = k;
                }
            }
            if chosen[weakest].0 < score {
                chosen[weakest] = (score, i);
            }
        }
        if self.sent.len() == count && self.sent.iter().zip(&chosen).all(|(sent, (_, i))| sent == i) {
            return;
        }
        self.sent.clear();
        self.sent.extend(chosen[..count].iter().map(|(_, i)| *i));
        rl::set_uniform(self.slots.light_count, &[[count as f32]]);
        if count == 0 {
            return;
        }
        let places = chosen.map(|(_, i)| [self.lights[i].at.x, self.lights[i].at.y, self.lights[i].at.z, self.lights[i].reach]);
        let colors = chosen.map(|(_, i)| {
            let l = self.lights[i];
            [l.color.x, l.color.y, l.color.z, l.decay]
        });
        rl::set_uniform(self.slots.light_at, &places[..count]);
        rl::set_uniform(self.slots.light_color, &colors[..count]);
    }

    fn place(&self, at: Transform, glow: f32) {
        let columns = [
            [at.x.x, at.x.y, at.x.z, 0.0],
            [at.y.x, at.y.y, at.y.z, 0.0],
            [at.z.x, at.z.y, at.z.z, 0.0],
            [at.translation.x, at.translation.y, at.translation.z, 1.0],
        ];
        if self.casting {
            rl::set_uniform(self.shadow.model, &columns);
            return;
        }
        rl::set_uniform(self.slots.model, &columns);
        rl::set_uniform(self.slots.glow, &[[glow]]);
    }

    fn submit(&mut self, mesh: GpuMesh) {
        rl::draw_mesh(mesh);
        self.drawn += 1;
    }

    /// The floor and its furniture. The nearest first, so that what they hide is not even painted.
    /// Glass goes the other way.
    fn draw_floor(&mut self, from: View, glass: bool) {
        let mut visible = std::mem::take(&mut self.visible);
        visible.clear();
        let eye = from.eye;
        let gap_to =
            |lo: Vec3, hi: Vec3| eye.distance(v3(eye.x.clamp(lo.x, hi.x), eye.y.clamp(lo.y, hi.y), eye.z.clamp(lo.z, hi.z)));
        let shows = |lo: Vec3, hi: Vec3, gap: f32| {
            gap < from.reach && from.holds(lo.add(hi).scale(0.5), hi.sub(lo).length() * 0.5) && !self.is_behind_wall(eye, lo, hi)
        };
        for (i, c) in self.chunks.iter().enumerate() {
            let gap = gap_to(c.lo, c.hi);
            let is_wanted = match c.reach {
                Reach::Guide => !glass && !self.casting,
                Reach::Slab => !glass && !self.casting && gap < 18.0,
                Reach::Always => !glass && gap < 18.0,
                Reach::Glass => glass && gap < 18.0,
            };
            if is_wanted && shows(c.lo, c.hi, gap) {
                visible.push((if glass { -gap } else { gap }, i));
            }
        }
        // From there on, the fog and the dark leave nothing of them.
        for (i, p) in self.pieces.iter().enumerate().filter(|_| !glass) {
            let gap = gap_to(p.lo, p.hi);
            if gap < 15.0 && shows(p.lo, p.hi, gap) {
                visible.push((gap, self.chunks.len() + i));
            }
        }
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut is_home = false;
        for &(gap, i) in &visible {
            if let Some(c) = self.chunks.get(i) {
                let (lo, hi, layers, mesh) = (c.lo, c.hi, c.layers, c.mesh);
                if !is_home {
                    self.place(Transform::IDENTITY, 1.0);
                    is_home = true
                }
                self.light_up(lo, hi, layers);
                self.submit(mesh);
                continue;
            }
            let p = &self.pieces[i - self.chunks.len()];
            let (lo, hi, at, layers) = (p.lo, p.hi, p.at, p.layers);
            let gap = if hi.sub(lo).length() > 4.0 { gap } else { eye.distance(p.middle) };
            let detail =
                self.detail_reach.iter().filter(|reach| gap > **reach).count().max(if self.casting { CAST_DETAIL } else { 0 });
            let mesh = self.models[p.model][detail];
            is_home = false;
            self.light_up(lo, hi, layers);
            self.mover(mesh, at, 1.0);
        }
        self.visible = visible;
    }

    /// One object that moves, lit by everything around it.
    fn mover(&mut self, mesh: GpuMesh, at: Transform, glow: f32) {
        self.place(at, glow);
        self.submit(mesh);
    }

    /// The panes of the doors, over everything that is behind them.
    pub fn draw_panes(&mut self, o: &Office, from: View) {
        for d in o.doors.iter().filter(|d| d.spot.is_glass) {
            if self.reaches(from, d.spot.at.add(v3(0.0, 1.1, 0.0)), 1.8, 21.0) {
                self.mover(self.movers.glass_pane, d.leaf(), 1.0)
            }
        }
    }

    fn draw_movers(&mut self, o: &Office, from: View) {
        let m = self.movers;
        let middle = v3(0.0, 1.1, 0.0);
        self.draw_papers(from);
        for d in &o.doors {
            if self.reaches(from, d.spot.at.add(middle), 1.8, 21.0) {
                self.mover(if d.spot.is_glass { m.glass_door } else { m.door }, d.leaf(), 1.0);
            }
        }
        if self.reaches(from, EXIT_AT.add(middle), 1.8, 21.0) {
            self.mover(m.exit, hinged(EXIT_AT, EXIT.yaw, DOOR_WIDTH * -0.5, 0.0, o.exit.angle), 1.0);
        }
        if self.reaches(from, ELEVATOR_AT.add(middle), 1.8, 21.0) {
            let x = 0.35 + 0.62 * o.elevator.ratio;
            for side in [-1.0, 1.0] {
                self.mover(m.elevator, ELEVATOR.place().mul(placed_yaw(v3(side * x, 0.0, 0.0), 0.0)), 1.0);
            }
        }
        for h in &o.hideouts {
            let place = &h.place;
            if place.low || !self.reaches(from, place.at.add(v3(0.0, 1.0, 0.0)), 1.6, 21.0) {
                continue;
            }
            let at = hinged(place.at, place.yaw, LOCKER_WIDTH * -0.5 + 0.02, LOCKER_DEPTH * 0.5 - 0.02, h.front);
            self.mover(m.locker_front, at, 1.0);
        }
        self.draw_lamps(o, from);
        for p in &o.pickups {
            if p.taken || !self.reaches(from, p.spot.at, 0.5, 15.0) {
                continue;
            }
            let mesh = match p.spot.item {
                Item::Batteries => m.batteries,
            };
            self.mover(mesh, placed_yaw(p.spot.at, p.spot.yaw), 1.0);
        }
        self.draw_locks(o, from);
        for clue in CLUES.into_iter().filter(|clue| o.is_clue_out(*clue)) {
            let spot = o.clue_place(clue);
            if self.reaches(from, spot.at, 0.3, 15.0) {
                self.mover(m.papers[clue as usize], spot.place(), 1.6);
            }
        }
        for g in o.glints() {
            self.mover(if g.is_clue { m.glint_paper } else { m.glint_item }, g.place(), 1.0);
        }
        for l in &o.loose {
            if self.reaches(from, l.at, 0.2, 10.0) {
                self.mover(m.things[l.thing as usize], placed_yaw(l.at, l.yaw), 1.0);
            }
        }
        if let Some(f) = o.flight
            && self.reaches(from, f.at, 0.2, 18.0)
        {
            let spin = o.elapsed * 700.0;
            self.mover(m.things[f.thing as usize], placed(f.at, v3(spin, spin * 0.3, 0.0)), 1.0);
        }
        for p in &o.pack.foam {
            if !self.casting && self.reaches(from, p.at, 0.3, 14.0) {
                let size = (0.05 + 0.55 * p.age) * (1.0 - (p.age / 0.9).powi(4));
                self.mover(m.puff, stretched(p.at, v3(size, size, size)), 1.0);
            }
        }
        self.draw_showdown(o, from);
        self.draw_him(o, from);
    }

    fn draw_locks(&mut self, o: &Office, from: View) {
        let m = self.movers;
        for (part, at, glow) in o.lock_parts() {
            if !self.reaches(from, at.translation, 1.4, 21.0) {
                continue;
            }
            let mesh = match part {
                LockPart::Bar => m.lock_bar,
                LockPart::Drawer => m.drawer,
                LockPart::StashDoor => m.stash_door,
                LockPart::Card => m.badge,
                LockPart::Key => m.things[Thing::Key as usize],
                LockPart::Plan => m.fallen_plan,
                LockPart::SmallDrawer => m.small_drawer,
                LockPart::CupboardLeaf => m.cupboard_leaf,
                LockPart::Sheet => m.kept_sheet,
                LockPart::Lever => m.breaker_lever,
                LockPart::Handle => m.door_handle,
                LockPart::Mug => m.things[Thing::Coffee as usize],
                LockPart::Coffee => m.coffee_stream,
                LockPart::CoffeeLight => m.coffee_light,
            };
            self.mover(mesh, at, glow);
        }
    }

    fn draw_lamps(&mut self, o: &Office, from: View) {
        let m = self.movers;
        for lamp in &o.lamps {
            if self.reaches(from, lamp.spot.at, 3.2, 40.0) {
                let tube = if lamp.spot.strip { m.strip_tube } else { m.panel_tube };
                self.mover(tube, placed_yaw(lamp.spot.at, 0.0), lamp.level * (0.25 + lamp.spot.energy * 0.6));
            }
        }
    }

    fn draw_him(&mut self, o: &Office, from: View) {
        if o.arrived && self.reaches(from, o.daniel.pose.at.add(v3(0.0, 1.1, 0.0)), 1.5, 30.0) {
            self.draw_daniel(o.daniel.pose, o.showdown.hits);
        }
    }

    /// The gun in its box, the ammunition to get, and the blood.
    fn draw_showdown(&mut self, o: &Office, from: View) {
        let m = self.movers;
        let case = GUN_CASE.place();
        if o.showdown.stage == Stage::Peace && self.reaches(from, GUN_CASE.point(v3(0.0, 1.35, 0.1)), 0.4, 18.0) {
            if o.is_gun_offered() {
                self.mover(m.gun, case.mul(placed(v3(0.05, 1.33, 0.13), v3(0.0, 90.0, 0.0))), 1.6);
            } else {
                self.mover(m.gun_shutter, case, 1.0);
            }
        }
        if let Some(at) = o.badge_on_body()
            && self.reaches(from, at, 0.4, 18.0)
        {
            self.mover(m.badge, placed(at, v3(-12.0, 25.0, 6.0)), 3.0);
        }
        for (i, at) in AMMO_BOXES.into_iter().enumerate() {
            if o.is_box_there(i) && self.reaches(from, at, 0.4, 21.0) {
                self.mover(m.ammo_box, placed_yaw(at, i as f32 * 35.0), 1.0);
            }
        }
        // Too small for the flashlight to cast.
        if self.casting {
            return;
        }
        for s in &o.showdown.specks {
            if !self.reaches(from, s.at, 0.1, 14.0) {
                continue;
            }
            let on_floor = s.rests && s.at.y < 0.02;
            let size = match s.stuff {
                Stuff::Hole => v3(s.size, s.size, s.size),
                Stuff::Blood if on_floor => v3(s.size * 1.7, 0.01, s.size * 1.7),
                Stuff::Blood => v3(s.size, s.size, s.size),
            };
            let mesh = if s.stuff == Stuff::Blood { m.blood_drop } else { m.bullet_hole };
            self.mover(mesh, stretched(s.at, size), 1.0);
        }
        if let Some((at, spread)) = o.blood_pool()
            && self.reaches(from, at, 0.8, 18.0)
        {
            self.mover(m.blood_pool, stretched(at, v3(spread * 1.25, 1.0, spread * 1.25)), 1.0);
        }
    }

    /// In the player's hand. The flashlight is beside it and would only burn it white.
    fn draw_gun(&mut self, o: &Office, camera: Camera, ahead: Vec3, right: Vec3) {
        if !o.showdown.is_on() || o.player.spot.is_some() || o.player.passage.is_some() || o.player.handset.is_in_hand() {
            return;
        }
        let kick = o.showdown.recoil();
        let up = right.cross(ahead);
        let sway = o.player.bob.sin() * 0.006;
        let at = camera.eye.add(right.scale(0.15 + sway)).sub(up.scale(0.16 - 0.02 * kick)).add(ahead.scale(0.47 - 0.07 * kick));
        let held = Transform { x: right, y: up, z: ahead.scale(-1.0), translation: at };
        let reach = v3(0.2, 0.2, 0.2);
        let held = held.mul(stretched(Vec3::ZERO, v3(0.8, 0.8, 0.8)));
        self.light_up(at.sub(reach), at.add(reach), L_MOVING);
        rl::set_uniform(self.slots.torch_at, &[[0.0; 4]]);
        self.mover(
            self.movers.gun,
            held.mul(placed(Vec3::ZERO, v3(14.0 * kick, 3.0, 0.0))),
            if camera.torch > 0.0 { 2.0 } else { 1.0 },
        );
        let torch = camera.eye.add(right.scale(0.18)).sub(up.scale(0.16));
        rl::set_uniform(self.slots.torch_at, &[[torch.x, torch.y, torch.z, camera.torch]]);
    }

    /// The hand and what it holds. The flashlight is beside it and would only burn it white.
    fn draw_hand(&mut self, o: &Office, camera: Camera, ahead: Vec3, right: Vec3) {
        let Some(thing) = o.pack.shown.filter(|_| o.pack.raise > 0.0) else { return };
        let up = right.cross(ahead);
        let eyes = Transform { x: right, y: up, z: ahead.scale(-1.0), translation: camera.eye };
        let at = eyes.mul(hand_pose(&o.pack, (o.player.bob.sin(), -o.player.bob.sin().abs())));
        let reach = v3(0.2, 0.2, 0.2);
        self.light_up(at.translation.sub(reach), at.translation.add(reach), L_MOVING);
        rl::set_uniform(self.slots.torch_at, &[[0.0; 4]]);
        let glow = if camera.torch > 0.0 { 2.0 } else { 1.0 };
        // What the flashlight gives back from the walls, or what there is around: enough to see the hand by.
        let strong = if camera.torch > 0.0 { 0.42 } else { (0.05 + o.light_at(camera.eye)).min(0.4) };
        let lamp = camera.eye.add(up.scale(0.25)).sub(right.scale(0.2)).add(ahead.scale(0.05));
        rl::set_uniform(self.slots.light_count, &[[1.0]]);
        rl::set_uniform(self.slots.light_at, &[[lamp.x, lamp.y, lamp.z, 2.0]]);
        rl::set_uniform(self.slots.light_color, &[[strong, strong * 0.94, strong * 0.84, 0.6]]);
        self.sent = vec![usize::MAX];
        self.mover(self.movers.fist, at, glow);
        self.mover(self.movers.things[thing as usize], at.mul(grip_of(thing)), glow);
        let torch = camera.eye.add(right.scale(0.18)).sub(up.scale(0.16));
        rl::set_uniform(self.slots.torch_at, &[[torch.x, torch.y, torch.z, camera.torch]]);
    }

    /// Each thing of the open backpack, turning in front of a lamp of its own.
    pub fn paint_things(&mut self, o: &Office) {
        for (slot, carried) in o.pack.slots.iter().enumerate() {
            let Some(carried) = carried else { continue };
            self.sent = vec![usize::MAX];
            let (middle, away) = match carried.thing {
                Thing::Extinguisher => (0.25, 0.95),
                Thing::Stapler => (0.04, 0.36),
                Thing::Fuse => (0.05, 0.2),
                Thing::Key => (0.0, 0.27),
                Thing::Crowbar => (0.03, 0.9),
                Thing::Mug | Thing::Coffee => (0.06, 0.29),
            };
            rl::begin_texture(self.things[slot]);
            rl::clear(Color { r: 0, g: 0, b: 0, a: 0 });
            rl::flush();
            rl::enable_depth_test();
            rl::disable_blend();
            rl::enable_program(self.surface);
            let ahead = v3(0.0, -0.38, -0.925).normalize_or_zero();
            let eye = v3(0.0, middle, 0.0).sub(ahead.scale(away));
            let view = Mat4::perspective(radians(38.0), 1.0, 0.03, 5.0).mul(Mat4::look_to(eye, ahead, Vec3::Y));
            rl::set_uniform(self.slots.grid, &[[BLOCK.0 * 0.5, BLOCK.1 * 0.5]]);
            rl::set_uniform(self.slots.view, &view.0);
            rl::set_uniform(self.slots.smoke, &[[0.0]]);
            rl::set_uniform(self.slots.lit, &[[0.0]]);
            rl::set_uniform(self.slots.eye, &[[eye.x, eye.y, eye.z]]);
            rl::set_uniform(self.slots.torch_at, &[[0.0; 4]]);
            rl::set_uniform(self.slots.him, &[[0.0; 4]]);
            rl::set_uniform(self.slots.light_count, &[[2.0]]);
            rl::set_uniform(self.slots.light_at, &[[0.5, 0.9, 0.8, 4.0], [-0.8, 0.3, 0.4, 4.0]]);
            // Nothing after this one brings out the light of the high graphics.
            let strong = if self.is_high() { 1.7 } else { 1.0 };
            let colors = [[1.5, 1.4, 1.25, 1.0], [0.35, 0.45, 0.6, 1.0]];
            rl::set_uniform(self.slots.light_color, &colors.map(|[r, g, b, decay]| [r * strong, g * strong, b * strong, decay]));
            if let Some(styled) = &self.styled {
                styled.stand_apart()
            }
            rl::texture_slot(1);
            rl::enable_texture(self.shadow.depth);
            rl::texture_slot(0);
            self.enable_sheet();
            // The key lies down: it is shown standing.
            let lean = if matches!(carried.thing, Thing::Key | Thing::Crowbar) { 60.0 } else { 0.0 };
            let turn = placed_yaw(NO_TURN, o.elapsed * 50.0 + slot as f32 * 70.0).mul(placed(NO_TURN, v3(lean, 0.0, 0.0)));
            self.mover(self.movers.things[carried.thing as usize], turn, 1.0);
            self.leave_surfaces();
            rl::enable_blend();
            rl::end_texture();
        }
    }

    /// The hand and the phone, lit by its own screen.
    fn draw_phone(&mut self, o: &Office, camera: Camera, ahead: Vec3, right: Vec3) {
        let hand = &o.player.handset;
        if !hand.is_in_hand() {
            return;
        }
        let eyes = Transform { x: right, y: right.cross(ahead), z: ahead.scale(-1.0), translation: camera.eye };
        let at = eyes.mul(phone_pose(self.frame, hand.raise, phone_sway(&o.player)));
        let reach = v3(0.2, 0.2, 0.2);
        self.light_up(at.translation.sub(reach), at.translation.add(reach), L_MOVING);
        self.mover(self.movers.phone_in_hand, at, 1.0);
    }

    /// Whether one of the long walls hides the whole box.
    fn is_behind_wall(&self, eye: Vec3, lo: Vec3, hi: Vec3) -> bool {
        !self.draws_all && self.barriers.iter().any(|b| b.hides(eye, lo, hi, |door| self.shut[door]))
    }

    /// Prepares the lights for an object, or tells that it does not show.
    fn reaches(&mut self, from: View, center: Vec3, radius: f32, reach: f32) -> bool {
        if from.eye.distance(center) > reach || !from.holds(center, radius) {
            return false;
        }
        let ball = v3(radius, radius, radius);
        if self.is_behind_wall(from.eye, center.sub(ball), center.add(ball)) {
            return false;
        }
        let half = ball.scale(0.5);
        self.light_up(center.sub(half), center.add(half), L_MOVING);
        true
    }

    fn draw_clusters(&mut self, from: View) {
        let scenery = std::mem::take(&mut self.scenery);
        for (c, props) in scenery.clusters() {
            // How far it goes was already seen to.
            if self.reaches(from, c.center, c.radius, f32::MAX) {
                let level = usize::from(self.casting || from.eye.distance(c.center) > self.detail_reach[1]);
                for p in props {
                    // Flames give light: they cast no shadow.
                    if self.casting && (P_FLAMES..P_BALLOONS).contains(&p.mesh) {
                        continue;
                    }
                    self.mover(self.catalogue[level][p.mesh], p.at, 1.0);
                }
            }
        }
        self.scenery = scenery;
    }

    /// Finds or builds the meshes of the texts, when some of them changed.
    fn set_boards(&mut self, o: &Office) {
        let state = o.board_state();
        if self.board_state == Some(state) {
            return;
        }
        self.board_state = Some(state);
        self.boards.clear();
        for (board, b) in o.boards().into_iter().enumerate() {
            let known = self.written.iter().position(|w| w.board == board && w.text == b.text);
            let mesh = known.or_else(|| {
                if b.text.is_empty() {
                    return None;
                }
                let mesh = rl::owned_by(Owner::Look, || made(FINE, |m| m.write(&self.font, &b.text, b.how, INK)));
                self.written.push(Written { board, text: b.text, mesh });
                Some(self.written.len() - 1)
            });
            self.boards.push((b.how.at, mesh));
        }
    }

    fn draw_boards(&mut self, from: View) {
        self.place(Transform::IDENTITY, 1.0);
        for i in 0..self.boards.len() {
            let (at, text) = self.boards[i];
            if let Some(text) = text
                && from.eye.distance(at) <= 21.0
                && from.holds(at, 6.0)
            {
                // In the light of its own place, and not of whatever was drawn before.
                let around = v3(0.5, 0.5, 0.5);
                self.light_up(at.sub(around), at.add(around), L_MOVING);
                self.submit(self.written[text].mesh);
            }
        }
    }

    /// Few poses per second, each one a mesh of its own.
    fn draw_daniel(&mut self, pose: Pose, wounds: usize) {
        let mut root = placed_yaw(pose.at, pose.yaw * 180.0 / PI);
        if pose.stance == Stance::Fallen {
            // Slow at first, like a wardrobe.
            let fall = pose.stride * pose.stride;
            root = root.mul(placed(v3(0.0, FALLEN_LIFT * fall, 0.0), v3(88.0 * fall, 0.0, 0.0)));
        }
        let is_far = self.casting || self.eye.distance(pose.at) > self.detail_reach[2];
        let body = &self.bodies[body_of(pose)];
        let (mesh, stains) = (body.meshes[usize::from(is_far)], body.wounds);
        let mesh = self.living_mesh().unwrap_or(mesh);
        if self.casting {
            self.mover(mesh, root, 1.0);
            return;
        }
        // The shadow at his feet is not for himself.
        rl::set_uniform(self.slots.him, &[[0.0; 4]]);
        self.mover(mesh, root, 1.0);
        // One stain on the shirt for each bullet.
        for (at, size) in stains.into_iter().zip([0.1, 0.12, 0.09, 0.13, 0.1, 0.17]).take(wounds) {
            self.mover(self.movers.blood_drop, root.mul(at).mul(stretched(Vec3::ZERO, v3(size, size * 1.4, 0.03))), 1.0);
        }
    }
}

/// The box around a piece where it stands.
fn place_piece(p: Fixture, (lo, hi): (Vec3, Vec3)) -> GpuPiece {
    let mut b = Mesh::default();
    for i in 0..8 {
        let pick = |bit: usize, lo: f32, hi: f32| if i >> bit & 1 == 0 { lo } else { hi };
        let corner = v3(pick(0, lo.x, hi.x), pick(1, lo.y, hi.y), pick(2, lo.z, hi.z));
        b.put(p.at.transform_point3(corner), Vec3::Y, Vec2::new(0.0, 0.0), WHITE, PAINT)
    }
    GpuPiece { model: p.model, at: p.at, middle: b.lo.add(b.hi).scale(0.5), lo: b.lo, hi: b.hi, layers: p.layers }
}

// The high graphics draw with the same parts, and are inside this module to reach them.
#[path = "../high/render.rs"]
mod render;
pub use render::*;
