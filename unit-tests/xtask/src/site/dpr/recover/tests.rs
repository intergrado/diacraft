//! Tests of the recovery copy's check of `cargo xtask web-dpr` (`dpr/recover.rs`): what the page says is read and judged, and the script names what the program keeps. The run in a browser is what the
//! command is for. Tests may unwrap and panic.

use std::fs;

use super::{Kept, judge_copies, judge_empty, judge_ready, kept_script, parse_kept};

fn words(of: &[&str]) -> Vec<String> {
    of.iter().map(|word| (*word).to_owned()).collect()
}

/// A page that drew nothing leaves nothing: a database with no copy in it is something too, and so is a key.
#[test]
fn a_browser_with_anything_in_it_is_not_empty() {
    assert!(judge_empty(&Kept::default()).is_ok());
    let database = judge_empty(&Kept { databases: words(&["diacraft"]), ..Kept::default() }).unwrap_err();
    assert!(database.contains("[diacraft]"), "{database}");
    let key = judge_empty(&Kept { local: words(&["diacraft.config"]), ..Kept::default() }).unwrap_err();
    assert!(key.contains("[diacraft.config]"), "{key}");
}

/// The page is left once the browser has the program's database, and no other one counts.
#[test]
fn a_browser_without_the_programs_database_is_not_ready() {
    assert!(judge_ready(&Kept { databases: words(&["another", "diacraft"]), ..Kept::default() }).is_ok());
    assert!(judge_ready(&Kept::default()).is_err());
    let other = judge_ready(&Kept { databases: words(&["another"]), ..Kept::default() }).unwrap_err();
    assert!(other.contains("[another]"), "{other}");
}

#[test]
fn another_number_of_copies_is_named() {
    let kept = Kept { databases: words(&["diacraft"]), copies: words(&["recovery-1-2"]), ..Kept::default() };
    assert!(judge_copies(&kept, 1).is_ok());
    let none = judge_copies(&kept, 0).unwrap_err();
    assert!(none.contains("1 recovery copies, not 0") && none.contains("recovery-1-2"), "{none}");
    assert!(judge_copies(&Kept::default(), 1).is_err());
}

#[test]
fn the_page_answer_is_read_and_a_bad_one_is_refused() {
    let text = r#"{"databases":["diacraft"],"local":[],"copies":["recovery-1-2"]}"#;
    assert_eq!(parse_kept(text).unwrap(), Kept { databases: words(&["diacraft"]), local: Vec::new(), copies: words(&["recovery-1-2"]) });
    for bad in ["", "null", "[]", "{}", r#"{"databases":[],"local":[]}"#, r#"{"databases":[1],"local":[],"copies":[]}"#] {
        assert!(parse_kept(bad).is_err(), "{bad:?}");
    }
}

/// The names in the script are the program's: a check that looks elsewhere finds nothing kept, whatever the program does.
#[test]
fn the_script_reads_the_programs_database() {
    let source = fs::read_to_string(xtask::root().join("apps/diacraft-web/src/browser_store.rs")).unwrap();
    assert!(source.contains("pub const DATABASE: &str = \"diacraft\";") && source.contains("(\"recovery_info\", 1)"));
    let script = kept_script();
    assert!(script.contains("indexedDB.open('diacraft')") && script.contains("objectStore('recovery_info')"));
}
