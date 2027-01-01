//! The tests of the kind of a copy in its details.

use super::super::Snapshot;
use super::*;

/// The details of a copy as a start reads them, with `more` among them.
fn details(more: &str) -> Snapshot {
    serde_json::from_str(&format!(r#"{{"title":"Plan","original":null,"saved":"2026-12-12T00:00:00Z"{more}}}"#)).unwrap()
}

/// The details of 0.3.0 name no kind, and hold a drawing.
#[test]
fn details_that_name_no_kind_are_a_drawings() {
    assert_eq!(details("").kind, CopyKind::Drawing);
    assert!(details("").masters.is_empty());
}

/// What a newer version wrote is a copy that this one cannot open, whatever the word is, and not details that cannot be read.
#[test]
fn a_kind_this_version_does_not_know_is_unknown() {
    for word in ["autosave".to_owned(), String::new(), "Drawing".to_owned(), "x".repeat(300)] {
        assert_eq!(details(&format!(r#","kind":"{word}""#)).kind, CopyKind::Unknown, "{word}");
    }
}

/// Every kind is written, the drawing's too, and read back.
#[test]
fn the_kind_is_always_written() {
    for (kind, word) in [(CopyKind::Drawing, "drawing"), (CopyKind::Stencil, "stencil")] {
        let written = serde_json::to_value(Snapshot { kind, ..details("") }).unwrap();
        assert_eq!(written["kind"], word);
        assert_eq!(serde_json::from_value::<Snapshot>(written).unwrap().kind, kind);
    }
}
