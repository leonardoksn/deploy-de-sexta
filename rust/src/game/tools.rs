//! Fotos sem ninguém no teclado: o que toda cena usa e a tabela das cenas, na ordem em que saem. Cada tema de cena está
//! num `shots_*.rs`.

use crate::gfx::rl::Image;
use crate::prelude::*;
use std::io::Write;
use std::path::Path;

/// The scenes of `shots`, in the order they are saved.
pub(super) struct Shots<'a> {
    pub(super) game: &'a mut Game,
    pub(super) folder: &'a Path,
    /// Only the names with one of these in them; all of them when there are none.
    pub(super) wanted: &'a [String],
    pub(super) all_saved: bool,
    /// Só diz os nomes, sem desenhar nem gravar.
    pub(super) listing: bool,
    /// Na lista, o grupo que ainda não teve o título escrito.
    heading: Option<&'static str>,
}

/// O nome de um grupo de cenas e quem o fotografa.
type Group = (&'static str, fn(&mut Shots<'_>));

/// A ordem é a das fotos, e `DEPLOY_FOTOS` as escolhe por ela: grupo novo entra no fim.
const OFFICE: &[Group] = &[
    ("andar", |s| s.floor()),
    ("cameras", |s| s.cameras()),
    ("paredes", |s| s.walls()),
    ("vilao", |s| s.villain()),
    ("poses", |s| s.poses()),
    ("luzes", |s| s.lights()),
    ("truques", |s| s.tricks()),
    ("avisos", |s| s.warnings()),
    ("armas", |s| s.arms()),
    ("panos", |s| s.cloths()),
    ("golpe", |s| s.blow()),
    ("crescimento", |s| s.growth()),
    ("noite", |s| s.night()),
    ("noite-com-ele", |s| s.night_with_him()),
    ("finais", |s| s.endings()),
    ("planta", |s| s.plan()),
    ("celular", |s| s.phone()),
    ("movimentos", |s| s.movements()),
    ("paineis", |s| s.puzzles()),
    ("inventario", |s| s.inventory()),
    ("salas-fechadas", |s| s.close_rooms()),
    ("pisca", |s| s.flicker()),
    ("celular-guardado", |s| s.phone_away()),
    ("busca", |s| s.search()),
    ("menus", |s| s.menus()),
    ("de-longe", |s| s.far_away()),
    ("gestos", |s| s.gestures()),
    ("primeiros-socorros", |s| s.first_aid()),
    ("alcances", |s| s.reaches()),
    ("salas", |s| s.rooms()),
    ("salvar", |s| s.saving()),
    ("trancas", |s| s.locks()),
    ("pe-de-cabra", |s| s.pry_places()),
    ("curativos", |s| s.bandage_stacks()),
    ("crachas", |s| s.badge_doors()),
    ("exames", |s| s.evidence()),
    ("acabamento", |s| s.finishing()),
    ("varredura", |s| s.sweep()),
    ("cintila", |s| s.shimmer()),
    ("acoes", |s| s.acts()),
    ("sinais", |s| s.signals()),
    ("armarios", |s| s.cupboards()),
    ("golpes", |s| s.strikes()),
    ("golpes-novos", |s| s.blows()),
    ("tiras", |s| s.strips()),
    ("parado", |s| s.standing()),
    ("escada", |s| s.stairs()),
    ("ato-1", |s| s.first_act()),
    ("maquina-velha", |s| s.old_machine()),
    ("cenas-do-ato", |s| s.act_scenes()),
    ("susto", |s| s.badge_scare()),
    ("chefe", |s| s.boss()),
    ("descida", |s| s.descent()),
    ("cartuchos", |s| s.round_stacks()),
    ("luta", |s| s.duel()),
    ("mira-livre", |s| s.free_aim()),
];

const TRAINING: &[Group] = &[("treino", |s| s.training()), ("golpes", |s| s.crowbar_blows()), ("bloqueio", |s| s.blocking()), ("barra", |s| s.carrying())];

const MARKET: &[Group] = &[
    ("mercado", |s| s.market()),
    ("pe-de-cabra", |s| s.pry_places()),
    ("passos", |s| s.market_steps()),
    ("troca", |s| s.change_of_place()),
];

impl Shots<'_> {
    pub(super) fn save(&mut self, name: &str) {
        if !self.wanted.is_empty() && !self.wanted.iter().any(|part| name.contains(part.as_str())) {
            return;
        }
        if self.listing {
            return self.tell(name);
        }
        self.game.draw();
        let path = self.folder.join(name).with_extension("png");
        let saved = Image::from_render(self.game.renderer.screen).is_some_and(|image| image.save(&path));
        eprintln!("{name}: {} malhas, salvo = {saved}", self.game.renderer.drawn);
        self.all_saved &= saved;
    }

    /// Uma linha da lista. Quem lê pode fechar a saída antes do fim (`| head`): não é erro.
    pub(super) fn tell(&mut self, name: &str) {
        let mut out = std::io::stdout().lock();
        if let Some(group) = self.heading.take() {
            let _ = writeln!(out, "# {group}");
        }
        let _ = writeln!(out, "{name}");
    }

    /// Se um grupo que só sai quando pedido deve rodar. A lista sem filtro mostra todos.
    pub(super) fn asked(&self, part: &str) -> bool {
        (self.listing && self.wanted.is_empty()) || self.wanted.iter().any(|wanted| wanted.contains(part))
    }

    pub(super) fn session(&mut self) -> &mut Session {
        &mut self.game.session
    }

    pub(super) fn office(&mut self) -> &mut Office {
        &mut self.game.session.office
    }

    /// Puts the player somewhere looking at a point, in a fresh attempt.
    pub(super) fn pose(&mut self, at: Vec3, look: Vec3, torch: bool) {
        self.session().start_attempt();
        self.office().player.at = at;
        self.look(look);
        if torch {
            self.office().player.battery.toggle();
        }
        self.office().player.flicker = 1.0;
    }

    pub(super) fn look(&mut self, at: Vec3) {
        let controls = Bot::look_at(self.office(), at);
        self.office().tick(TICK, controls);
    }

    pub(super) fn wait(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.office().tick(TICK, Controls::default());
        }
    }

    pub(super) fn walk_and_save(&mut self, name: &str, goals: &[Vec3], every: usize, run: bool) {
        let mut bot = Bot::default();
        let mut ticks = 0;
        for goal in goals {
            for _ in 0..1500 {
                if ticks % every == 0 {
                    self.session().hud = Hud::default();
                    self.save(&format!("{name}-{:02}", ticks / every))
                }
                let o = self.office();
                if Bot::is_at(o, *goal) || !o.running || o.downed.is_some() {
                    break;
                }
                o.grace = 1.0;
                let controls = bot.walk_to(o, *goal, run, TICK);
                o.tick(TICK, controls);
                ticks += 1
            }
        }
    }

    /// Puts on the screen what the simulation has just told.
    pub(super) fn pass_cues(&mut self) {
        self.session().take_cues();
    }
}

impl Game {
    /// False when one of them could not be saved.
    pub fn shots(&mut self, folder: &Path, wanted: &[String]) -> bool {
        self.run_shots(folder, wanted, false)
    }

    /// Uma foto da partida como está, sem cena: a de um print reaberto.
    pub fn shot_as_it_is(&mut self, folder: &Path, name: &str) -> bool {
        let mut shots = Shots { game: self, folder, wanted: &[], all_saved: true, listing: false, heading: None };
        shots.save(name);
        shots.all_saved
    }

    /// Escreve os nomes que `shots` gravaria, sob o grupo de cada um: a mesma simulação, sem desenhar.
    pub fn list_shots(&mut self, wanted: &[String]) {
        self.run_shots(Path::new(""), wanted, true);
    }

    fn run_shots(&mut self, folder: &Path, wanted: &[String], listing: bool) -> bool {
        let mut shots = Shots { game: self, folder, wanted, all_saved: true, listing, heading: None };
        let groups = match shots.office() {
            o if o.training.is_some() => TRAINING,
            o if o.map == Map::Market => MARKET,
            _ => OFFICE,
        };
        for &(group, take) in groups {
            shots.heading = Some(group);
            take(&mut shots)
        }
        shots.all_saved
    }
}
