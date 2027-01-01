//! Where a program reads its language packs, and the packs of a real build read by the same code. The test of a real build is ignored: it needs the folder the packs
//! were laid out in (`bash packaging/language-packs.sh fetch FOLDER`), named by `DIACRAFT_LANGUAGE_PACKS_DIR`. Run it with `--run-ignored all`.

use std::path::{Path, PathBuf};
use std::process::Command;

use diacraft_proof::{Load, Source, Sources, State, installed_packs_dir};

use crate::support::{held, tag, write_pack};

const TABLE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/language-packs.txt"));

/// What the child test below prints before the folder.
const SAID: &str = "the packs of this program: ";

/// The locales of the table.
pub(crate) fn locales() -> Vec<&'static str> {
    TABLE.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| l.split('\t').next()).collect()
}

/// An empty folder of packs for one test.
pub(crate) fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-shipped").join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    folder
}

/// Every pack of the table, one word each, is the dictionary its own tag reads: a pack that ships and nothing reads fails here. A system's own dictionary of the
/// region is read before a pack of another region, so a locale that the machine serves itself is left to a machine without it.
#[test]
fn every_pack_of_the_table_is_read_by_its_own_tag() {
    let _held = held();
    let shipped = folder("table");
    for locale in locales() {
        write_pack(&shipped, locale, &["word"]);
    }
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(shipped));
    let mut unread = Vec::new();
    for locale in locales() {
        match sources.load_now(&tag(locale)) {
            State::Ready(Source::Shipped(dic)) if dic.parent().and_then(Path::file_name).is_some_and(|pack| pack == locale) => {}
            State::Ready(Source::System(_)) => {}
            state => unread.push(format!("{locale}: {state:?}")),
        }
    }
    assert_eq!(unread, Vec::<String>::new(), "packs that nothing reads");
    sources.set_folders(None, None);
}

/// Every pack of the table gives its language a dictionary from the shipped folder, and each is read by its own tag.
#[test]
#[ignore = "needs the laid-out language packs in DIACRAFT_LANGUAGE_PACKS_DIR"]
fn every_pack_of_the_table_is_read_from_the_folder() {
    let folder = PathBuf::from(std::env::var_os("DIACRAFT_LANGUAGE_PACKS_DIR").expect("DIACRAFT_LANGUAGE_PACKS_DIR names the folder of packs"));
    let _held = held();
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(folder.clone()));
    let mut not_their_own = Vec::new();
    for locale in locales() {
        let state = sources.load_now(&tag(locale));
        let State::Ready(Source::Shipped(dic)) = &state else {
            panic!("{locale}: {state:?}, {:?}", sources.load_error(&tag(locale)));
        };
        let pack = dic.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or_default();
        if pack != locale {
            not_their_own.push(format!("{locale} reads {pack}"));
        }
    }
    assert_eq!(not_their_own, Vec::<String>::new(), "packs not read by their own locale");
    sources.set_folders(None, None);
}

#[test]
fn a_program_reads_the_packs_from_the_folder_the_variable_names() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-shipped").join("named");
    std::fs::create_dir_all(&folder).expect("a folder");
    let exe = std::env::current_exe().expect("the path of this test binary");
    let out = Command::new(exe)
        .args(["--exact", "shipped::says_where_the_packs_of_this_program_are", "--ignored", "--nocapture"])
        .env("DIACRAFT_LANGUAGE_PACKS_DIR", &folder)
        .output()
        .expect("run this test binary");
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && said.contains(&format!("{SAID}{:?}", Some(&folder))), "{said}");
}

#[test]
#[ignore = "a child of the test above, which gives it the variable"]
fn says_where_the_packs_of_this_program_are() {
    println!("{SAID}{:?}", installed_packs_dir());
}
