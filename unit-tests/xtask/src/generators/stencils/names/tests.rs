use std::fs;
use std::path::PathBuf;

use super::*;

const PARTS: &str = "stencil\tparts\ttitle=Parts\tfolder=general\tshown=2\n\
                     master\tparts.box\tBox\tid=1:1\n\
                     master\tparts.gone\tGone\tid=1:2\thidden\n\
                     master\tparts.round\tRound\tid=1:3\n";

/// A folder of the test's own with `files` in it.
fn index(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-stencil-names-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (file, text) in files {
        fs::write(dir.join(file), text).unwrap();
    }
    dir
}

#[test]
fn a_stencil_names_the_shapes_it_shows_in_its_order() {
    let lists = "stencil\tlists\ttitle=Lists\tfolder=general\tshown=2\n\
                 member\tparts.round\n\
                 member\tparts.box\n\
                 member\tparts.gone\n";
    let clip = "bundled\tclip\ttitle=Clip\tfolder=general\tshown=1\nentry\t4\tBarley\tsize=1:1\n";
    let dir = index("order", &[("_catalogue.tsv", "parts\n"), ("clip.tsv", clip), ("lists.tsv", lists), ("parts.tsv", PARTS)]);
    let named = read(&dir).unwrap();
    assert_eq!(named["parts"], Named { title: "Parts".to_owned(), names: vec!["Box".to_owned(), "Round".to_owned()] });
    assert_eq!(named["lists"].names, ["Round", "Box"]);
    assert_eq!(named["clip"].names, ["Barley"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stencil_whose_names_are_not_as_many_as_it_shows_is_refused() {
    let short = PARTS.replace("shown=2", "shown=3");
    let dir = index("short", &[("parts.tsv", &short)]);
    let why = read(&dir).unwrap_err();
    assert!(why.contains("`parts`") && why.contains("names 2 shapes") && why.contains("shows 3"), "{why}");
    fs::remove_dir_all(&dir).unwrap();
}
