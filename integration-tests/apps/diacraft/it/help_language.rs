//! The page of `diacraft --help` in another language: the built program, which prints the page and ends with no window, with a folder of made-up catalogs whose
//! rows are those of the list and whose words are the English behind a mark (`zzde`).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_desktop::args::usage;

const BIN: &str = env!("CARGO_BIN_EXE_diacraft");

/// A folder for `DIACRAFT_I18N_DIR` with a German catalog that translates every row of the help, removed on drop.
struct Catalogs(PathBuf);

impl Catalogs {
    fn new() -> Catalogs {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-help-language-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let list = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n/app/source.tsv")).unwrap();
        let rows: Vec<&str> = list.lines().filter_map(|line| line.strip_prefix("cli\t")).filter_map(|rest| rest.split('\t').next()).collect();
        assert!(rows.len() > 50, "{}", rows.len());
        std::fs::create_dir_all(dir.join("de")).unwrap();
        let catalog: String = rows.iter().map(|english| format!("cli\t{english}\tzzde {english}\n")).collect();
        std::fs::write(dir.join("de/diacraft.tsv"), catalog).unwrap();
        Catalogs(dir)
    }

    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Catalogs {
    fn drop(&mut self) {
        // Litter in a scratch folder is harmless.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What `diacraft ARGS` prints, with no settings and none of the variables of the shell that could choose a language.
fn help(args: &[&str], env: &[(&str, &str)]) -> String {
    let mut command = Command::new(BIN);
    command.args(args).env("DIACRAFT_NO_PREFS", "1");
    for variable in ["DIACRAFT_LANG", "DIACRAFT_I18N_DIR", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG", "RUST_LOG"] {
        command.env_remove(variable);
    }
    let out = command.envs(env.iter().copied()).output().unwrap();
    assert!(out.status.success(), "{args:?} {env:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_page_of_the_window_program_is_in_the_language_asked_for() {
    let catalogs = Catalogs::new();
    let folder = [("DIACRAFT_I18N_DIR", catalogs.path())];
    assert_eq!(help(&["--help"], &[]), usage::plain());
    let german = help(&["--help", "--lang", "de"], &folder);
    assert!(german.contains("zzde") && german.lines().all(|line| line.chars().count() <= 100), "{german}");
    for name in ["diacraft [options] [FILE]", "--control <port>", "--lang <code>", "DIACRAFT_LANG", "DIACRAFT_I18N_DIR", "--reset-graphics"] {
        assert!(german.contains(name), "{name}: {german}");
    }
    assert_eq!(help(&["--lang=de", "-h"], &folder), german);
    assert_eq!(help(&["--help"], &[("DIACRAFT_I18N_DIR", catalogs.path()), ("DIACRAFT_LANG", "de")]), german);
    assert_eq!(help(&["--help", "--lang", "en"], &[("DIACRAFT_I18N_DIR", catalogs.path()), ("DIACRAFT_LANG", "de")]), usage::plain());
    // A code that is not offered, or none, leaves the page English: help wins over every mistake.
    assert_eq!(help(&["--help", "--lang", "xx"], &folder), usage::plain());
    assert_eq!(help(&["--help", "--lang"], &folder), usage::plain());
    // The catalog built in has the rows of the page too.
    let built_in = help(&["--help", "--lang", "de"], &[]);
    assert!(built_in != usage::plain() && built_in.contains("diacraft [options] [FILE]") && !built_in.contains("zzde"), "{built_in}");
}

/// With nothing asked for, the system's languages decide, which are Linux's variables here.
#[cfg(target_os = "linux")]
#[test]
fn the_page_of_the_window_program_follows_the_system() {
    let catalogs = Catalogs::new();
    let german = help(&["--help"], &[("DIACRAFT_I18N_DIR", catalogs.path()), ("LC_ALL", "de_DE.UTF-8")]);
    assert!(german.contains("zzde"), "{german}");
}
