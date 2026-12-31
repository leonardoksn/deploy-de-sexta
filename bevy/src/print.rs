//! F12 grava a tela num PNG e, ao lado dele, um texto com o estado da partida e um `.save` que a reabre (`print_file.rs`,
//! no núcleo). Não pausa nem mexe nela.

use crate::camera::Onto;
use crate::partida::Match;
use crate::terceira::Chase;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::PrimaryWindow;
use nucleo::prelude as jogo;
use std::path::{Path, PathBuf};

/// Quanto o aviso fica na tela, em segundos.
const NOTICE: f32 = 2.0;

/// Onde os prints ficam; `None` se não há onde.
#[derive(Resource)]
pub struct Folder(pub Option<PathBuf>);

/// O aviso na tela. Some quando se pede outro print, para nunca sair dentro dele.
#[derive(Resource, Default)]
pub struct Notice {
    pub text: &'static str,
    pub left: f32,
}

/// `prints/` na pasta das opções e da partida salva.
pub fn folder_beside(settings: &Path) -> PathBuf {
    settings.with_file_name("prints")
}

/// Grava o texto e o salvamento, e diz onde o PNG vai, sem passar por cima de um print do mesmo segundo.
fn write_report(folder: &Path, name: &str, report: &str, save: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let free = (1..)
        .map(|n| if n == 1 { name.to_string() } else { format!("{name}_{n}") })
        .find(|name| !folder.join(name).with_extension("txt").exists())
        .unwrap_or_default();
    let path = folder.join(free);
    std::fs::write(path.with_extension("txt"), report)?;
    std::fs::write(path.with_extension(jogo::PRINT_SAVE), save)?;
    Ok(path.with_extension("png"))
}

pub fn take(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    now: Res<Match>,
    folder: Res<Folder>,
    onto: Res<Onto>,
    mut notice: ResMut<Notice>,
    mut pace: Local<f32>,
    chase: Option<Res<Chase>>,
    window: Query<&Window, With<PrimaryWindow>>,
) {
    let delta = time.delta_secs();
    // A média do último meio segundo, mais ou menos.
    *pace = if *pace == 0.0 { delta } else { *pace + (delta - *pace) * 0.05 };
    notice.left = (notice.left - delta).max(0.0);
    if !keys.just_pressed(KeyCode::F12) {
        return;
    }
    notice.left = 0.0;
    let report = jogo::state_report(&now.session, if *pace > 0.0 { pace.recip() } else { 0.0 });
    let seen = jogo::Seen {
        lens: chase.as_deref().and_then(Chase::lens),
        own: chase.as_deref().and_then(|chase| chase.own).map(|own| [own.yaw, own.pitch]),
        window: window.iter().next().map(|w| [w.physical_width() as usize, w.physical_height() as usize]),
    };
    let save = jogo::print_save(&now.session, &seen);
    let written = folder.0.as_deref().map(|f| write_report(f, &jogo::print_name(jogo::local_time()), &report, &save));
    let path = match written {
        Some(Ok(path)) => path,
        other => {
            if let Some(Err(why)) = other {
                eprintln!("deploy: não consegui gravar o print: {why}")
            }
            *notice = Notice { text: "Não consegui gravar o print", left: NOTICE };
            return;
        }
    };
    let screen = onto.0.clone().map_or_else(Screenshot::primary_window, Screenshot::image);
    commands.spawn(screen).observe(move |shot: On<ScreenshotCaptured>, mut notice: ResMut<Notice>| {
        let (image, path) = (shot.image.clone(), path.clone());
        // Fora do quadro: comprimir a imagem levaria alguns deles.
        std::thread::spawn(move || {
            let saved = image.try_into_dynamic().map_err(|why| why.to_string());
            if let Err(why) = saved.and_then(|picture| picture.to_rgb8().save(&path).map_err(|why| why.to_string())) {
                eprintln!("deploy: não consegui gravar {}: {why}", path.display())
            }
        });
        *notice = Notice { text: "Print salvo", left: NOTICE };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_stay_beside_the_options_and_never_over_one_another() {
        assert_eq!(folder_beside(Path::new("/a/jogo/settings.cfg")), Path::new("/a/jogo/prints"));
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/prints-do-teste");
        let _ = std::fs::remove_dir_all(&folder);
        for expected in ["print-x.png", "print-x_2.png"] {
            let png = write_report(&folder, "print-x", "zona: depósito\n", "version=8\n").unwrap();
            assert_eq!(png, folder.join(expected));
            assert_eq!(std::fs::read_to_string(png.with_extension("txt")).unwrap(), "zona: depósito\n");
            assert_eq!(std::fs::read_to_string(png.with_extension("save")).unwrap(), "version=8\n");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
