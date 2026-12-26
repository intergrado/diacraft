//! A Spanish region whose own language pack is installed is checked by it, by the commands: `spelling.check`, Ignore All and Add to a dictionary.

use std::fs;
use std::path::{Path, PathBuf};

use diacraft_engine::Session;
use diacraft_engine::proof::ProofingSetup;
use serde_json::json;

use crate::proof::proof_common::*;
use crate::run;
use crate::support::native_common::Dir;

/// The language pack `locale` of `words` in the packs folder `packs`, as a download lays one out.
fn pack(packs: &Path, locale: &str, words: &[&str]) {
    let pack = packs.join(locale);
    fs::create_dir_all(&pack).unwrap();
    fs::write(pack.join("pack.toml"), format!("locale = \"{locale}\"\nname = \"Test\"\nlicence = \"MIT\"\n")).unwrap();
    fs::write(pack.join("spelling.aff"), "SET UTF-8\n").unwrap();
    fs::write(pack.join("spelling.dic"), format!("{}\n{}\n", words.len(), words.join("\n"))).unwrap();
}

/// The words `spelling.check` finds in the drawing.
fn found(s: &mut Session) -> Vec<String> {
    let answer = run(s, "spelling.check", json!({}));
    answer["findings"].as_array().unwrap().iter().map(|f| f["word"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn spanish_of_argentina_is_checked_by_its_own_pack_and_takes_the_persons_words() {
    let dir = Dir::new();
    let packs = PathBuf::from(dir.path("packs"));
    // `es-us` stands for the list the Spanishes of the Americas share.
    pack(&packs, "es-us", &["gato"]);
    pack(&packs, "es-ar", &["gato", "pibe"]);
    let rows = r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="es-AR"/></Row></Section>"#;
    let (mut s, _drawing) = drawing(&shape(1, rows, "pibe gato zorp wug"));
    s.set_proofing(ProofingSetup { shipped_dictionaries: Some(packs), ..ProofingSetup::default() });
    assert_eq!(found(&mut s), ["zorp", "wug"], "`pibe` is a word of Argentina's own list");
    run(&mut s, "spelling.ignore_all", json!({ "word": "zorp" }));
    assert_eq!(found(&mut s), ["wug"]);
    run(&mut s, "dictionary.new", json!({ "name": "Rio", "language": "es-AR" }));
    run(&mut s, "dictionary.add_word", json!({ "word": "wug" }));
    assert!(found(&mut s).is_empty());
}
