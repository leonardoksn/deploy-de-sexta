//! The part of raylib 6.2 that the game uses, behind safe functions. Every declaration mirrors
//! `raylib.h` or `rlgl.h`.
//!
//! All of them run on the thread that opened the window, which is the only one the game has;
//! raylib checks the names and sizes it receives.

use std::ffi::{CStr, CString, c_char, c_int, c_uchar, c_uint, c_void};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Vector2 {
    x: f32,
    y: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawImage {
    data: *mut c_void,
    width: c_int,
    height: c_int,
    mipmaps: c_int,
    format: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Texture {
    pub id: u32,
    pub width: i32,
    pub height: i32,
    mipmaps: c_int,
    format: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenderTexture {
    pub id: u32,
    pub texture: Texture,
    depth: Texture,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Shader {
    id: u32,
    locs: *mut c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AudioStream {
    buffer: *mut c_void,
    processor: *mut c_void,
    sample_rate: c_uint,
    sample_size: c_uint,
    channels: c_uint,
}

type AudioCallback = extern "C" fn(*mut c_void, c_uint);
type ButtonCallback = extern "C" fn(*mut c_void, c_int, c_int, c_int);
type RefreshCallback = extern "C" fn(*mut c_void);

const LOG_WARNING: c_int = 4;
const PIXELS_RGBA8: c_int = 7;

#[allow(non_snake_case)]
unsafe extern "C" {
    fn InitWindow(width: c_int, height: c_int, title: *const c_char);
    fn SetConfigFlags(flags: c_uint);
    fn SetWindowMinSize(width: c_int, height: c_int);
    fn CloseWindow();
    fn WindowShouldClose() -> bool;
    fn IsWindowReady() -> bool;
    fn IsWindowFocused() -> bool;
    fn IsWindowMinimized() -> bool;
    fn SetTraceLogLevel(level: c_int);
    fn SetExitKey(key: c_int);
    fn PollInputEvents();
    fn BeginDrawing();
    fn SwapScreenBuffer();
    fn EnableCursor();
    fn DisableCursor();
    fn HideCursor();
    fn ToggleBorderlessWindowed();
    fn GetKeyPressed() -> c_int;
    fn IsKeyDown(key: c_int) -> bool;
    fn GetMousePosition() -> Vector2;
    fn GetMouseDelta() -> Vector2;
    fn GetMouseWheelMove() -> f32;
    fn IsMouseButtonDown(button: c_int) -> bool;
    fn GetScreenWidth() -> c_int;
    fn GetScreenHeight() -> c_int;
    fn ClearBackground(color: Color);
    fn DrawRectangleRec(place: Rect, color: Color);
    fn DrawTexturePro(texture: Texture, source: Rect, dest: Rect, origin: Vector2, rotation: f32, tint: Color);
    fn BeginTextureMode(target: RenderTexture);
    fn EndTextureMode();
    fn LoadRenderTexture(width: c_int, height: c_int) -> RenderTexture;
    fn LoadImageFromMemory(kind: *const c_char, data: *const c_uchar, size: c_int) -> RawImage;
    fn LoadImageFromTexture(texture: Texture) -> RawImage;
    fn ImageFormat(image: *mut RawImage, format: c_int);
    fn ImageFlipVertical(image: *mut RawImage);
    fn ExportImage(image: RawImage, path: *const c_char) -> bool;
    fn UnloadImage(image: RawImage);
    fn LoadTextureFromImage(image: RawImage) -> Texture;
    fn LoadShaderFromMemory(vertex: *const c_char, fragment: *const c_char) -> Shader;
    fn IsShaderValid(shader: Shader) -> bool;

    // From GLFW, which comes inside raylib.
    fn glfwGetCurrentContext() -> *mut c_void;
    fn glfwSwapInterval(interval: c_int);
    fn glfwSetMouseButtonCallback(window: *mut c_void, callback: ButtonCallback) -> Option<ButtonCallback>;
    fn glfwSetWindowRefreshCallback(window: *mut c_void, callback: RefreshCallback) -> Option<RefreshCallback>;

    fn InitAudioDevice();
    fn IsAudioDeviceReady() -> bool;
    fn CloseAudioDevice();
    fn LoadAudioStream(rate: c_uint, size: c_uint, channels: c_uint) -> AudioStream;
    fn SetAudioStreamCallback(stream: AudioStream, callback: AudioCallback);
    fn PlayAudioStream(stream: AudioStream);

    fn rlScalef(x: f32, y: f32, z: f32);
    fn rlTranslatef(x: f32, y: f32, z: f32);
    fn rlPushMatrix();
    fn rlPopMatrix();
    fn rlSetTexture(id: c_uint);
    fn rlBegin(mode: c_int);
    fn rlEnd();
    fn rlColor4ub(r: c_uchar, g: c_uchar, b: c_uchar, a: c_uchar);
    fn rlTexCoord2f(u: f32, v: f32);
    fn rlVertex2f(x: f32, y: f32);
    fn rlDrawRenderBatchActive();
    fn rlEnableDepthTest();
    fn rlDisableDepthTest();
    fn rlEnableDepthMask();
    fn rlDisableDepthMask();
    fn rlEnableColorBlend();
    fn rlDisableColorBlend();
    fn rlEnableShader(id: c_uint);
    fn rlDisableShader();
    fn rlGetLocationUniform(id: c_uint, name: *const c_char) -> c_int;
    fn rlSetUniform(slot: c_int, value: *const c_void, kind: c_int, count: c_int);
    fn rlActiveTextureSlot(slot: c_int);
    fn rlEnableTexture(id: c_uint);
    fn rlDisableTexture();
    fn rlLoadVertexArray() -> c_uint;
    fn rlEnableVertexArray(id: c_uint) -> bool;
    fn rlDisableVertexArray();
    fn rlLoadVertexBuffer(data: *const c_void, size: c_int, dynamic: bool) -> c_uint;
    fn rlLoadVertexBufferElement(data: *const c_void, size: c_int, dynamic: bool) -> c_uint;
    fn rlSetVertexAttribute(i: c_uint, size: c_int, kind: c_int, normalized: bool, stride: c_int, offset: c_int);
    fn rlEnableVertexAttribute(i: c_uint);
    fn rlUpdateVertexBuffer(buffer: c_uint, data: *const c_void, size: c_int, offset: c_int);
    fn rlDrawVertexArray(offset: c_int, count: c_int);
    fn rlDrawVertexArrayElements(offset: c_int, count: c_int, data: *const c_void);
    fn rlUnloadShaderProgram(id: c_uint);
    fn rlUnloadTexture(id: c_uint);
    fn rlUnloadFramebuffer(id: c_uint);
    fn rlUnloadVertexArray(id: c_uint);
    fn rlUnloadVertexBuffer(id: c_uint);
    fn rlLoadFramebuffer() -> c_uint;
    fn rlLoadTextureDepth(width: c_int, height: c_int, renderbuffer: bool) -> c_uint;
    fn rlFramebufferAttach(buffer: c_uint, texture: c_uint, attachment: c_int, kind: c_int, mip: c_int);
    fn rlFramebufferComplete(buffer: c_uint) -> bool;
    fn rlEnableFramebuffer(id: c_uint);
    fn rlDisableFramebuffer();
    fn rlViewport(x: c_int, y: c_int, width: c_int, height: c_int);
    fn rlClearScreenBuffers();
    fn rlBindFramebuffer(target: c_uint, id: c_uint);
    // `rlgl.h` calls some of these widths and heights, but they go as they are to `glBlitFramebuffer`,
    // which wants the opposite corners.
    #[rustfmt::skip]
    fn rlBlitFramebuffer(
        left: c_int,
        bottom: c_int,
        right: c_int,
        top: c_int,
        to_left: c_int,
        to_bottom: c_int,
        to_right: c_int,
        to_top: c_int,
        mask: c_int,
    );
}

/// The plain calls, under Rust names.
macro_rules! calls {
    ($($(#[$note:meta])* $name:ident($($arg:ident: $kind:ty),*) $(-> $out:ty)? = $raw:ident;)*) => {
        $($(#[$note])* pub fn $name($($arg: $kind),*) $(-> $out)? {
            // SAFETY: no pointers go in, and raylib was opened by this same thread.
            unsafe { $raw($($arg),*) }
        })*
    };
}

/// Só a versão sem janela anota onde cada texto caiu, para o teste das camadas.
pub fn note_text(_: Rect, _: &str) {}

calls! {
    close_window() = CloseWindow;
    should_close() -> bool = WindowShouldClose;
    is_focused() -> bool = IsWindowFocused;
    is_minimized() -> bool = IsWindowMinimized;
    begin_drawing() = BeginDrawing;
    enable_cursor() = EnableCursor;
    disable_cursor() = DisableCursor;
    hide_cursor() = HideCursor;
    toggle_borderless() = ToggleBorderlessWindowed;
    is_key_down(key: i32) -> bool = IsKeyDown;
    is_button_down(button: i32) -> bool = IsMouseButtonDown;
    screen_width() -> i32 = GetScreenWidth;
    screen_height() -> i32 = GetScreenHeight;
    clear(color: Color) = ClearBackground;
    rectangle(place: Rect, color: Color) = DrawRectangleRec;
    begin_texture(target: RenderTexture) = BeginTextureMode;
    end_texture() = EndTextureMode;
    flush() = rlDrawRenderBatchActive;
    enable_depth_test() = rlEnableDepthTest;
    disable_depth_test() = rlDisableDepthTest;
    enable_depth_mask() = rlEnableDepthMask;
    disable_depth_mask() = rlDisableDepthMask;
    enable_blend() = rlEnableColorBlend;
    disable_blend() = rlDisableColorBlend;
    enable_program(id: u32) = rlEnableShader;
    disable_program() = rlDisableShader;
    texture_slot(slot: i32) = rlActiveTextureSlot;
    enable_texture(id: u32) = rlEnableTexture;
    disable_texture() = rlDisableTexture;
    disable_vertex_array() = rlDisableVertexArray;
    enable_framebuffer(id: u32) = rlEnableFramebuffer;
    disable_framebuffer() = rlDisableFramebuffer;
    is_framebuffer_complete(id: u32) -> bool = rlFramebufferComplete;
    viewport(x: i32, y: i32, width: i32, height: i32) = rlViewport;
    clear_buffers() = rlClearScreenBuffers;
    /// Hears the system without keeping the keys, so that it knows the window is alive.
    poll_quietly() = PollInputEvents;
    /// Until the picture that is being drawn ends.
    move_drawing(x: f32, y: f32, z: f32) = rlTranslatef;
    /// What is moved and scaled from here on goes back with `leave_place`.
    enter_place() = rlPushMatrix;
    leave_place() = rlPopMatrix;
    /// Until the picture that is being drawn ends.
    scale_drawing(x: f32, y: f32, z: f32) = rlScalef;
}

/// What is in the video memory goes away with its owner, when the graphics change.
#[derive(Clone, Copy, PartialEq)]
pub enum Owner {
    /// Lives as long as the window.
    Game,
    /// The meshes and the textures of the graphics in use.
    Look,
    /// The programs and the pictures they draw on, which depend on the quality.
    Quality,
    /// What has the shape of the window.
    Canvas,
    /// The letters and the icons, as large as the window shows them.
    Letters,
    /// A planta de papel: a folha de agora, a de antes e o "eu"; e o objeto que se lê de perto.
    Paper(u8),
    /// O painel em close: o objeto, o papel ao lado e as peças soltas.
    Panel(u8),
    /// A tela do celular: cada figura dela que ainda pode servir de novo.
    Phone(u8),
}

#[derive(Clone, Copy, PartialEq)]
enum Made {
    Program(u32),
    Texture(u32),
    /// Its depth goes with it.
    Framebuffer(u32),
    Array(u32),
    Buffer(u32),
}

/// Whose is what is made now, and everything made so far.
static MADE: Mutex<(Owner, Vec<(Owner, Made)>)> = Mutex::new((Owner::Game, Vec::new()));

fn made() -> std::sync::MutexGuard<'static, (Owner, Vec<(Owner, Made)>)> {
    MADE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn keep(what: Made) {
    let mut all = made();
    let owner = all.0;
    all.1.push((owner, what))
}

/// Quem é o dono do que se faz agora.
pub fn owner() -> Owner {
    made().0
}

/// Whatever is made in `make` belongs to this owner.
pub fn owned_by<T>(owner: Owner, make: impl FnOnce() -> T) -> T {
    let before = std::mem::replace(&mut made().0, owner);
    let out = make();
    made().0 = before;
    out
}

/// A texture that somebody else made now has the owner of the moment.
pub fn keep_texture(id: u32) {
    keep(Made::Texture(id))
}

/// Gives back everything of an owner. Nobody may use any of it again.
pub fn release(owner: Owner) {
    super::coarse::forget(owner);
    let mut all = made();
    let gone: Vec<Made> = all.1.iter().filter(|(of, _)| *of == owner).map(|(_, what)| *what).collect();
    all.1.retain(|(of, _)| *of != owner);
    drop(all);
    places().retain(|((program, _), _)| !gone.contains(&Made::Program(*program)));
    // SAFETY: only numbers that OpenGL gave, each one given back once.
    unsafe {
        rlDrawRenderBatchActive();
        for what in gone {
            match what {
                Made::Program(id) => rlUnloadShaderProgram(id),
                Made::Texture(id) => rlUnloadTexture(id),
                Made::Framebuffer(id) => rlUnloadFramebuffer(id),
                Made::Array(id) => rlUnloadVertexArray(id),
                Made::Buffer(id) => rlUnloadVertexBuffer(id),
            }
        }
    }
}

fn checked(target: RenderTexture) -> RenderTexture {
    keep(Made::Texture(target.texture.id));
    keep(Made::Framebuffer(target.id));
    target
}

pub fn render_texture(width: i32, height: i32) -> RenderTexture {
    // SAFETY: only numbers go in and out.
    checked(unsafe { LoadRenderTexture(width, height) })
}

const RESIZABLE: c_uint = 4;

/// False when there is no screen, or no OpenGL 3.3 to draw with.
pub fn open_window(width: i32, height: i32, title: &CStr) -> bool {
    // SAFETY: the title ends in zero and is only read; the window is the one just opened, and the
    // functions it calls stay valid.
    unsafe {
        SetTraceLogLevel(LOG_WARNING);
        SetConfigFlags(RESIZABLE);
        InitWindow(width, height, title.as_ptr());
        if !IsWindowReady() {
            return false;
        }
        SetWindowMinSize(320, 240);
        // Escape belongs to the menus.
        SetExitKey(0);
        let window = glfwGetCurrentContext();
        if let Some(raylib) = glfwSetMouseButtonCallback(window, on_button) {
            let _ = RAYLIB_BUTTON.set(raylib);
        }
        glfwSetWindowRefreshCallback(window, on_uncovered);
        true
    }
}

/// From now on `show` waits for the monitor, so that no picture is cut in two.
pub fn follow_monitor() {
    // SAFETY: only a number goes in, with the window open.
    unsafe { glfwSwapInterval(1) }
}

/// raylib only keeps whether a button is down now, and would miss a click shorter than a frame.
static CLICKED: AtomicBool = AtomicBool::new(false);
static UNCOVERED: AtomicBool = AtomicBool::new(false);
static RAYLIB_BUTTON: OnceLock<ButtonCallback> = OnceLock::new();

extern "C" fn on_button(window: *mut c_void, button: c_int, action: c_int, mods: c_int) {
    if button == 0 && action == 1 {
        CLICKED.store(true, Ordering::Relaxed);
    }
    if let Some(raylib) = RAYLIB_BUTTON.get() {
        raylib(window, button, action, mods);
    }
}

extern "C" fn on_uncovered(_window: *mut c_void) {
    UNCOVERED.store(true, Ordering::Relaxed);
}

/// Everything that went down since the last poll, even if it is already up again.
#[derive(Clone, Copy, Default)]
pub struct Presses {
    /// raylib keeps at most 16; the empty places are zero.
    keys: [i32; 16],
    pub click: bool,
}

impl Presses {
    #[cfg(test)]
    pub fn of(key: i32, click: bool) -> Presses {
        Presses { keys: std::array::from_fn(|i| if i == 0 { key } else { 0 }), click }
    }

    pub fn has(&self, keys: &[i32]) -> bool {
        keys.iter().any(|key| self.keys.contains(key))
    }
}

pub fn poll_input() -> Presses {
    // SAFETY: only numbers come back.
    unsafe {
        PollInputEvents();
        // Zero when there are no more.
        Presses { keys: std::array::from_fn(|_| GetKeyPressed()), click: CLICKED.swap(false, Ordering::Relaxed) }
    }
}

/// Whether part of the window was lost since the last time, for having been behind another.
pub fn was_uncovered() -> bool {
    UNCOVERED.swap(false, Ordering::Relaxed)
}

/// Shows what was drawn. Unlike `EndDrawing`, neither waits nor reads the keys: the game does both.
pub fn show() {
    // SAFETY: no pointers go in.
    unsafe {
        rlDrawRenderBatchActive();
        SwapScreenBuffer();
    }
}

/// Puts a finished picture in the window, enlarged pixel by pixel. Without a video card this takes a
/// third of the time of drawing it as a texture.
pub fn copy_to_window(from: RenderTexture, (left, top): (i32, i32), width: i32, height: i32) {
    const READ: c_uint = 0x8CA8;
    const DRAW: c_uint = 0x8CA9;
    const COLOR: c_int = 0x4000;
    // OpenGL counts from the bottom of the window.
    let bottom = screen_height() - top - height;
    // SAFETY: only numbers go in; 0 is the window.
    unsafe {
        rlDrawRenderBatchActive();
        rlBindFramebuffer(READ, from.id);
        rlBindFramebuffer(DRAW, 0);
        rlBlitFramebuffer(0, 0, from.texture.width, from.texture.height, left, bottom, left + width, bottom + height, COLOR);
        rlDisableFramebuffer();
    }
}

/// Quantos dentes a roda do mouse andou desde a última leitura: para a frente é positivo.
pub fn wheel() -> i32 {
    // SAFETY: não entra ponteiro nenhum, e a raylib foi aberta por esta mesma linha de execução.
    unsafe { GetMouseWheelMove() }.round() as i32
}

/// Where the mouse is, and how much it moved since the last poll.
pub fn mouse() -> ((f32, f32), (f32, f32)) {
    // SAFETY: plain values come back.
    let (at, moved) = unsafe { (GetMousePosition(), GetMouseDelta()) };
    ((at.x, at.y), (moved.x, moved.y))
}

/// A piece of a texture between any four corners, from the top left one and anticlockwise.
pub fn draw_warped(texture: Texture, uv: [(f32, f32); 4], at: [(f32, f32); 4], tint: Color) {
    const QUADS: c_int = 7;
    // SAFETY: only numbers go in, and the texture is alive.
    unsafe {
        rlSetTexture(texture.id);
        rlBegin(QUADS);
        rlColor4ub(tint.r, tint.g, tint.b, tint.a);
        for ((u, v), (x, y)) in uv.into_iter().zip(at) {
            rlTexCoord2f(u, v);
            rlVertex2f(x, y);
        }
        rlEnd();
        rlSetTexture(0);
    }
}

pub fn draw_texture(texture: Texture, from: Rect, to: Rect, tint: Color) {
    // As figuras pintadas em memória vão na grade grossa.
    let (texture, from, to) = super::coarse::on_grid(texture, from, to);
    // SAFETY: everything goes by value.
    unsafe { DrawTexturePro(texture, from, to, Vector2 { x: 0.0, y: 0.0 }, 0.0, tint) }
}

/// A picture in memory, four bytes for each pixel.
pub struct Image(RawImage);

impl Image {
    /// None when it is not a PNG.
    pub fn from_png(file: &[u8]) -> Option<Image> {
        // SAFETY: raylib reads `file.len()` bytes and gives back memory of its own, checked below.
        unsafe {
            let mut raw = LoadImageFromMemory(c".png".as_ptr(), file.as_ptr(), file.len() as c_int);
            if raw.data.is_null() {
                return None;
            }
            ImageFormat(&mut raw, PIXELS_RGBA8);
            Some(Image(raw))
        }
    }

    /// What a render texture shows, the right way up.
    pub fn from_render(target: RenderTexture) -> Option<Image> {
        // SAFETY: as above.
        unsafe {
            let mut raw = LoadImageFromTexture(target.texture);
            if raw.data.is_null() {
                return None;
            }
            ImageFormat(&mut raw, PIXELS_RGBA8);
            ImageFlipVertical(&mut raw);
            Some(Image(raw))
        }
    }

    pub fn width(&self) -> usize {
        self.0.width as usize
    }

    pub fn height(&self) -> usize {
        self.0.height as usize
    }

    pub fn pixels(&self) -> &[[u8; 4]] {
        // SAFETY: the format was made RGBA8, so there are exactly width * height groups of four.
        unsafe { std::slice::from_raw_parts(self.0.data.cast(), self.width() * self.height()) }
    }

    pub fn texture(&self) -> Texture {
        // SAFETY: the picture is only read, and copied to the video memory.
        let texture = unsafe { LoadTextureFromImage(self.0) };
        keep(Made::Texture(texture.id));
        texture
    }

    pub fn save(&self, path: &Path) -> bool {
        let Ok(path) = CString::new(path.as_os_str().as_encoded_bytes()) else {
            return false;
        };
        // SAFETY: the picture and the path are only read.
        unsafe { ExportImage(self.0, path.as_ptr()) }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        // SAFETY: nobody else holds this memory.
        unsafe { UnloadImage(self.0) }
    }
}

fn raw_from(pixels: &mut [[u8; 4]], width: usize) -> RawImage {
    let height = pixels.len() / width;
    assert_eq!(width * height, pixels.len());
    RawImage {
        data: pixels.as_mut_ptr().cast(),
        width: width as c_int,
        height: height as c_int,
        mipmaps: 1,
        format: PIXELS_RGBA8,
    }
}

/// A picture made by the game, as a PNG.
pub fn save_pixels(pixels: &mut [[u8; 4]], width: usize, path: &Path) -> bool {
    let raw = raw_from(pixels, width);
    let Ok(path) = CString::new(path.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    // SAFETY: the size was checked, and the picture and the path are only read.
    unsafe { ExportImage(raw, path.as_ptr()) }
}

/// A texture from pixels made by the game.
pub fn texture_from(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    let raw = raw_from(pixels, width);
    // SAFETY: the size was checked, and raylib copies the pixels to the video memory.
    let texture = unsafe { LoadTextureFromImage(raw) };
    keep(Made::Texture(texture.id));
    texture
}

/// A figura já rebaixada: cada ponto dela é um quadrado na tela.
pub fn grid_texture_from(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    let texture = texture_from(pixels, width);
    crate::high::gl::filter(texture.id, false);
    texture
}

/// Uma textura que não está na placa: só um número e um tamanho.
pub fn named(id: u32, width: i32, height: i32) -> Texture {
    Texture { id, width, height, mipmaps: 1, format: 0 }
}

/// None when the video card refuses it.
pub fn program(vertex: &CStr, fragment: &CStr) -> Option<u32> {
    // SAFETY: both texts end in zero and are only read.
    unsafe {
        let shader = LoadShaderFromMemory(vertex.as_ptr(), fragment.as_ptr());
        if !IsShaderValid(shader) {
            return None;
        }
        keep(Made::Program(shader.id));
        Some(shader.id)
    }
}

type Places = Vec<((u32, &'static CStr), i32)>;

/// Where the uniforms already asked for are: the video driver takes long to tell.
fn places() -> std::sync::MutexGuard<'static, Places> {
    static PLACES: Mutex<Places> = Mutex::new(Vec::new());
    PLACES.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Where a uniform is in a program.
pub fn uniform(program: u32, name: &'static CStr) -> i32 {
    let mut all = places();
    if let Some((_, place)) = all.iter().find(|((of, known), _)| *of == program && *known == name) {
        return *place;
    }
    // SAFETY: the name ends in zero and is only read.
    let place = unsafe { rlGetLocationUniform(program, name.as_ptr()) };
    all.push(((program, name), place));
    place
}

/// Sends as many vectors of `N` numbers as there are.
pub fn set_uniform<const N: usize>(slot: i32, values: &[[f32; N]]) {
    const { assert!(N >= 1 && N <= 4) };
    // SAFETY: raylib reads `values.len()` groups of N floats; its kinds 0 to 3 are 1 to 4 floats.
    unsafe { rlSetUniform(slot, values.as_ptr().cast(), N as c_int - 1, values.len() as c_int) }
}

pub fn set_uniform_int(slot: i32, value: i32) {
    // SAFETY: raylib reads one number.
    unsafe { rlSetUniform(slot, (&raw const value).cast(), 4, 1) }
}

/// A mesh in the video memory.
#[derive(Clone, Copy)]
pub struct GpuMesh {
    array: u32,
    count: i32,
}

/// One attribute of a vertex and how many numbers it has.
#[derive(Clone, Copy)]
pub enum Part {
    Floats(i32),
    Halves(i32),
    /// From -127 to 127, meaning -1 to 1.
    Bytes(i32),
}

/// Tells the array in use where each part of the vertices in use is.
///
/// # Safety
/// An array and a buffer of `V` must be in use.
unsafe fn point_at_parts<V>(parts: &[Part]) {
    const FLOAT: c_int = 0x1406;
    const HALF: c_int = 0x140B;
    const BYTE: c_int = 0x1400;
    // SAFETY: only numbers go in, and the caller has the array and the buffer in use.
    unsafe {
        let mut offset = 0;
        for (i, part) in parts.iter().enumerate() {
            let (count, kind, size) = match *part {
                Part::Floats(count) => (count, FLOAT, 4),
                Part::Halves(count) => (count, HALF, 2),
                Part::Bytes(count) => (count, BYTE, 1),
            };
            rlSetVertexAttribute(i as c_uint, count, kind, kind == BYTE, size_of::<V>() as c_int, offset);
            rlEnableVertexAttribute(i as c_uint);
            offset += count * size;
        }
        assert_eq!(offset as usize, size_of::<V>());
    }
}

/// `parts` tells what is in each `V`, in order.
pub fn upload<V: Copy>(vertices: &[V], indices: &[u16], parts: &[Part]) -> GpuMesh {
    // SAFETY: the sizes in bytes are those of the slices, and OpenGL copies them.
    unsafe {
        let array = rlLoadVertexArray();
        rlEnableVertexArray(array);
        let corners = rlLoadVertexBuffer(vertices.as_ptr().cast(), size_of_val(vertices) as c_int, false);
        point_at_parts::<V>(parts);
        let order = rlLoadVertexBufferElement(indices.as_ptr().cast(), size_of_val(indices) as c_int, false);
        rlDisableVertexArray();
        for what in [Made::Array(array), Made::Buffer(corners), Made::Buffer(order)] {
            keep(what)
        }
        GpuMesh { array, count: indices.len() as c_int }
    }
}

/// A mesh whose vertices change at each picture: itself and what holds them.
pub fn upload_living<V: Copy>(vertices: &[V], indices: &[u16], parts: &[Part]) -> (GpuMesh, u32) {
    let mesh = upload(vertices, indices, parts);
    // SAFETY: the sizes are those of the slice; the new vertices take the place of the first ones.
    unsafe {
        rlEnableVertexArray(mesh.array);
        let buffer = rlLoadVertexBuffer(vertices.as_ptr().cast(), size_of_val(vertices) as c_int, true);
        point_at_parts::<V>(parts);
        rlDisableVertexArray();
        keep(Made::Buffer(buffer));
        (mesh, buffer)
    }
}

/// As many vertices as `upload_living` was given.
pub fn change_vertices<V: Copy>(buffer: u32, vertices: &[V]) {
    // SAFETY: OpenGL copies the bytes of the slice.
    unsafe { rlUpdateVertexBuffer(buffer, vertices.as_ptr().cast(), size_of_val(vertices) as c_int, 0) }
}

/// As many triangles as asked, which the program places by itself.
pub fn draw_placed(vertices: i32) {
    // SAFETY: the array has no attributes, so nothing is read from memory.
    unsafe {
        rlEnableVertexArray(empty_array());
        rlDrawVertexArray(0, vertices);
        rlDisableVertexArray();
    }
}

fn empty_array() -> c_uint {
    static EMPTY: OnceLock<c_uint> = OnceLock::new();
    // SAFETY: only a number comes back.
    *EMPTY.get_or_init(|| unsafe { rlLoadVertexArray() })
}

pub fn draw_mesh(mesh: GpuMesh) {
    // SAFETY: the array was made by `upload` with that many indices.
    unsafe {
        rlEnableVertexArray(mesh.array);
        rlDrawVertexArrayElements(0, mesh.count, std::ptr::null());
    }
}

/// Three vertices that the program places by itself.
pub fn draw_triangle() {
    // SAFETY: the array has no attributes, so nothing is read from memory.
    unsafe {
        rlEnableVertexArray(empty_array());
        rlDrawVertexArray(0, 3);
        rlDisableVertexArray();
    }
}

/// A framebuffer that only keeps the depth: itself and its texture.
pub fn depth_target(size: i32) -> (u32, u32) {
    const DEPTH: c_int = 100;
    const TEXTURE: c_int = 100;
    // SAFETY: only numbers go in and out.
    unsafe {
        let buffer = rlLoadFramebuffer();
        let depth = rlLoadTextureDepth(size, size, false);
        rlEnableFramebuffer(buffer);
        rlFramebufferAttach(buffer, depth, DEPTH, TEXTURE, 0);
        rlDisableFramebuffer();
        keep(Made::Framebuffer(buffer));
        (buffer, depth)
    }
}

/// Opens the sound card with one stream of 16-bit pairs, that `feed` fills from another thread.
pub fn open_sound(rate: u32, feed: AudioCallback) -> bool {
    // SAFETY: `feed` stays valid, being a function; the stream is only closed with the card.
    unsafe {
        InitAudioDevice();
        if !IsAudioDeviceReady() {
            return false;
        }
        let stream = LoadAudioStream(rate, 16, 2);
        SetAudioStreamCallback(stream, feed);
        PlayAudioStream(stream);
        true
    }
}

pub fn close_sound() {
    // SAFETY: closes what `open_sound` opened.
    unsafe { CloseAudioDevice() }
}

/// Waits until everything asked for is drawn, by reading one pixel of a new picture.
pub fn finish() {
    static PIXEL: OnceLock<(u32, Texture, Texture)> = OnceLock::new();
    let (id, texture, depth) = *PIXEL.get_or_init(|| {
        let RenderTexture { id, texture, depth } = owned_by(Owner::Game, || render_texture(1, 1));
        (id, texture, depth)
    });
    let target = RenderTexture { id, texture, depth };
    begin_texture(target);
    clear(Color { r: 0, g: 0, b: 0, a: 255 });
    end_texture();
    drop(Image::from_render(target))
}

/// Gives the memory that is no longer used back to the system, which glibc would keep for later.
pub fn return_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn malloc_trim(pad: usize) -> c_int;
        }
        // SAFETY: only touches memory that is free.
        unsafe { malloc_trim(0) };
    }
}

/// raylib for Windows was built with a newer mingw, where this name exists without the underline.
#[cfg(windows)]
#[unsafe(no_mangle)]
unsafe extern "C" fn stat64i32(path: *const c_char, out: *mut c_void) -> c_int {
    unsafe extern "C" {
        fn _stat64i32(path: *const c_char, out: *mut c_void) -> c_int;
    }
    // SAFETY: the same function, with the same arguments.
    unsafe { _stat64i32(path, out) }
}

/// A picture to draw on whose depth is a texture too: itself, that texture, and the same picture to draw
/// on while the depth is being read.
pub fn render_texture_with_depth(width: i32, height: i32) -> (RenderTexture, u32, RenderTexture) {
    const COLOR: c_int = 0;
    const DEPTH: c_int = 100;
    const TEXTURE: c_int = 100;
    let flat = render_texture(width, height);
    let mut target = flat;
    // SAFETY: the picture was just made, and the new texture takes the place of its depth.
    unsafe {
        let depth = rlLoadTextureDepth(width, height, false);
        let buffer = rlLoadFramebuffer();
        rlEnableFramebuffer(buffer);
        rlFramebufferAttach(buffer, target.texture.id, COLOR, TEXTURE, 0);
        rlFramebufferAttach(buffer, depth, DEPTH, TEXTURE, 0);
        rlDisableFramebuffer();
        target.id = buffer;
        keep(Made::Framebuffer(buffer));
        (target, depth, flat)
    }
}
