//! Every identity that 0.2.8 and 0.3.0 wrote for the masters of their built-in stencils (`identities.tsv`) is one that a master writes now, or stands in the table of former identities
//! with that master.
//!
//! The six stencils that are files of the repository (`assets/stencils/`) are not in it: no shape is known by an identity of theirs. Neither is the hidden line end, which is in no stencil;
//! the two identities the hidden line ends wrote before are held below.
//!
//! The file is made from the stencil indexes of the two releases by [`writes_the_identities_of_two_releases_again`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use diacraft_doc::Document;
use diacraft_engine::stencil::{ensure_master, find_master};
use diacraft_engine::test_support::former_identities;
use diacraft_testkit_base::tsv;

const IDENTITIES: &str = include_str!("identities.tsv");

/// The table the lines to add belong to.
const TABLE: &str = "crates/engine/src/stencil/former_identities.tsv";

/// The two releases, in the order of the file's last column.
const RELEASES: [&str; 2] = ["0.2.8", "0.3.0"];

/// What `identities.tsv` says of its rows, before its header.
const HEAD: &str = "# Every identity the releases 0.2.8 and 0.3.0 gave the masters of their built-in stencils, from the `master` lines of their stencil indexes: the series and the ordinal of the\n# `BaseID`, how many sizes the master has (one with a US and a metric size writes an identity for each) and the releases that wrote it.\nmaster\tidentity\tsizes\treleases\n";

/// The identities of the hidden line ends before their masters took the next ordinals: they are in no stencil, so `identities.tsv` lacks them.
const HIDDEN_END_IDENTITIES: [(&str, &str); 2] = [
    ("{D1AC0016-0000-4000-8000-000000000001}", "line-end.filled-diamond"),
    ("{D1AC0016-0000-4000-8000-000000000002}", "line-end.short-filled-diamond"),
];

/// The `BaseID`s of the master with the series and the ordinal `identity` (`642:24`) and `sizes` sizes.
fn base_ids(identity: &str, sizes: &str) -> Vec<String> {
    let (series, ordinal) = identity.split_once(':').unwrap_or_else(|| panic!("no identity: {identity}"));
    let (series, ordinal): (u16, u16) = (series.parse().unwrap(), ordinal.parse().unwrap());
    let units: &[u16] = if sizes == "2" { &[1, 2] } else { &[0] };
    units.iter().map(|units| format!("{{D1AC{series:04X}-{units:04X}-4000-8000-{ordinal:012X}}}")).collect()
}

/// Every identity of the two releases and the id of its master, and the hidden line ends' former identities.
fn released() -> BTreeMap<String, String> {
    let mut held = BTreeMap::new();
    for row in tsv::rows(IDENTITIES) {
        for guid in base_ids(row.get("identity"), row.get("sizes")) {
            assert!(held.insert(guid.clone(), row.get("master").to_owned()).is_none(), "{guid} is listed twice");
        }
    }
    for (guid, master) in HIDDEN_END_IDENTITIES {
        assert!(held.insert(guid.to_owned(), master.to_owned()).is_none(), "{guid} is listed twice");
    }
    held
}

/// The lines the table lacks: one for each identity of `released` that `known` gives no master for, and the identities it gives another master for.
fn wanting(released: &BTreeMap<String, String>, known: impl Fn(&str) -> Option<&'static str>) -> (Vec<String>, Vec<String>) {
    let (mut missing, mut wrong) = (Vec::new(), Vec::new());
    for (guid, master) in released {
        match known(guid) {
            None => missing.push(format!("{guid}\t{master}")),
            Some(found) if found != master => wrong.push(format!("{guid} was {master} and is known as {found}")),
            Some(_) => {}
        }
    }
    (missing, wrong)
}

#[test]
fn every_identity_of_0_2_8_and_0_3_0_is_written_now_or_stands_in_the_table() {
    let released = released();
    assert!(released.len() > 6_900, "the file holds the identities of two releases: {}", released.len());
    let (missing, wrong) = wanting(&released, former_identities::known);
    assert!(wrong.is_empty(), "an identity is another master's now:\n{}", wrong.join("\n"));
    assert!(
        missing.is_empty(),
        "{} identities of 0.2.8 or 0.3.0 that no master writes now are not in {TABLE}. Add these lines, in the order of the identities:\n{}",
        missing.len(),
        missing.join("\n")
    );
}

#[test]
fn a_line_taken_out_of_the_table_is_the_line_the_test_asks_for() {
    let released = released();
    for (gone, master) in former_identities::rows() {
        let (missing, wrong) = wanting(&released, |guid| former_identities::known(guid).filter(|_| guid != gone));
        assert_eq!((missing, wrong), (vec![format!("{gone}\t{master}")], Vec::new()));
    }
}

/// A line for an identity that no release wrote, or that is another master's, would make a shape known for something it is not. An identity its own master writes still may have its line
/// already: the two say the same.
#[test]
fn the_table_holds_identities_of_the_two_releases_with_the_masters_that_wrote_them_each_once_and_in_order() {
    let released = released();
    let rows: Vec<(&str, &str)> = former_identities::rows().collect();
    assert!(rows.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted by the identity, each once: {rows:?}");
    for (guid, master) in rows {
        assert_eq!(released.get(guid).map(String::as_str), Some(master), "{guid}: the master that a release wrote it for");
        assert_eq!(former_identities::known(guid), Some(master), "{guid}");
        assert_eq!(former_identities::known(&format!(" {} ", guid.to_lowercase())), Some(master), "{guid}: in any case, with white space round it");
    }
}

/// A master whose picture is a drawing of `assets/stencil-art/` draws other cells than the releases gave it, so it writes an identity that neither did.
#[test]
fn a_master_with_a_drawing_writes_an_identity_that_neither_release_wrote() {
    let released = released();
    let mut doc = Document::new_blank();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/stencil-art");
    let mut old = Vec::new();
    let mut looked = 0;
    for stencil in std::fs::read_dir(folder).unwrap() {
        for file in std::fs::read_dir(stencil.unwrap().path()).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            let id = name.strip_suffix(".svg").unwrap_or_else(|| panic!("{name} is no drawing"));
            let copy = ensure_master(&mut doc, find_master(id).unwrap_or_else(|| panic!("no master {id}"))).unwrap();
            let guid = doc.master(copy).unwrap().raw.get("BaseID").unwrap().to_owned();
            looked += 1;
            if released.contains_key(&guid) {
                old.push(format!("{id} writes {guid}"));
            }
        }
    }
    assert!(looked > 0 && old.is_empty(), "of {looked} masters {} write an identity of 0.2.8 or 0.3.0:\n{}", old.len(), old.join("\n"));
}

/// The identities of a stencil index folder: `(series, ordinal, master, sizes)`.
fn index_of(folder: &str) -> BTreeSet<(u16, u16, String, u8)> {
    let mut held = BTreeSet::new();
    for entry in std::fs::read_dir(folder).unwrap_or_else(|e| panic!("{folder}: {e}")) {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in text.lines().filter(|line| line.starts_with("master\t")) {
            let cells: Vec<&str> = line.split('\t').collect();
            let field = |key: &str| cells.iter().find_map(|cell| cell.strip_prefix(key));
            let (series, ordinal) = field("id=").and_then(|id| id.split_once(':')).unwrap_or_else(|| panic!("no identity: {line}"));
            let sizes = if field("us=").is_some() && field("metric=").is_some() { 2 } else { 1 };
            held.insert((series.parse().unwrap(), ordinal.parse().unwrap(), cells[1].to_owned(), sizes));
        }
    }
    held
}

#[test]
#[ignore = "writes identities.tsv from the folders crates/engine/stencil-index of the releases 0.2.8 and 0.3.0, which DIACRAFT_RELEASE_INDEXES names with a colon between them, run by hand"]
fn writes_the_identities_of_two_releases_again() {
    let folders = std::env::var("DIACRAFT_RELEASE_INDEXES").expect("DIACRAFT_RELEASE_INDEXES names the two folders");
    let mut held: BTreeMap<(u16, u16, String, u8), Vec<&str>> = BTreeMap::new();
    for (release, folder) in RELEASES.iter().zip(folders.split(':')) {
        for identity in index_of(folder) {
            held.entry(identity).or_default().push(release);
        }
    }
    let mut text = HEAD.to_owned();
    for ((series, ordinal, master, sizes), releases) in held {
        writeln!(text, "{master}\t{series}:{ordinal}\t{sizes}\t{}", releases.join(" ")).unwrap();
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/engine/it/stencil/former_shapes/identities.tsv");
    std::fs::write(path, text).unwrap();
}
