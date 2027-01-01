//! The file URLs of the items of a pasteboard, gathered one a line within one budget (the macOS client's enumeration, driven here with items of the tests'
//! own; no test reaches a pasteboard).

use std::cell::Cell;
use std::time::{Duration, Instant};

use diacraft_clipboard::ClipboardError;
use diacraft_clipboard::filelist::{MAX_FILE_URLS, UrlData, gather, is_reference};

/// A value an item gives, counting the copies made of it. `said` is the length it claims.
struct Value<'a> {
    bytes: Vec<u8>,
    said: usize,
    copies: &'a Cell<usize>,
}

impl UrlData for Value<'_> {
    fn len(&self) -> usize {
        self.said
    }

    fn copy(&self) -> Vec<u8> {
        self.copies.set(self.copies.get() + 1);
        self.bytes.clone()
    }
}

fn value<'a>(text: &str, copies: &'a Cell<usize>) -> Value<'a> {
    Value { bytes: text.as_bytes().to_vec(), said: text.len(), copies }
}

fn later() -> Instant {
    Instant::now() + Duration::from_secs(5)
}

/// Gathers `items`, each the value it gives (`None`: it has no file URL), with the count the collection says.
fn run(items: &[Option<&str>], cap: usize, copies: &Cell<usize>) -> Result<Option<Vec<u8>>, ClipboardError> {
    gather(items.len(), items.iter(), |item| item.map(|text| value(text, copies)), cap, later(), Instant::now)
}

#[test]
fn the_file_urls_of_several_items_come_in_order_one_a_line() {
    let copies = Cell::new(0);
    let got = run(&[Some("file:///a%0A1"), None, Some(""), Some("file:///b%20%C3%A9")], 64, &copies);
    assert_eq!(got, Ok(Some(b"file:///a%0A1\nfile:///b%20%C3%A9".to_vec())), "encoded characters stay as they are");
    assert_eq!(run(&[None, Some("")], 64, &copies), Ok(None), "no item holds a file");
    assert_eq!(run(&[], 64, &copies), Ok(None));
}

#[test]
fn a_value_holding_more_than_one_line_is_refused() {
    let copies = Cell::new(0);
    for bad in ["file:///a\nfile:///b", "file:///a\r", "file:///a\0", "\nfile:///a"] {
        let got = run(&[Some("file:///ok"), Some(bad)], 1_000, &copies);
        assert!(matches!(&got, Err(ClipboardError::Failed(why)) if why.contains("line break")), "{bad:?}: {got:?}");
    }
}

#[test]
fn one_budget_of_bytes_covers_every_item_and_nothing_past_it_is_copied() {
    let copies = Cell::new(0);
    // Two of ten bytes, the line break between them, and ten more are past 25.
    let got = run(&[Some("file:///a1"), Some("file:///b2"), Some("file:///c3")], 25, &copies);
    assert_eq!(got, Err(ClipboardError::TooLarge { limit: 25 }));
    assert_eq!(copies.get(), 2);
    // An item whose copy is longer than it said is refused too.
    let lying = gather(1, [()], |()| Some(Value { bytes: vec![b'x'; 100], said: 1, copies: &copies }), 8, later(), Instant::now);
    assert_eq!(lying, Err(ClipboardError::TooLarge { limit: 8 }));
}

#[test]
fn the_items_asked_are_bounded_whether_or_not_they_hold_anything() {
    let asked = Cell::new(0);
    let ask = |()| -> Option<Value<'_>> {
        asked.set(asked.get() + 1);
        None
    };
    // The collection's own count refuses before any item is asked.
    let many = MAX_FILE_URLS + 1;
    let got = gather(many, std::iter::repeat_n((), many), ask, 1_000, later(), Instant::now);
    assert!(matches!(&got, Err(ClipboardError::Failed(why)) if why.contains("items")), "{got:?}");
    assert_eq!(asked.get(), 0);
    // A collection that says fewer than it gives is stopped at the bound.
    let got = gather(1, std::iter::repeat_n((), 1_000_000), ask, 1_000, later(), Instant::now);
    assert_eq!(got, Err(ClipboardError::Failed(format!("the list holds more than {MAX_FILE_URLS} items"))));
    assert_eq!(asked.get(), MAX_FILE_URLS);
    let copies = Cell::new(0);
    let empty: Vec<Option<&str>> = vec![Some(""); MAX_FILE_URLS];
    assert_eq!(run(&empty, 1_000, &copies), Ok(None));
    assert_eq!(copies.get(), 0);
}

#[test]
fn the_deadline_is_looked_at_before_each_item_is_asked_and_after_it_answers() {
    let start = Instant::now();
    let deadline = start + Duration::from_secs(1);
    // Past before the first item: nothing is asked.
    let asked = Cell::new(0);
    let got = gather(
        1,
        [()],
        |()| -> Option<Value<'_>> {
            asked.set(asked.get() + 1);
            None
        },
        100,
        deadline,
        || deadline,
    );
    assert_eq!((got, asked.get()), (Err(ClipboardError::Timeout), 0));
    // Past while the last item answers: its answer is not taken, whatever it is.
    let copies = Cell::new(0);
    for answer in [None, Some(""), Some("file:///a")] {
        let now = Cell::new(start);
        let ask = |()| {
            now.set(deadline);
            answer.map(|text| value(text, &copies))
        };
        assert_eq!(gather(1, [()], ask, 100, deadline, || now.get()), Err(ClipboardError::Timeout), "{answer:?}");
    }
    assert_eq!(copies.get(), 0);
}

/// A URL that names a file by reference is told from one that names it by its path, whatever stands in the path.
#[test]
fn a_reference_is_told_from_a_path() {
    for url in ["file:///.file/id=6571367.2773272", "FILE:///.file/id=6571367.2773272/"] {
        assert!(is_reference(url.as_bytes()), "{url}");
    }
    for url in ["file:///Users/a/l1.txt", "file:///Users/a/.file/id=1", "file:///.file", "file:///.file/id", "https://example.org/.file/id=1", ""] {
        assert!(!is_reference(url.as_bytes()), "{url}");
    }
}
