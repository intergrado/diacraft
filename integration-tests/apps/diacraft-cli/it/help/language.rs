//! The help in another language, and everything a program reads, which stays as it is: the built `diacraft-cli` with a folder of made-up catalogs, whose rows are
//! those of the list and whose words are the English behind a mark of the language (`zzde`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use diacraft_testkit::package::{PageSpec, VsdxBuilder};

use crate::{BIN, TempDir, s, text};

/// The languages the made-up catalogs are written in.
const CODES: [&str; 4] = ["da", "de", "fr", "sv"];

/// Every variable of the shell the tests run in that could choose a language or settings: a run has none of them but those it is given.
const CHOOSING: [&str; 9] =
    ["DIACRAFT_LANG", "DIACRAFT_I18N_DIR", "DIACRAFT_CONFIG_DIR", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG", "RUST_LOG", "NO_COLOR"];

/// Runs the binary with `args` and the variables `env`, with no settings (unless `env` names a folder of them) and nothing that forces colour.
fn run(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(BIN);
    command.args(args).env_remove("CLICOLOR_FORCE");
    for variable in CHOOSING {
        command.env_remove(variable);
    }
    command.env_remove("DIACRAFT_NO_PREFS");
    if !env.iter().any(|(name, _)| *name == "DIACRAFT_CONFIG_DIR") {
        command.env("DIACRAFT_NO_PREFS", "1");
    }
    command.envs(env.iter().copied()).output().unwrap()
}

/// A folder for `DIACRAFT_I18N_DIR` with a catalog of each of [`CODES`] that translates every row of the help.
fn catalogs(dir: &TempDir) -> PathBuf {
    let list = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n/app/source.tsv")).unwrap();
    let rows: Vec<&str> = list.lines().filter_map(|line| line.strip_prefix("cli\t")).filter_map(|rest| rest.split('\t').next()).collect();
    assert!(rows.len() > 50, "{}", rows.len());
    let folder = dir.path("i18n");
    for code in CODES {
        std::fs::create_dir_all(folder.join(code)).unwrap();
        let catalog: String = rows.iter().map(|english| format!("cli\t{english}\tzz{code} {english}\n")).collect();
        std::fs::write(folder.join(code).join("diacraft.tsv"), catalog).unwrap();
    }
    folder
}

/// The language a text is in, by the marks of the made-up catalogs: `en` with none of them.
fn language(words: &str) -> &'static str {
    CODES.iter().copied().find(|code| words.contains(&format!("zz{code}"))).unwrap_or("en")
}

/// What `args` prints on standard output in a run that succeeds and says nothing else.
fn printed(args: &[&str], env: &[(&str, &str)]) -> String {
    let out = run(args, env);
    assert!(out.status.success() && out.stderr.is_empty(), "{args:?} {env:?}: {}", text(&out.stderr));
    text(&out.stdout)
}

#[test]
fn the_page_is_in_the_language_asked_for_and_the_usage_lines_stay() {
    let dir = TempDir::new("help-german");
    let folder = catalogs(&dir);
    let english = printed(&["--help"], &[]);
    assert_eq!(language(&english), "en");
    let german = [("DIACRAFT_I18N_DIR", s(&folder)), ("DIACRAFT_LANG", "de")];
    let page = printed(&["--help"], &german);
    assert_eq!(language(&page), "de", "{page}");
    // A page that is no terminal's is broken at 100 columns in another language.
    assert!(page.lines().all(|line| line.chars().count() <= 100), "{page}");
    for name in ["diacraft-cli mcp [--headless | --connect ADDR]", "diacraft-cli commands\n", "DIACRAFT_AUTOMATION_READ_ROOT", "--bundled-fonts"] {
        assert!(english.contains(name) && page.contains(name), "{name}: {page}");
    }
    for args in [["--help", "--lang", "de"].as_slice(), &["--lang=de", "--help"], &["--lang", "de", "-h"]] {
        assert_eq!(printed(args, &[("DIACRAFT_I18N_DIR", s(&folder))]), page, "{args:?}");
    }
    // A code that no catalog is for, and `--lang` with nothing after it, leave the page English: help wins over every mistake.
    for args in [["--help", "--lang", "xx"].as_slice(), &["--help", "--lang"]] {
        assert_eq!(printed(args, &[("DIACRAFT_I18N_DIR", s(&folder))]), english, "{args:?}");
    }
    // The catalog built in has the rows of the page too.
    let built_in = printed(&["--help", "--lang", "de"], &[]);
    assert!(built_in != english && built_in != page && built_in.contains("diacraft-cli commands\n"), "{built_in}");
}

#[test]
fn lang_goes_with_help_and_version_alone() {
    assert!(printed(&["--version", "--lang", "de"], &[]).starts_with("diacraft-cli "));
    for args in [["--lang", "de", "commands"].as_slice(), &["commands", "--lang", "de"], &["commands", "--lang=de"]] {
        let out = run(args, &[]);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert_eq!(text(&out.stderr), "diacraft-cli: --lang goes with --help or --version\n", "{args:?}");
    }
}

/// The option comes before the variable, the variable before the person's setting and the setting before the system's languages, which are Linux's variables here.
#[cfg(target_os = "linux")]
#[test]
fn the_order_of_the_language() {
    let dir = TempDir::new("help-order");
    let folder = catalogs(&dir);
    let settings = dir.path("settings");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(settings.join("config.toml"), "[interface]\nlanguage = \"sv\"\n").unwrap();
    let person = [("DIACRAFT_I18N_DIR", s(&folder)), ("DIACRAFT_CONFIG_DIR", s(&settings)), ("LC_ALL", "de_DE.UTF-8")];
    let asked = |args: &[&str], more: &[(&str, &str)]| language(&printed(args, &[person.as_slice(), more].concat()));
    assert_eq!(asked(&["--help", "--lang", "fr"], &[("DIACRAFT_LANG", "da")]), "fr");
    assert_eq!(asked(&["--help"], &[("DIACRAFT_LANG", "da")]), "da");
    assert_eq!(asked(&["--help"], &[]), "sv");
    assert_eq!(asked(&["--help"], &[("DIACRAFT_LANG", "auto")]), "de");
    assert_eq!(asked(&["--help", "--lang", "auto"], &[("DIACRAFT_LANG", "da")]), "de");
    assert_eq!(asked(&["--help"], &[("DIACRAFT_NO_PREFS", "1")]), "de");
    let with_no_setting = [("DIACRAFT_I18N_DIR", s(&folder)), ("LC_ALL", "fr_CA.UTF-8")];
    assert_eq!(language(&printed(&["--help"], &with_no_setting)), "fr");
    // Asking for help wrote nothing.
    let left: Vec<String> = std::fs::read_dir(&settings).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(left, ["config.toml"]);
}

#[test]
fn settings_that_are_missing_or_broken_are_english_and_nothing_is_written() {
    let dir = TempDir::new("help-broken");
    let folder = catalogs(&dir);
    let missing = dir.path("not-there");
    let env = [("DIACRAFT_I18N_DIR", s(&folder)), ("DIACRAFT_CONFIG_DIR", s(&missing))];
    assert_eq!(language(&printed(&["--help"], &env)), "en");
    assert!(!missing.exists(), "asking for help made a folder");
    let broken = dir.path("broken");
    std::fs::create_dir_all(&broken).unwrap();
    let damaged = "[interface\nlanguage = \"de\"\n";
    std::fs::write(broken.join("config.toml"), damaged).unwrap();
    let env = [("DIACRAFT_I18N_DIR", s(&folder)), ("DIACRAFT_CONFIG_DIR", s(&broken))];
    assert_eq!(language(&printed(&["--help"], &env)), "en");
    let left: Vec<String> = std::fs::read_dir(&broken).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(left, ["config.toml"]);
    assert_eq!(std::fs::read_to_string(broken.join("config.toml")).unwrap(), damaged);
}

#[test]
fn the_answers_are_the_same_in_every_language() {
    let dir = TempDir::new("help-answers");
    let folder = catalogs(&dir);
    let drawing = dir.write("d.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "First page")).build());
    let out = dir.path("p.svg");
    let lines: [&[&str]; 7] = [
        &["commands"],
        &["run", "--cmd", "file.new", "--cmd", "page.add", "--params", r#"{"name":"A"}"#, "--cmd", "document.inspect"],
        &["export", s(&drawing), "--out", s(&out)],
        &["report", s(&drawing), "--list"],
        &["frobnicate"],
        &["export"],
        &["--color", "maybe", "commands"],
    ];
    for args in lines {
        let answer = |env: &[(&str, &str)]| {
            let out_of_run = run(args, env);
            let _ = std::fs::remove_file(&out);
            (out_of_run.status.code(), text(&out_of_run.stdout), text(&out_of_run.stderr))
        };
        let english = answer(&[("DIACRAFT_LANG", "en")]);
        assert_eq!(answer(&[("DIACRAFT_LANG", "de"), ("DIACRAFT_I18N_DIR", s(&folder))]), english, "{args:?}");
    }
}

#[test]
fn the_sentence_of_a_mistake_is_english_and_the_page_after_it_follows_the_language() {
    let dir = TempDir::new("help-mistake");
    let folder = catalogs(&dir);
    for args in [[].as_slice(), &["--color", "never"]] {
        let english = run(args, &[("DIACRAFT_LANG", "en")]);
        let german = run(args, &[("DIACRAFT_LANG", "de"), ("DIACRAFT_I18N_DIR", s(&folder))]);
        assert_eq!((english.status.code(), german.status.code()), (Some(2), Some(2)), "{args:?}");
        assert!(english.stdout.is_empty() && german.stdout.is_empty(), "{args:?}");
        let (english, german) = (text(&english.stderr), text(&german.stderr));
        for page in [&english, &german] {
            assert!(page.starts_with("diacraft-cli: no command given\n\n"), "{page}");
        }
        assert_eq!((language(&english), language(&german)), ("en", "de"), "{args:?}");
    }
}

#[test]
fn completions_and_manual_pages_are_english_on_a_german_computer_and_german_when_the_variable_says_so() {
    let dir = TempDir::new("help-files");
    let folder = catalogs(&dir);
    let settings = dir.path("settings");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(settings.join("config.toml"), "[interface]\nlanguage = \"de\"\n").unwrap();
    for args in [["completions", "fish"].as_slice(), &["man"], &["man", "diacraft-cli-convert"]] {
        let english = printed(args, &[("DIACRAFT_LANG", "en")]);
        let computer = [("DIACRAFT_I18N_DIR", s(&folder)), ("DIACRAFT_CONFIG_DIR", s(&settings)), ("LC_ALL", "de_DE.UTF-8")];
        assert_eq!(printed(args, &computer), english, "{args:?}");
        let asked = [("DIACRAFT_I18N_DIR", s(&folder)), ("DIACRAFT_LANG", "de")];
        assert_eq!(language(&printed(args, &asked)), "de", "{args:?}");
    }
}
