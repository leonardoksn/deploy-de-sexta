//! The names live in one file: whoever changes it changes the whole game.

use crate::prelude::*;
use std::path::Path;

#[test]
fn names_the_file_overrides_only_what_it_has() {
    let n = Names::parse("# comentário\ngerente = Fulano\nempresa=\nlixo\ndesconhecida=1\n sistema_deploy=Beltrano = 2\n");
    let normal = Names::parse("");
    assert!(n.manager == "Fulano" && n.deploy_system == "Beltrano = 2");
    assert!(n == Names { manager: n.manager.clone(), deploy_system: n.deploy_system.clone(), ..normal.clone() });
}

#[test]
fn names_the_old_key_of_the_villain_still_works() {
    assert!(Names::parse("gerente = Fulano").manager == "Fulano");
    assert!(Names::parse("vilao = Sicrano\njogador = Zé").player == "Zé");
}

#[test]
fn names_the_file_may_come_from_any_editor() {
    let expected = "empresa = Ação – João\ngerente = Zoé\n";
    let marked = [b"\xEF\xBB\xBF", expected.as_bytes()].concat();
    let ansi = b"empresa = A\xE7\xE3o \x96 Jo\xE3o\ngerente = Zo\xE9\n";
    for file in [expected.as_bytes(), marked.as_slice(), ansi] {
        assert_eq!(decode_names(file), expected);
        let n = Names::parse(&decode_names(file));
        assert!(n.company == "Ação – João" && n.manager == "Zoé");
    }
}

#[test]
fn names_none_is_missing_from_the_file_of_the_program() {
    let n = Names::parse("");
    let all = [&n.company, &n.company_long, &n.manager, &n.player, &n.deploy_system, &n.meetings, &n.access];
    assert!(all.into_iter().all(|name| !name.is_empty()));
}

/// Every text the game may show, after playing every sabotage.
fn all_texts() -> String {
    let mut o = joined_office(3, false);
    let mut all = format!("{}|{}|{}", board_texts(&o), subtitles(&o), o.objective());
    for job in JOBS {
        all += &format!("|{}", o.job_status(job));
        o.finish_job(job);
        all += &format!("|{}|{}", o.job_status(job), board_texts(&o));
    }
    all += &format!("|{}|{}", o.objective(), victory_summary());
    for pool in every_pool() {
        all += &format!("|{}|{}", name_of(pool), lines_of(pool).join("|"));
    }
    for cue in &o.cues {
        if let Cue::Message { sender, text, .. } = cue {
            all += &format!("|{sender}: {text}");
        }
    }
    all
}

/// The names are set once for the whole program, so another one is opened with others.
#[test]
fn names_changing_them_changes_every_text() {
    const CHANGED: &str = "DEPLOY_TEST_NAMES";
    let normal = Names::parse("");
    let people = [&normal.manager, &normal.player];
    if std::env::var_os(CHANGED).is_none() {
        let text = all_texts();
        for name in people {
            assert!(text.contains(name.as_str()), "{name}");
        }
        let program = std::env::current_exe().unwrap();
        let test = ["--exact", "names_tests::names_changing_them_changes_every_text"];
        let run = std::process::Command::new(program).args(test).env(CHANGED, "1").output().unwrap();
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let keys = ["vilao", "jogador"];
    use_names(&keys.map(|key| format!("{key}=X{key}")).join("\n"));
    let text = all_texts();
    for name in people {
        assert!(!text.contains(name.as_str()), "{name}");
    }
    for key in keys {
        assert!(text.contains(&format!("X{key}")), "{key}");
    }
}

/// So that no text escapes the file.
#[test]
fn names_nothing_else_spells_them_out() {
    let normal = Names::parse("");
    let names: Vec<&String> = vec![&normal.manager, &normal.player, &normal.company, &normal.deploy_system];
    let mut count = 0;
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let file = path.to_string_lossy().into_owned();
            if !file.ends_with(".rs") || file.ends_with("_tests.rs") {
                continue;
            }
            count += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            // Only what may be shown: between quotes, in lines that are not comments.
            for line in text.lines().filter(|line| !line.trim_start().starts_with("//")) {
                for quoted in line.split('"').skip(1).step_by(2) {
                    assert!(!names.iter().any(|name| quoted.contains(name.as_str())), "{}: {line}", path.display());
                }
            }
        }
    }
    assert!(count > 40);
}
