use std::borrow::Cow;

use diacraft_native::Limits;

use super::*;
use crate::stencil::files::BUNDLED_SOURCES;
use crate::stencil::known_master;

/// A drawing's master with the `BaseID` `guid`.
fn held(guid: &str) -> Master {
    let mut master = Master { id: 1, ..Master::default() };
    master.raw.push("BaseID", guid);
    master
}

#[test]
fn the_table_holds_the_identities_of_the_bundled_files_and_those_that_a_release_wrote() {
    let mut files = Vec::new();
    for source in &BUNDLED_SOURCES {
        crate::nativefile::read_stencil(Cow::Borrowed(source.bytes), &Limits::default(), &mut |_, _, master| {
            assert!(is_bundled(master), "{}: a master is not in the table", source.id);
            files.push(master.raw.get("BaseID").expect("a BaseID").to_ascii_uppercase());
        })
        .unwrap_or_else(|why| panic!("{}: {why}", source.id));
    }
    let (of_now, former) = TABLE.split_once("# former").expect("the line that begins the former ones");
    let list = |part: &str| part.lines().filter(|line| line.starts_with('{')).map(str::to_owned).collect::<Vec<_>>();
    let (mut listed, former) = (list(of_now), list(former));
    files.sort();
    listed.sort();
    assert_eq!(listed, files);
    // What a release wrote stays known: a drawing keeps the master that it was made with.
    assert!(former.iter().all(|guid| !files.contains(guid) && is_bundled(&held(guid))));
    assert_eq!(former.len(), 14, "three crops of two stencils each and the eight figures of the clipart");
}

#[test]
fn a_bundled_master_is_known_by_its_base_id_alone_and_is_no_master_of_the_tables() {
    let guid = rows().next().unwrap();
    assert!(is_bundled(&held(&format!(" {} ", guid.to_lowercase()))));
    assert!(known_master(&held(guid)).is_none());
    let unique = Master { id: 1, unique_id: Some(guid.into()), ..Master::default() };
    assert!(!is_bundled(&unique));
    for text in [String::new(), format!("{guid}0"), "{D1AC0001-0000-4000-8000-000000000001}".to_owned(), " ".repeat(100_000)] {
        assert!(!is_bundled(&held(&text)), "{} characters", text.len());
    }
}

/// The program holds the table deflated, and reads it back to the letter.
#[test]
fn the_packed_table_is_the_table_of_the_repository() {
    let text = include_str!("../../../../../../../crates/engine/src/stencil/bundled_identities.tsv");
    assert_eq!(TABLE.as_str(), text);
    assert!(PACK.len() < text.len(), "{} bytes packed and {} as text", PACK.len(), text.len());
}
