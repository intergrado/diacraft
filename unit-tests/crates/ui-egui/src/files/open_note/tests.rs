use diacraft_engine::import::words;

use super::*;

/// A result of `file.open` for a diagram, with the `imported` field of `notes`.
fn result(name: &str, notes: Value, routed: u64) -> Value {
    json!({ "file": { "variant": "drawio" }, "imported": { "name": name, "notes": notes, "routed": routed, "left_unrouted": 0 } })
}

/// **The card is the engine's words for the `imported` field, exactly**: the first sentence names the file, then a sentence for each class that applies, in the engine's order, with the
/// count, and the sentences that the routing adds follow. The window says nothing of its own.
#[test]
fn the_card_is_the_engines_words_for_the_imported_field() {
    let notes = json!([
        { "class": "drawio_shape_approximated", "count": 12, "cases": ["mxgraph.aws4.resourceIcon 8", "mxgraph.kubernetes.icon 4"], "libraries": [["mxgraph.aws4", 8], ["mxgraph.kubernetes", 4]] },
        { "class": "drawio_picture_not_embedded", "count": 3, "cases": [] },
    ]);
    let said = parts_of(&result("flow.drawio", notes.clone(), 40));
    let imported = Imported::from_json(&result("flow.drawio", notes, 40)["imported"]).unwrap();
    assert_eq!(said, words(&imported));
    assert_eq!(said.len(), 4, "the first, two classes and the routing: {said:?}");
    assert_eq!(said[0], "flow.drawio was opened as a new drawing. Save asks before it replaces flow.drawio.");
    assert_eq!(
        said[1],
        "12 shapes from shape libraries DiaCraft does not draw are shown as rectangles: 8 of mxgraph.aws4 and 4 of mxgraph.kubernetes."
    );
    assert!(said[3].starts_with("40 right-angle connectors were routed by DiaCraft"), "{}", said[3]);
    // The status bar's list is the sentences after the first, and its count is theirs.
    assert_eq!(sentences_of(&result("flow.drawio", json!([]), 0)), Some(0));
    assert_eq!(sentences_of(&result("flow.drawio", json!([{ "class": "drawio_unknown_element", "count": 900, "cases": [] }]), 2)), Some(2));
}

/// A result that is no import's has no card, and a result that is not the engine's says nothing and does not stop the window.
#[test]
fn a_result_that_is_no_import_has_no_card() {
    for odd in [
        json!({}),
        json!(null),
        json!({ "imported": null }),
        json!({ "imported": 3 }),
        json!({ "imported": { "name": "x" } }),
        json!({ "imported": { "name": "x", "notes": [{ "class": 1 }], "routed": 0, "left_unrouted": 0 } }),
        json!({ "file": { "variant": "vsdx", "warnings": ["a note"], "warning_count": 1 } }),
    ] {
        assert!(parts_of(&odd).is_empty(), "{odd}");
        assert_eq!(sentences_of(&odd), None, "{odd}");
    }
}

/// A sentence is held to a limit and the number of sentences too, so a result that is not the engine's cannot put a page of text over the drawing.
#[test]
fn a_card_is_held_to_a_limit_of_sentences_and_of_words() {
    let long = "x".repeat(PART_CHARS * 3);
    let many: Vec<Value> = (0..MAX_NOTES * 2).map(|n| json!({ "class": format!("class_{n}"), "count": 1, "cases": [] })).collect();
    let said = parts_of(&result(&long, Value::Array(many), 1));
    assert!(said.len() <= MOST_PARTS, "{}", said.len());
    assert!(said.iter().all(|part| part.chars().count() <= PART_CHARS + 8), "no sentence past the limit");
}

/// A class this DiaCraft has no sentence for is still said, in a sentence of its own, never dropped: the engine's words, whatever the class is.
#[test]
fn a_class_with_no_sentence_is_still_said() {
    let said = parts_of(&result("a.drawio", json!([{ "class": "drawio_from_the_future", "count": 2, "cases": [] }]), 0));
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[1].contains("drawio_from_the_future") && said[1].starts_with("2 notes"), "{}", said[1]);
}
