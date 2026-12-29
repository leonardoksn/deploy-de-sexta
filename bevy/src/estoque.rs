//! O que demora para fazer na abertura: modelos cortados e texturas pintadas, em outra linha de execução.

use crate::materiais::{Cut, Look, Pictures, cut, pictures, placed};
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::Shape;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Um pedaço de chão, parede ou vidro.
pub struct Chunk {
    pub reach: jogo::Reach,
    pub parts: Vec<Cut>,
    pub is_upstairs: bool,
}

pub struct Stock {
    pub pictures: Pictures,
    pub chunks: Vec<Chunk>,
    /// Já no lugar, e juntos por vizinhança.
    pub furniture: Vec<(bool, Cut)>,
    pub shapes: Vec<(Shape, Vec<Cut>)>,
    pub body: Body,
}

/// O corpo do vilão feito por código, com o mesmo número de pontos em todas as poses.
pub struct Body {
    pub living: jogo::Living,
    pub parts: Vec<Cut>,
    /// Onde os tiros entram, em cada pose.
    pub wounds: Vec<[jogo::Transform; 6]>,
}

impl Stock {
    pub fn make(mut plan: jogo::Plan, done: &AtomicU32) -> Stock {
        let mut show = |part: f32| done.store(part.to_bits(), Ordering::Relaxed);
        let sheet = std::thread::scope(|s| {
            let sheet = s.spawn(move || {
                jogo::Sheet::paint(&crate::interface::game_font(), &mut show).expect("a fonte do jogo faz parte do programa")
            });
            let chunks = std::mem::take(&mut plan.chunks);
            let chunks = jogo::in_parallel(chunks.len(), |i| Chunk {
                reach: chunks[i].reach,
                parts: cut(&chunks[i].mesh),
                is_upstairs: chunks[i].mesh.vertices.first().is_some_and(|v| jogo::is_upstairs(v.at)),
            });
            let furniture = jogo::in_parallel(plan.models.len(), |i| cut(&plan.models[i].mesh(jogo::RICH)));
            let furniture = gathered(&furniture, &plan.pieces);
            let props = jogo::rich_catalogue(&plan);
            let fixed = Shape::fixed();
            let shapes = jogo::in_parallel(fixed.len() + props.len(), |i| match fixed.get(i) {
                Some(shape) => (*shape, cut(&shape.build().expect("só os do catálogo não se fazem sozinhos"))),
                None => (Shape::Prop(i - fixed.len()), cut(&props[i - fixed.len()])),
            });
            let bodies = jogo::build_bodies(jogo::RICH);
            let body = Body {
                living: jogo::Living::new(&bodies).expect("os testes conferem que as poses combinam"),
                parts: cut(&bodies[0].mesh),
                wounds: bodies.iter().map(|b| b.wounds).collect(),
            };
            (sheet.join().expect("a pintura não falha"), chunks, furniture, shapes, body)
        });
        let (sheet, chunks, furniture, shapes, body) = sheet;
        let all = chunks.iter().map(|c| &c.parts).chain(shapes.iter().map(|(_, parts)| parts)).chain([&body.parts]).flatten();
        let looks: Vec<Look> = all.chain(furniture.iter().map(|(_, part)| part)).map(|part| part.look).collect();
        // As letras dos quadros mudam durante o jogo: a textura delas tem de estar pronta.
        let letters = Look::new(300 + jogo::T_FONT, [0.0; 3]);
        let pictures = pictures(&sheet, looks.into_iter().chain([letters]));
        Stock { pictures, chunks, furniture, shapes, body }
    }
}

/// Metros de lado de cada vizinhança de móveis: menor, há mais coisas para desenhar uma a uma; maior, mais do
/// que se desenha está fora da vista.
const NEAR: f32 = 9.0;

/// Os móveis não saem do lugar: os vizinhos com a mesma aparência viram uma malha só.
fn gathered(models: &[Vec<Cut>], pieces: &[jogo::Fixture]) -> Vec<(bool, Cut)> {
    let mut cells: std::collections::BTreeMap<(i32, i32), Vec<&jogo::Fixture>> = Default::default();
    for piece in pieces {
        let at = piece.at.translation;
        cells.entry(((at.x / NEAR).floor() as i32, (at.z / NEAR).floor() as i32)).or_default().push(piece)
    }
    let cells: Vec<Vec<&jogo::Fixture>> = cells.into_values().collect();
    let gather = |i: usize| {
        let mut all: Vec<Cut> = Vec::new();
        for piece in &cells[i] {
            for part in &models[piece.model] {
                let mesh = part.mesh.clone().transformed_by(placed(piece.at));
                match all.iter_mut().find(|cut| cut.look == part.look) {
                    Some(known) => known.mesh.merge(&mesh).expect("todas as malhas têm as mesmas colunas"),
                    None => all.push(Cut { look: part.look, from: Vec::new(), indices: Vec::new(), mesh }),
                }
            }
        }
        let above = cells[i].first().is_some_and(|piece| jogo::is_upstairs(piece.at.translation));
        all.into_iter().map(|cut| (above, cut)).collect::<Vec<_>>()
    };
    jogo::in_parallel(cells.len(), gather).into_iter().flatten().collect()
}

/// O estoque enquanto é feito.
#[derive(Resource)]
pub struct Making {
    work: Mutex<Option<JoinHandle<Stock>>>,
    /// De 0 a 1, em bits.
    done: Arc<AtomicU32>,
}

impl Making {
    pub fn start(plan: jogo::Plan) -> Making {
        let done = Arc::new(AtomicU32::new(0));
        let told = done.clone();
        let work = std::thread::Builder::new().stack_size(16 << 20).spawn(move || Stock::make(plan, &told));
        Making { work: Mutex::new(Some(work.expect("o sistema deixa abrir outra linha de execução"))), done }
    }

    pub fn part(&self) -> f32 {
        f32::from_bits(self.done.load(Ordering::Relaxed))
    }

    /// `None` enquanto não acaba, e depois de já entregue.
    pub fn take(&self, wait: bool) -> Option<Stock> {
        let mut held = self.work.lock().ok()?;
        held.take_if(|work| wait || work.is_finished())?.join().ok()
    }
}
