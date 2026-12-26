//! The words of the notes of a save.

use super::SaveNote;

/// The note of one field says that the field is plain text, and the note of two that they are: the count, the verbs and the pronouns agree.
#[test]
fn the_note_of_fields_written_as_text_agrees_with_its_count() {
    let note = |fields| SaveNote::FieldAsText { page: 0, shape: 4, fields }.to_string();
    assert_eq!(note(1), "1 field of shape 4 on page 1 is plain text for other programs. DiaCraft still reads it as a field");
    assert_eq!(note(2), "2 fields of shape 4 on page 1 are plain text for other programs. DiaCraft still reads them as fields");
}

/// The words a person can read of each note that was rewritten, and which the notes before them did not say to a person.
#[test]
fn a_rewritten_note_says_to_a_person_what_happened() {
    let cases = [
        (
            SaveNote::RouteDroppedForVersion { page: 2, shape: 7 },
            "the route of connector 7 on page 3 was not saved: this file is of an early version of the format, which holds the two ends alone",
        ),
        (SaveNote::MetaNotUpdated, "the file's title, author and dates could not be changed, and stay as they were"),
        (
            SaveNote::FieldWritten { page: 0, shape: 3, element: "author-name" },
            "a field in shape 3 on page 1 shows other words now, so it was saved as plain text",
        ),
        (
            SaveNote::TextElementsNotWritten { page: 0, shape: 3, elements: 1 },
            "1 link or mark in the text of shape 3 on page 1 was not saved. The words were saved",
        ),
        (
            SaveNote::TextElementsNotWritten { page: 0, shape: 3, elements: 2 },
            "2 links or marks in the text of shape 3 on page 1 were not saved. The words were saved",
        ),
        (
            SaveNote::TextMarkupUnbound { page: 0, shape: 3, elements: 2 },
            "2 links or marks in the text of shape 3 on page 1, made by another program, were not saved. The words were saved",
        ),
        (SaveNote::StyleAttributesNotWritten { attributes: 1 }, "1 setting of the text styles, made by another program, was not saved"),
        (SaveNote::StyleAttributesNotWritten { attributes: 3 }, "3 settings of the text styles, made by another program, were not saved"),
        (
            SaveNote::DocumentDataUnwritten { definitions: 1, layers: 2, styles: 0, containers: 0 },
            "the file it came from held 1 named definition, 2 layers that this file does not hold. The drawing keeps them",
        ),
        (
            SaveNote::NewShapeUnwritten { page: 0, shape: 9, attributes: 2, elements: 1 },
            "shape 9 on page 1 had settings of another program that this file does not hold. The drawing keeps them",
        ),
    ];
    for (note, words) in cases {
        assert_eq!(note.to_string(), words, "{}", note.class());
        assert!(!note.to_string().contains('`'), "{note}");
        for word in note.to_string().to_lowercase().split(|c: char| !c.is_alphanumeric()) {
            assert!(
                !["element", "attribute", "namespace", "prefix", "markup", "writer", "reader", "model", "specification"]
                    .iter()
                    .any(|term| word == *term || word == format!("{term}s")),
                "{word}: {note}"
            );
        }
    }
}

/// The shapes that are named and those that are only counted stand in one sentence, so that a language can order them, and the sentence for one shape speaks of one.
#[test]
fn a_note_of_shapes_with_an_id_twice_names_them_and_counts_the_rest() {
    let said = |shapes: Vec<u32>, count: usize| SaveNote::DuplicateIds { page: 0, shapes, count }.to_string();
    assert!(said(vec![2], 1).starts_with("1 shape on page 1 (shape 2) holds a DiaCraft id"), "{}", said(vec![2], 1));
    assert!(said(vec![2], 1).ends_with("and is read without DiaCraft's data"), "{}", said(vec![2], 1));
    assert!(said(vec![2, 3], 2).starts_with("2 shapes on page 1 (shapes 2, 3) hold a DiaCraft id"), "{}", said(vec![2, 3], 2));
    assert!(said(vec![2, 3], 6).starts_with("6 shapes on page 1 (shapes 2, 3 and 4 more) hold a DiaCraft id"), "{}", said(vec![2, 3], 6));
}

/// The ends of a line in a group that are joined to shapes are a sentence of their own.
#[test]
fn a_note_of_lines_kept_as_groups_says_of_their_ends_in_a_sentence() {
    let said = SaveNote::LineGroups { page: 0, groups: 2, glued: 3 }.to_string();
    let sentences: Vec<&str> = said.split("; ").collect();
    assert_eq!(sentences.get(1), Some(&"3 ends are joined to shapes, which other programs do not show either"), "{said}");
    assert_eq!(sentences.get(2), Some(&"DiaCraft reads them from its own data in the file"), "{said}");
    assert_eq!(SaveNote::LineGroups { page: 0, groups: 2, glued: 0 }.to_string().split("; ").count(), 2);
}

/// A note holds the page's place in the file, which starts at 0; a person, and the engine's own notes, count the pages from 1.
#[test]
fn a_note_names_the_first_page_of_the_file_page_1() {
    let notes = [
        SaveNote::ShearDropped { page: 0, shape: 2 },
        SaveNote::RouteNotWritten { page: 0, shape: 2 },
        SaveNote::RouteNotWrittenNoPath { page: 0, shape: 2 },
        SaveNote::RouteDroppedForVersion { page: 0, shape: 2 },
        SaveNote::PathNotWritten { page: 0, shape: 2 },
        SaveNote::ObjectWords { page: 0, shape: 2 },
        SaveNote::DuplicateIds { page: 0, shapes: vec![2], count: 1 },
        SaveNote::NewShapeUnwritten { page: 0, shape: 2, attributes: 1, elements: 0 },
        SaveNote::LineGroups { page: 0, groups: 1, glued: 0 },
        SaveNote::GlueByData { page: 0, rows: 1 },
        SaveNote::GlueLeftOut { page: 0, rows: 1 },
        SaveNote::GroupFrameNotKept { page: 0, shape: 2, glued: Vec::new(), glued_total: 0 },
        SaveNote::OutlineApproximated { page: 0, shape: 2 },
        SaveNote::ObjectStandIn { page: 0, shape: 2 },
        SaveNote::SceneTurnApproximate { page: 0, shape: 2 },
        SaveNote::LinePatternSolid { page: 0, shape: 2 },
        SaveNote::FieldWritten { page: 0, shape: 2, element: "author-name" },
        SaveNote::TextLinksLeftOut { page: 0, shape: 2, links: 1 },
        SaveNote::TextElementsNotWritten { page: 0, shape: 2, elements: 1 },
        SaveNote::TextMarkupUnbound { page: 0, shape: 2, elements: 1 },
        SaveNote::FieldAsText { page: 0, shape: 2, fields: 1 },
        SaveNote::TextShownPlain { page: 0, shape: 2, shapes: 1 },
    ];
    for note in &notes {
        let words = note.to_string();
        assert!(words.contains("page 1") && !words.contains("page 0"), "{}: {words}", note.class());
    }
}
