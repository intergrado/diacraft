use super::*;

/// `(base, before, after)` of the paragraph of the character before `caret`.
fn split(text: &str, caret: usize) -> Option<(usize, &str, &str)> {
    paragraph_at(text, caret).map(|p| (p.base, p.before, p.after))
}

#[test]
fn only_the_paragraph_of_the_typed_character_is_read() {
    assert_eq!(split("ab\ncd ef\ngh", 6), Some((3, "cd ", "ef")));
    assert_eq!(split("ab\ncd ef\ngh", 11), Some((9, "gh", "")));
    assert_eq!(split("é x", 3), Some((0, "é x", "")));
}

#[test]
fn a_line_end_typed_ends_its_paragraph() {
    assert_eq!(split("ab\ncd", 3), Some((0, "ab\n", "")));
}

#[test]
fn a_caret_before_the_first_character_or_past_the_last_has_no_paragraph() {
    assert_eq!(split("ab", 0), None);
    assert_eq!(split("ab", 3), None);
    assert_eq!(split("", 1), None);
}

/// The places of the shape's `count` characters as the editor shows them once `changes` were made: each its own, and for a character put in the one replaced, or the one before.
fn shown(changes: &[TextEdit], count: usize) -> Vec<usize> {
    let mut places = Vec::new();
    let mut from = 0;
    for change in changes {
        places.extend(from..change.start);
        let of = if change.end > change.start { change.start } else { change.start.saturating_sub(1) };
        places.extend(change.text.chars().map(|_| of));
        from = change.end;
    }
    places.extend(from..count);
    places
}

/// Every one or two changes of a text of six characters, each of which takes out up to six and puts in up to two: each character of the editor's text is found among the shape's.
#[test]
fn a_character_of_the_editor_is_found_among_the_shapes_after_any_two_changes() {
    let count = 6;
    let changes_from = |from: usize| {
        (from..=count)
            .flat_map(move |start| (start..=count).flat_map(move |end| ["", "é", "é…"].map(|text| TextEdit { start, end, text: text.to_owned() })))
    };
    let mut cases = 0;
    for first in changes_from(0) {
        let twos = changes_from(first.end).map(|second| vec![first.clone(), second]);
        for changes in std::iter::once(vec![first.clone()]).chain(twos) {
            let places = shown(&changes, count);
            for (at, place) in places.iter().enumerate() {
                assert_eq!(shape_char(&changes, at), Some(*place), "{changes:?} {at}");
                assert_eq!(shape_point(&changes, at + 1), Some(place + 1), "{changes:?} {at}");
                cases += 1;
            }
        }
    }
    assert!(cases > 5_000, "{cases}");
    assert_eq!(shape_point(&[], 0), None);
}
