//! O jogo sem janela: as mesmas cenas (`rust/src/game/shots_*.rs`) e medições (`measure.rs`), desenhadas aqui.

use crate::camera::Onto;
use crate::partida::Match;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::app::SubApps;
use bevy::asset::RenderAssetUsages;
use bevy::diagnostic::FrameCount;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode, PollType, TexelCopyBufferInfo, TexelCopyBufferLayout,
    TextureFormat, TextureUsages,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::render::{RenderApp, RenderSystems};
use bevy::time::TimeUpdateStrategy;
use nucleo::prelude as jogo;
use nucleo::prelude::rl;
use nucleo::prelude::{Palco, Pilot, Session};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Quadros para a luz e as sombras assentarem antes de uma foto.
const SETTLE: usize = 16;
/// Nas fotos, o que cada quadro anda no relógio, em vez do tempo que levou.
const STILL_STEP: Duration = Duration::from_nanos(16_666_667);
/// Cada foto começa num quadro múltiplo disto: o tremor e os ruídos da imagem repetem em períodos que o dividem.
const FRAME_CYCLE: u32 = 1024;

/// O Bevy inteiro, um quadro por pedido.
pub struct Studio {
    apps: SubApps,
    target: Handle<Image>,
    size: UVec2,
    settle: usize,
    still: bool,
    /// A lente de um print, no lugar da que a câmera escolheria.
    pub lens: Option<jogo::Lens>,
    /// Quantas fotos já foram pedidas, e quais tirar.
    asked: usize,
    wanted: Wanted,
    /// Segundos do processador, segundos à espera da placa, e em quantos quadros.
    spent: (f32, f32, u32, f32, f32),
}

/// `DEPLOY_FOTOS=4,9` tira só essas, pela ordem delas; `DEPLOY_PARTE=1/3`, a segunda de cada três.
enum Wanted {
    All,
    Only(Vec<usize>),
    Share(usize, usize),
}

impl Wanted {
    fn read() -> Wanted {
        if let Ok(list) = std::env::var("DEPLOY_FOTOS") {
            return Wanted::Only(list.split(',').filter_map(|n| n.trim().parse().ok()).collect());
        }
        let share = std::env::var("DEPLOY_PARTE").ok().and_then(|text| {
            let (own, all) = text.split_once('/')?;
            Some(Wanted::Share(own.parse().ok()?, all.parse().ok().filter(|all| *all > 0)?))
        });
        share.unwrap_or(Wanted::All)
    }

    fn has(&self, number: usize) -> bool {
        match self {
            Wanted::All => true,
            Wanted::Only(list) => list.contains(&number),
            Wanted::Share(own, all) => number % all == *own,
        }
    }
}

/// `DEPLOY_FILME=1`: as fotos em sequência, a 30 por segundo, com o corpo e a câmera se mexendo como no jogo. É como se
/// vê uma transição, que a foto parada pula.
pub fn filming() -> bool {
    std::env::var_os("DEPLOY_FILME").is_some()
}

impl Studio {
    /// `app` vem com os plugins, mas sem ter começado.
    pub fn open(mut app: App, size: UVec2, still: bool) -> Studio {
        let mut target = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        target.asset_usage = RenderAssetUsages::RENDER_WORLD;
        target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
        app.insert_resource(Onto(Some(target.clone())));
        if still {
            app.insert_resource(TimeUpdateStrategy::ManualDuration(STILL_STEP));
        }
        app.finish();
        app.cleanup();
        let settle = std::env::var("DEPLOY_QUADROS").ok().and_then(|n| n.parse().ok()).unwrap_or(SETTLE);
        let mut studio = Studio {
            apps: std::mem::take(app.sub_apps_mut()),
            target,
            size,
            settle,
            still,
            lens: None,
            asked: 0,
            wanted: Wanted::read(),
            spent: (0.0, 0.0, 0, 0.0, 0.0),
        };
        studio.open_up();
        studio
    }

    /// Até tudo estar pronto: as fotos não podem sair com metade das coisas.
    fn open_up(&mut self) {
        let began = Instant::now();
        while !self.apps.main.world().resource::<crate::interface::Opening>().done && began.elapsed().as_secs() < 120 {
            self.frame();
            std::thread::sleep(Duration::from_millis(5))
        }
        eprintln!("pronto em {:.1} s", began.elapsed().as_secs_f32())
    }

    fn world(&mut self) -> &mut World {
        self.apps.main.world_mut()
    }

    fn frame(&mut self) {
        let began = Instant::now();
        // O mesmo que `SubApps::update`, com um relógio em cada parte.
        self.apps.main.run_default_schedule();
        let thought = began.elapsed().as_secs_f32();
        for app in self.apps.sub_apps.values_mut() {
            app.extract(self.apps.main.world_mut());
            self.spent.3 += began.elapsed().as_secs_f32() - thought;
            app.update()
        }
        self.apps.main.world_mut().clear_trackers();
        self.spent.4 += thought;
        let made = began.elapsed();
        let device = self.apps.main.world().resource::<RenderDevice>();
        if let Err(why) = device.wgpu_device().poll(PollType::Wait { submission_index: None, timeout: None }) {
            eprintln!("deploy: a placa de vídeo não respondeu: {why}")
        }
        self.spent.0 += made.as_secs_f32();
        self.spent.1 += (began.elapsed() - made).as_secs_f32();
        self.spent.2 += 1
    }

    /// Zera o que a espera pela carga deixa diferente de uma execução para outra: o quadro, o relógio e o
    /// histórico da imagem. Sem isto, a mesma foto sai com outros pixels a cada vez.
    fn rewind(&mut self) {
        let world = self.world();
        let frame = &mut world.resource_mut::<FrameCount>().0;
        // Para a frente: o desenho guarda o número do quadro em que viu cada coisa.
        *frame = frame.wrapping_add(1).next_multiple_of(FRAME_CYCLE);
        world.insert_resource(Time::<Real>::default());
        world.insert_resource(Time::<Virtual>::default());
        world.insert_resource(Time::<()>::default());
        for mut smoothing in world.query::<&mut TemporalAntiAliasing>().iter_mut(world) {
            smoothing.reset = true
        }
    }

    /// Empresta a partida ao mundo do Bevy durante `during`.
    fn lend(&mut self, session: &mut Session, during: impl FnOnce(&mut Studio)) {
        std::mem::swap(&mut self.world().resource_mut::<Match>().session, session);
        self.world().resource_mut::<Match>().look();
        during(self);
        std::mem::swap(&mut self.world().resource_mut::<Match>().session, session)
    }

    /// Aperta F12 como o teclado faria, e espera a placa entregar o print.
    fn press_print(&mut self) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let (key_code, logical_key) = (KeyCode::F12, Key::F12);
            let window = Entity::PLACEHOLDER;
            self.world().write_message(KeyboardInput { key_code, logical_key, state, text: None, repeat: false, window });
            (0..self.settle).for_each(|_| self.frame())
        }
    }

    fn preparing(&self) -> usize {
        self.apps.main.world().resource::<crate::interface::Preparing>().0.load(Ordering::Relaxed)
    }

    /// O outro lugar ainda está sendo montado.
    fn is_making(&self) -> bool {
        self.apps.main.world().contains_resource::<crate::estoque::Making>()
    }

    fn meshes(&mut self) -> usize {
        let world = self.world();
        world.query::<(&Mesh3d, &ViewVisibility)>().iter(world).filter(|(_, seen)| seen.get()).count()
    }

    fn read_back(&self) -> Option<Vec<[u8; 4]>> {
        let render = self.apps.sub_apps.get(&bevy::app::AppLabel::intern(&RenderApp))?.world();
        let (device, queue) = (render.resource::<RenderDevice>(), render.resource::<RenderQueue>());
        let picture = render.resource::<RenderAssets<GpuImage>>().get(&self.target)?;
        let row = RenderDevice::align_copy_bytes_per_row(self.size.x as usize * 4);
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some("imagem pronta"),
            size: (row * self.size.y as usize) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            picture.texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: None },
            },
            picture.texture_descriptor.size,
        );
        queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(MapMode::Read, |_| {});
        device.wgpu_device().poll(PollType::Wait { submission_index: None, timeout: None }).ok()?;
        let bytes = slice.get_mapped_range().ok()?;
        let wide = self.size.x as usize * 4;
        Some(bytes.chunks(row).flat_map(|line| line[..wide].as_chunks::<4>().0.iter().copied()).collect())
    }
}

impl Palco for Studio {
    fn draw(&mut self, session: &mut Session) -> usize {
        self.asked += 1;
        if self.still && !self.wanted.has(self.asked) {
            return 0;
        }
        // Filmando, nada volta ao começo: cada quadro segue o anterior, como no jogo.
        let filming = self.still && filming();
        if self.still && !filming {
            self.rewind()
        }
        let mut drawn = 0;
        // Uma foto não espera o plano entrar.
        let (still, lens) = (self.still && !filming, self.lens);
        if let Some(mut chase) = self.world().get_resource_mut::<crate::terceira::Chase>() {
            chase.instant = still;
            chase.forced = lens;
        }
        self.lend(session, |studio| {
            let frames = if filming {
                2
            } else if studio.still {
                studio.settle
            } else {
                1
            };
            for _ in 0..frames {
                studio.frame()
            }
            // Um material novo ainda pode estar sendo preparado.
            let mut more = 0;
            while studio.still && (studio.preparing() > 0 || studio.is_making()) && more < 400 {
                std::thread::sleep(Duration::from_millis(5));
                studio.frame();
                more += 1
            }
            if more > 0 && !filming {
                studio.rewind();
                (0..studio.settle).for_each(|_| studio.frame())
            }
            drawn = studio.meshes();
            if studio.still && crate::contas::wanted() {
                studio.tell_floor()
            }
            if studio.still && std::env::var_os("DEPLOY_PRINTS").is_some() {
                studio.press_print()
            }
            if studio.still
                && let Some(pixels) = studio.read_back()
            {
                rl::set_picture(pixels, studio.size.x as usize)
            }
        });
        drawn
    }

    fn run(&mut self, session: &mut Session, pilot: &mut Pilot) {
        let mut last = Instant::now();
        self.spent = (0.0, 0.0, 0, 0.0, 0.0);
        // Os primeiros quadros de uma cena preparam o que só aparece nela.
        let mut warm = 60;
        loop {
            let delta = last.elapsed().as_secs_f32().min(0.1);
            last = Instant::now();
            let input = if warm > 0 { Some(jogo::Input::default()) } else { pilot.input(session, delta) };
            let Some(input) = input else { break };
            session.advance(delta, input);
            session.office.cues.clear();
            self.lend(session, |studio| studio.frame());
            if warm > 0 { warm -= 1 } else { pilot.note(last.elapsed()) }
        }
        if std::env::var_os("DEPLOY_CONTA").is_some() {
            self.tell_costs()
        }
    }
}

impl Studio {
    fn tell_floor(&mut self) {
        let label = bevy::app::AppLabel::intern(&RenderApp);
        let main = self.apps.main.world_mut();
        let render = self.apps.sub_apps.get(&label).expect("há uma placa").world();
        if self.spent.2 < 1000 {
            crate::contas::tell_stock(main, render)
        }
        crate::contas::tell_view(main, render);
        let whole = self.cost();
        let unseen = crate::contas::take_unseen(self.world());
        let count = unseen.len();
        let without = self.cost();
        crate::contas::put_back(self.world(), unseen);
        crate::contas::stop_physics(self.world(), true);
        let still = self.cost();
        crate::contas::stop_physics(self.world(), false);
        let again = self.cost();
        for (name, (wall, own)) in
            [("inteiro", whole), ("sem o que não se vê", without), ("sem física", still), ("inteiro de novo", again)]
        {
            println!("CUSTO;{name};{count};{wall:.3};{own:.3}")
        }
    }

    /// Milissegundos por quadro: do mundo à placa, e de processador em todas as linhas de execução.
    fn cost(&mut self) -> (f64, f64) {
        const FRAMES: u32 = 150;
        (0..10).for_each(|_| self.frame());
        let (made, own) = (self.spent.0, crate::contas::own_seconds());
        (0..FRAMES).for_each(|_| self.frame());
        let each = 1000.0 / f64::from(FRAMES);
        (f64::from(self.spent.0 - made) * each, (crate::contas::own_seconds() - own) * each)
    }

    /// O que cada passo do desenho custou, em média, do mais caro para o mais barato.
    fn tell_costs(&mut self) {
        let costs = self.world().resource::<bevy::diagnostic::DiagnosticsStore>();
        let mut all: Vec<(f64, String)> = costs
            .iter()
            .filter_map(|d| Some((d.average()?, d.path().as_str().to_string())))
            .filter(|(ms, name)| *ms > 0.08 && name.contains("elapsed"))
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (own, waiting, frames, copied, thought) = self.spent;
        let each = 1000.0 / frames.max(1) as f32;
        eprintln!("mundo {:.1} ms, cópia {:.1} ms", thought * each, copied * each);
        eprintln!("processador {:.1} ms, espera da placa {:.1} ms", own * each, waiting * each);
        for (ms, name) in all.into_iter().take(24) {
            eprintln!("{ms:7.2}  {name}")
        }
    }
}

/// Conta o que a placa de vídeo ainda prepara, para a abertura e para as fotos.
pub fn count_waiting(app: &mut App) {
    use bevy::render::render_resource::PipelineCache;
    let preparing = crate::interface::Preparing::default();
    app.insert_resource(preparing.clone());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.insert_resource(preparing).add_systems(
        bevy::render::Render,
        (|cache: Res<PipelineCache>, preparing: Res<crate::interface::Preparing>| {
            preparing.0.store(cache.waiting_pipelines().count(), Ordering::Relaxed)
        })
        .in_set(RenderSystems::Cleanup),
    );
}
