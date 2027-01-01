//! The pure half of the browser's database: the table of stores, what an upgrade makes, what the browser's errors mean, and the store in memory.

use std::sync::mpsc::Receiver;

use diacraft_ui_egui::StoreRefusal;

use super::{
    Field, Form, Kind, MOST_LISTED, MOST_WORDS, MemoryDatabase, PageDatabase, Record, STORES, Step, VERSION, judge, judge_opening, missing_stores,
};

const BYTES: Form = &[("bytes", Kind::Bytes)];
const NAMED: Form = &[("name", Kind::Text)];

/// The answer that is there at once.
fn answer<T>(receiver: &Receiver<T>) -> T {
    receiver.try_recv().expect("the store in memory answers at once")
}

fn put(store: &'static str, key: &str, record: Record) -> Step {
    Step::Put { store, key: key.to_owned(), record }
}

fn delete(store: &'static str, key: &str) -> Step {
    Step::Delete { store, key: key.to_owned() }
}

fn bytes(of: &[u8]) -> Record {
    vec![("bytes", Field::Bytes(of.to_vec()))]
}

fn named(name: &str) -> Record {
    vec![("name", Field::Text(name.to_owned()))]
}

fn keys_of(database: &MemoryDatabase, store: &'static str, most: usize) -> Vec<String> {
    let listed = answer(&database.list(store, most, NAMED)).unwrap();
    listed.into_iter().map(|(key, _)| key).collect()
}

#[test]
fn the_table_has_each_store_once_and_none_newer_than_the_database() {
    for (at, (name, since)) in STORES.iter().enumerate() {
        assert!(STORES.iter().skip(at + 1).all(|(other, _)| other != name), "{name} is there twice");
        assert!((1..=VERSION).contains(since), "{name} came with version {since}, and the database has version {VERSION}");
    }
    assert_eq!(STORES, [("recovery", 1), ("recovery_info", 1)]);
}

#[test]
fn an_upgrade_makes_the_stores_that_are_missing() {
    let later = [("recovery", 1), ("recovery_info", 1), ("dictionaries", 2)];
    // What a database of version `from` has: the stores that came up to it.
    let made = |table: &[(&'static str, u32)], from: u32| missing_stores(table, |name| table.iter().any(|&(n, since)| n == name && since <= from));
    assert_eq!(made(STORES, 0), ["recovery", "recovery_info"]);
    assert_eq!(made(STORES, 1), Vec::<&str>::new());
    assert_eq!(made(&later, 0), ["recovery", "recovery_info", "dictionaries"]);
    assert_eq!(made(&later, 1), ["dictionaries"]);
}

#[test]
fn a_full_disk_is_full_whenever_it_is_said() {
    assert_eq!(judge("QuotaExceededError", "no room"), StoreRefusal::Full);
    assert_eq!(judge_opening("QuotaExceededError", "no room"), StoreRefusal::Full);
}

#[test]
fn the_errors_of_a_page_that_may_not_use_its_database_forbid_it_at_the_opening_only() {
    for name in ["SecurityError", "InvalidStateError", "UnknownError"] {
        assert_eq!(judge_opening(name, "why"), StoreRefusal::Forbidden, "{name}");
        assert_eq!(judge(name, "why"), StoreRefusal::Failed("why".to_owned()), "{name}");
    }
}

#[test]
fn every_other_error_fails_with_the_browsers_words() {
    for name in ["AbortError", "VersionError", "NotFoundError", "DataError", "DataCloneError", "quotaexceedederror"] {
        let failed = StoreRefusal::Failed("the words".to_owned());
        assert_eq!(judge(name, "the words"), failed, "{name}");
        assert_eq!(judge_opening(name, "the words"), failed, "{name}");
    }
    // A browser that gives no words gives the name.
    assert_eq!(judge("AbortError", ""), StoreRefusal::Failed("AbortError".to_owned()));
}

#[test]
fn the_browsers_words_are_cut_to_three_hundred_characters() {
    for letter in ['a', 'é', '\u{1F600}'] {
        let message = letter.to_string().repeat(5_000);
        let StoreRefusal::Failed(words) = judge("AbortError", &message) else { panic!("an abort fails") };
        assert_eq!(words.chars().count(), MOST_WORDS);
        assert!(message.starts_with(&words));
    }
}

#[test]
fn two_puts_with_room_for_one_leave_neither() {
    // One record of 10 bytes takes its key, the name of its field and the bytes: 1 + 5 + 10.
    let database = MemoryDatabase::with_room(20);
    let both = vec![put("recovery", "a", bytes(&[1; 10])), put("recovery", "b", bytes(&[2; 10]))];
    assert_eq!(answer(&database.change(both)), Err(StoreRefusal::Full));
    assert_eq!(answer(&database.list("recovery", 10, BYTES)), Ok(Vec::new()));
    // The room is there for one, and a change that was refused took none of it.
    assert_eq!(answer(&database.change(vec![put("recovery", "a", bytes(&[1; 10]))])), Ok(()));
    assert_eq!(answer(&database.read("recovery", "a", BYTES)), Ok(Some(bytes(&[1; 10]))));
    assert_eq!(answer(&database.change(vec![put("recovery_info", "b", bytes(&[2; 10]))])), Err(StoreRefusal::Full));
    // A change that takes and gives back in one step is judged by what it leaves.
    let swap = vec![put("recovery", "b", bytes(&[2; 10])), delete("recovery", "a")];
    assert_eq!(answer(&database.change(swap)), Ok(()));
}

#[test]
fn a_put_over_a_key_replaces_what_is_there() {
    let database = MemoryDatabase::with_room(100);
    assert_eq!(answer(&database.change(vec![put("recovery", "k", named("first"))])), Ok(()));
    assert_eq!(answer(&database.change(vec![put("recovery", "k", named("second"))])), Ok(()));
    assert_eq!(answer(&database.read("recovery", "k", NAMED)), Ok(Some(named("second"))));
    assert_eq!(keys_of(&database, "recovery", 10), ["k"]);
    // The stores are apart.
    assert_eq!(answer(&database.read("recovery_info", "k", NAMED)), Ok(None));
}

#[test]
fn a_list_is_in_the_order_of_the_keys_and_cut_at_most() {
    let database = MemoryDatabase::with_room(1 << 20);
    let puts = ["b", "c", "a"].map(|key| put("recovery", key, named(key))).to_vec();
    assert_eq!(answer(&database.change(puts)), Ok(()));
    assert_eq!(keys_of(&database, "recovery", 2), ["a", "b"]);
    assert_eq!(keys_of(&database, "recovery", 10), ["a", "b", "c"]);
    assert_eq!(keys_of(&database, "recovery", 0), Vec::<String>::new());
    assert_eq!(answer(&database.list("recovery", 1, NAMED)), Ok(vec![("a".to_owned(), named("a"))]));
    // The browser orders by UTF-16 units: a character above U+FFFF comes before one at U+FF61.
    let puts = ["\u{FF61}", "\u{1F600}"].map(|key| put("recovery_info", key, named("x"))).to_vec();
    assert_eq!(answer(&database.change(puts)), Ok(()));
    assert_eq!(keys_of(&database, "recovery_info", 10), ["\u{1F600}", "\u{FF61}"]);
}

#[test]
fn a_list_gives_no_more_than_a_thousand_records() {
    let database = MemoryDatabase::with_room(1 << 20);
    let puts = (0..=MOST_LISTED).map(|n| put("recovery", &format!("{n:05}"), named("x"))).collect();
    assert_eq!(answer(&database.change(puts)), Ok(()));
    let keys = keys_of(&database, "recovery", usize::MAX);
    assert_eq!(keys.len(), 1_000);
    assert_eq!(keys.last().map(String::as_str), Some("00999"));
}

#[test]
fn a_delete_of_what_is_not_there_is_no_error() {
    let database = MemoryDatabase::with_room(100);
    assert_eq!(answer(&database.change(vec![delete("recovery", "nothing")])), Ok(()));
    assert_eq!(answer(&database.change(vec![put("recovery", "k", named("x"))])), Ok(()));
    assert_eq!(answer(&database.change(vec![delete("recovery", "k"), delete("recovery", "k")])), Ok(()));
    assert_eq!(answer(&database.read("recovery", "k", NAMED)), Ok(None));
}

#[test]
fn a_change_with_a_store_that_is_not_there_leaves_nothing() {
    let database = MemoryDatabase::with_room(100);
    let steps = vec![put("recovery", "k", named("x")), put("nowhere", "k", named("x"))];
    assert_eq!(answer(&database.change(steps)), Err(StoreRefusal::Failed("there is no store nowhere".to_owned())));
    assert_eq!(answer(&database.read("recovery", "k", NAMED)), Ok(None));
    assert_eq!(answer(&database.list("nowhere", 1, NAMED)), Err(StoreRefusal::Failed("there is no store nowhere".to_owned())));
}

#[test]
fn a_record_of_another_form_is_refused_by_read_and_left_out_of_a_list() {
    const BOTH: Form = &[("name", Kind::Text), ("size", Kind::Number)];
    let database = MemoryDatabase::with_room(1_000);
    let good: Record = vec![("name", Field::Text("plan".to_owned())), ("size", Field::Number(2.5))];
    let more: Record = vec![("size", Field::Number(1.0)), ("name", Field::Text("more".to_owned())), ("bytes", Field::Bytes(vec![0]))];
    let steps = vec![
        put("recovery", "good", good.clone()),
        put("recovery", "more", more),
        put("recovery", "no size", named("short")),
        put("recovery", "text size", vec![("name", Field::Text("n".to_owned())), ("size", Field::Text("9".to_owned()))]),
    ];
    assert_eq!(answer(&database.change(steps)), Ok(()));
    assert_eq!(answer(&database.read("recovery", "good", BOTH)), Ok(Some(good.clone())));
    for key in ["no size", "text size"] {
        let failed = format!("the record \"{key}\" of recovery has another form than the one asked for");
        assert_eq!(answer(&database.read("recovery", key, BOTH)), Err(StoreRefusal::Failed(failed)));
    }
    // A field the form does not name is left alone, and the answer is in the form's order.
    let shaped: Record = vec![("name", Field::Text("more".to_owned())), ("size", Field::Number(1.0))];
    assert_eq!(answer(&database.list("recovery", 10, BOTH)), Ok(vec![("good".to_owned(), good), ("more".to_owned(), shaped)]));
}
