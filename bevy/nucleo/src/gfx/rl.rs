//! Ocupa o lugar de `rust/src/gfx/rl.rs`, com as poucas funções dela que as telas do jogo usam, mas sem
//! raylib: o que se manda desenhar em duas dimensões fica anotado em folhas, para quem tiver a placa de vídeo.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Texture {
    pub id: u32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RenderTexture {
    pub id: u32,
    pub texture: Texture,
}

/// Só para `packed.rs`, que diz do que é feito um vértice.
#[derive(Clone, Copy)]
pub enum Part {
    Floats(i32),
    Halves(i32),
    Bytes(i32),
}

/// O que cobre um retângulo anotado.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cover {
    Plain,
    /// Uma figura inteira, ou parte dela, em pixels.
    Picture(u32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub cover: Cover,
    pub from: Rect,
    pub to: Rect,
    pub color: Color,
}

/// A folha da tela. As outras têm o número da textura em que seriam pintadas.
pub const SCREEN_PAGE: u32 = 0;

/// De quem é uma figura: ela some junto com o dono.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Owner {
    #[default]
    Game,
    /// As letras e as figuras pequenas, do tamanho em que a janela as mostra.
    Letters,
    /// A planta de papel: a folha de agora, a de antes e o "eu"; e o objeto que se lê de perto.
    Paper(u8),
    /// O painel em close: o objeto, o papel ao lado e as peças soltas.
    Panel(u8),
    /// A tela do celular: cada figura dela que ainda pode servir de novo.
    Phone(u8),
}

/// Uma figura feita pelas telas, para quem desenha mandar à placa.
pub struct Picture {
    pub id: u32,
    pub width: usize,
    pub pixels: Vec<[u8; 4]>,
    /// Sem filtro nenhum ao ampliar.
    pub coarse: bool,
}

/// O tamanho e o lugar do que se desenha agora: `(tamanho, direita, baixo)`.
type Place = (f32, f32, f32);
const HERE: Place = (1.0, 0.0, 0.0);

struct Notebook {
    last_id: u32,
    page: u32,
    owner: Owner,
    owned: Vec<(Owner, u32)>,
    made: Vec<Picture>,
    gone: Vec<u32>,
    place: Place,
    places: Vec<Place>,
    window: (i32, i32),
    pages: HashMap<u32, Vec<Mark>>,
    /// A última imagem pronta, para as fotos.
    picture: Option<(Vec<[u8; 4]>, usize)>,
}

impl Default for Notebook {
    fn default() -> Notebook {
        Notebook {
            last_id: 0,
            page: SCREEN_PAGE,
            owner: Owner::Game,
            owned: Vec::new(),
            made: Vec::new(),
            gone: Vec::new(),
            place: HERE,
            places: Vec::new(),
            window: (320, 240),
            pages: HashMap::new(),
            picture: None,
        }
    }
}

thread_local! {
    static NOTEBOOK: RefCell<Notebook> = RefCell::default();
}

fn note<T>(change: impl FnOnce(&mut Notebook) -> T) -> T {
    NOTEBOOK.with_borrow_mut(change)
}

fn new_id() -> u32 {
    note(|n| {
        n.last_id += 1;
        n.last_id
    })
}

fn mark(mark: Mark) {
    note(|n| {
        let ((size, right, down), to) = (n.place, mark.to);
        let to = Rect { x: to.x * size + right, y: to.y * size + down, width: to.width * size, height: to.height * size };
        n.pages.entry(n.page).or_default().push(Mark { to, ..mark })
    })
}

/// O que se anota até `leave_place` muda de lugar com `move_drawing` e de tamanho com `scale_drawing`.
pub fn enter_place() {
    note(|n| n.places.push(n.place))
}

pub fn leave_place() {
    note(|n| n.place = n.places.pop().unwrap_or(HERE))
}

pub fn move_drawing(x: f32, y: f32, _: f32) {
    note(|n| {
        let (size, right, down) = n.place;
        n.place = (size, right + x * size, down + y * size)
    })
}

/// As telas aumentam igual para os dois lados.
pub fn scale_drawing(x: f32, _: f32, _: f32) {
    note(|n| n.place.0 *= x)
}

/// Onde cada texto caiu, em cada folha: para o teste das camadas.
#[cfg(test)]
pub struct Told {
    pub page: u32,
    pub to: Rect,
    pub text: String,
}

#[cfg(test)]
thread_local! {
    static TOLD: RefCell<Vec<Told>> = RefCell::default();
}

#[cfg(test)]
pub fn take_told() -> Vec<Told> {
    TOLD.with_borrow_mut(std::mem::take)
}

pub fn note_text(to: Rect, text: &str) {
    #[cfg(test)]
    note(|n| {
        let (size, right, down) = n.place;
        let to = Rect { x: to.x * size + right, y: to.y * size + down, width: to.width * size, height: to.height * size };
        TOLD.with_borrow_mut(|told| told.push(Told { page: n.page, to, text: text.to_string() }))
    });
    #[cfg(not(test))]
    let _ = (to, text);
}

pub fn rectangle(to: Rect, color: Color) {
    mark(Mark { cover: Cover::Plain, from: Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, to, color })
}

/// O tamanho da janela, dito por quem a abriu.
pub fn set_window_size(width: f32, height: f32) {
    note(|n| n.window = (width as i32, height as i32))
}

pub fn screen_width() -> i32 {
    note(|n| n.window.0)
}

pub fn screen_height() -> i32 {
    note(|n| n.window.1)
}

pub fn owned_by<T>(owner: Owner, make: impl FnOnce() -> T) -> T {
    let before = note(|n| std::mem::replace(&mut n.owner, owner));
    let out = make();
    note(|n| n.owner = before);
    out
}

/// Quem é o dono do que se faz agora.
pub fn owner() -> Owner {
    note(|n| n.owner)
}

/// Ninguém mais pode usar o que era deste dono.
pub fn release(owner: Owner) {
    super::coarse::forget(owner);
    note(|n| {
        let gone: Vec<u32> = n.owned.iter().filter(|(of, _)| *of == owner).map(|(_, id)| *id).collect();
        n.owned.retain(|(of, _)| *of != owner);
        n.made.retain(|picture| !gone.contains(&picture.id));
        n.gone.extend(gone)
    })
}

/// As figuras novas e as que já não servem, desde a última vez.
pub fn take_pictures() -> (Vec<Picture>, Vec<u32>) {
    note(|n| (std::mem::take(&mut n.made), std::mem::take(&mut n.gone)))
}

/// Estas a raylib faz na janela; aqui a janela é de quem usa este pacote.
pub fn begin_drawing() {}
pub fn show() {}
pub fn flush() {}
pub fn poll_quietly() {}
pub fn clear(_: Color) {}

/// O que foi anotado em uma folha, que fica em branco.
pub fn take_page(page: u32) -> Vec<Mark> {
    note(|n| n.pages.remove(&page)).unwrap_or_default()
}

pub fn begin_texture(target: RenderTexture) {
    note(|n| {
        n.page = target.id;
        n.place = HERE;
        n.places.clear();
        n.pages.remove(&target.id);
    })
}

pub fn end_texture() {
    note(|n| {
        n.page = SCREEN_PAGE;
        n.place = HERE;
        n.places.clear()
    })
}

pub fn render_texture(width: i32, height: i32) -> RenderTexture {
    let id = new_id();
    RenderTexture { id, texture: Texture { id, width, height } }
}

pub fn draw_texture(texture: Texture, from: Rect, to: Rect, tint: Color) {
    // As figuras pintadas em memória vão na grade grossa.
    let (texture, from, to) = super::coarse::on_grid(texture, from, to);
    mark(Mark { cover: Cover::Picture(texture.id), from, to, color: tint })
}

/// A tela do celular em movimento: no Bevy ela é uma face do aparelho, em três dimensões.
pub fn draw_warped(_: Texture, _: [(f32, f32); 4], _: [(f32, f32); 4], _: Color) {}

pub fn texture_from(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    made_of(pixels, width, false)
}

/// A figura já rebaixada: cada ponto dela é um quadrado na tela.
pub fn grid_texture_from(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    made_of(pixels, width, true)
}

/// Uma textura que não está na placa: só um número e um tamanho.
pub fn named(id: u32, width: i32, height: i32) -> Texture {
    Texture { id, width, height }
}

fn made_of(pixels: &[[u8; 4]], width: usize, coarse: bool) -> Texture {
    let id = new_id();
    note(|n| {
        n.owned.push((n.owner, id));
        n.made.push(Picture { id, width, pixels: pixels.to_vec(), coarse })
    });
    Texture { id, width: width as i32, height: (pixels.len() / width) as i32 }
}

/// Uma figura em memória.
pub struct Image {
    width: usize,
    pixels: Vec<[u8; 4]>,
}

impl Image {
    /// `None` se não for um PNG de oito bits por cor.
    pub fn from_png(file: &[u8]) -> Option<Image> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().ok()?;
        let mut data = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut data).ok()?;
        let data = &data[..info.buffer_size()];
        let pixels = match info.color_type {
            png::ColorType::Rgba => data.as_chunks::<4>().0.to_vec(),
            png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().map(|[g, a]| [*g, *g, *g, *a]).collect(),
            _ => return None,
        };
        Some(Image { width: info.width as usize, pixels })
    }

    /// A última imagem que o motor entregou por `set_picture`.
    pub fn from_render(_: RenderTexture) -> Option<Image> {
        note(|n| n.picture.take()).map(|(pixels, width)| Image { width, pixels })
    }

    pub fn texture(&self) -> Texture {
        texture_from(&mut self.pixels.clone(), self.width)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.pixels.len() / self.width
    }

    pub fn pixels(&self) -> &[[u8; 4]] {
        &self.pixels
    }

    pub fn save(&self, path: &Path) -> bool {
        let Ok(file) = std::fs::File::create(path) else { return false };
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width as u32, self.height() as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let solid: Vec<u8> = self.pixels.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
        encoder.write_header().and_then(|mut w| w.write_image_data(&solid)).is_ok()
    }
}

/// Entrega a imagem pronta a quem tira as fotos.
pub fn set_picture(pixels: Vec<[u8; 4]>, width: usize) {
    note(|n| n.picture = Some((pixels, width)))
}

/// Enche o som pedido pela placa: tantos pares de amostras de 16 bits.
pub type Feed = extern "C" fn(*mut c_void, u32);
/// Abre a placa na frequência pedida, ou diz que não dá.
pub type Opener = fn(u32, Feed) -> bool;

static SOUND_CARD: Mutex<Option<Opener>> = Mutex::new(None);

/// Sem isto antes de `Audio::new`, o jogo fica mudo.
pub fn set_sound_card(open: Opener) {
    *SOUND_CARD.lock().unwrap_or_else(|held| held.into_inner()) = Some(open)
}

pub fn open_sound(rate: u32, feed: Feed) -> bool {
    let open = *SOUND_CARD.lock().unwrap_or_else(|held| held.into_inner());
    open.is_some_and(|open| open(rate, feed))
}

/// Quem abriu a placa a fecha ao sair.
pub fn close_sound() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_inside_another_adds_up_and_goes_away() {
        let one = Rect { x: 1.0, y: 1.0, width: 1.0, height: 1.0 };
        let white = Color { r: 255, g: 255, b: 255, a: 255 };
        scale_drawing(2.0, 2.0, 1.0);
        enter_place();
        move_drawing(10.0, 5.0, 0.0);
        rectangle(one, white);
        leave_place();
        rectangle(one, white);
        end_texture();
        let at: Vec<(f32, f32, f32)> = take_page(SCREEN_PAGE).iter().map(|m| (m.to.x, m.to.y, m.to.width)).collect();
        assert_eq!(at, [(22.0, 12.0, 2.0), (2.0, 2.0, 2.0)])
    }

    #[test]
    fn a_picture_goes_away_with_its_owner() {
        let kept = texture_from(&mut [[0; 4]; 4], 2);
        let lent = owned_by(Owner::Letters, || texture_from(&mut [[0; 4]; 4], 2));
        assert!(take_pictures().0.iter().map(|p| p.id).eq([kept.id, lent.id]));
        release(Owner::Letters);
        assert_eq!(take_pictures().1, [lent.id])
    }
}
