use diacraft_engine::draw::MAX_TEXT_EDITS;

use super::*;

/// The edits and the formats that make `next` of `text`, each `(start, end, letters)` and `(start, end)`.
type Made = (Vec<(usize, usize, String)>, Vec<(usize, usize)>);

fn bold() -> Option<Arc<TextFormat>> {
    Some(Arc::new(TextFormat { bold: Some(true), ..TextFormat::default() }))
}

fn kept(from: usize, count: usize) -> Piece {
    Piece { first: Letter::Kept(from), count, format: None }
}

fn new(from: usize, count: usize) -> Piece {
    Piece { first: Letter::New(from), count, format: None }
}

fn state(text: &str, pieces: &[Piece]) -> State {
    assert_eq!(text.chars().count(), pieces.iter().map(|piece| piece.count).sum::<usize>(), "{text:?}");
    State { text: Arc::from(text), pieces: pieces.to_vec() }
}

fn made(text: &State, next: &State) -> Option<Made> {
    let changes = text.to(next)?;
    assert_eq!(changes.text(), &*next.text);
    let edits = changes.on(&text.text).0.iter().map(|edit| (edit.start, edit.end, edit.text.clone())).collect();
    Some((edits, changes.formats().iter().map(|range| (range.start, range.end)).collect()))
}

fn edit(start: usize, end: usize, text: &str) -> (usize, usize, String) {
    (start, end, text.to_owned())
}

/// Letters like the ones beside them are told apart: what changed is where it was typed.
#[test]
fn a_text_is_made_of_an_earlier_one_letter_by_letter() {
    let text = state("aaxx", &[kept(0, 2), new(0, 2)]);
    assert_eq!(made(&text, &text), Some((vec![], vec![])));
    assert_eq!(made(&text, &state("aaaxx", &[kept(0, 1), new(2, 1), kept(1, 1), new(0, 2)])), Some((vec![edit(1, 1, "a")], vec![])));
    assert_eq!(made(&text, &state("axyx", &[kept(1, 1), new(0, 1), new(5, 1), new(1, 1)])), Some((vec![edit(0, 1, ""), edit(3, 3, "y")], vec![])));
    // Letters numbered one after the other of which only some are there.
    assert_eq!(made(&text, &state("aaxxyz", &[kept(0, 2), new(0, 4)])), Some((vec![edit(4, 4, "yz")], vec![])));
}

#[test]
fn letters_take_the_format_they_stand_by_and_say_another() {
    let text = state("axb", &[kept(0, 1), new(0, 1).with(bold()), kept(1, 1)]);
    // Letters typed in a format say it, whatever they stand by; the ones that stay say none.
    assert_eq!(made(&text, &state("axyb", &[kept(0, 1), new(0, 2).with(bold()), kept(1, 1)])), Some((vec![edit(2, 2, "y")], vec![(2, 3)])));
    assert_eq!(made(&text, &state("ayb", &[kept(0, 1), new(1, 1).with(bold()), kept(1, 1)])), Some((vec![edit(1, 2, "y")], vec![(1, 2)])));
    assert_eq!(
        made(&text, &state("yaxb", &[new(1, 1).with(bold()), kept(0, 1), new(0, 1).with(bold()), kept(1, 1)])),
        Some((vec![edit(0, 0, "y")], vec![(0, 1)]))
    );
    // A letter that stayed and is bold now.
    let raised = state("axb", &[kept(0, 1), new(0, 1).with(bold()), kept(1, 1).with(bold())]);
    assert_eq!(made(&text, &raised), Some((vec![], vec![(2, 3)])));
}

/// A command gives a format and takes none away, so such a text is not made by a step of its own.
#[test]
fn no_changes_make_letters_plain_that_would_be_formatted() {
    let text = state("axb", &[kept(0, 1), new(0, 1).with(bold()), kept(1, 1)]);
    assert_eq!(made(&text, &state("axb", &[kept(0, 1), new(0, 1), kept(1, 1)])), None, "the letter itself");
    assert_eq!(made(&text, &state("axyb", &[kept(0, 1), new(0, 1).with(bold()), new(1, 1), kept(1, 1)])), None, "one behind it");
    assert_eq!(made(&text, &state("ayb", &[kept(0, 1), new(1, 1), kept(1, 1)])), None, "one in its place");
    assert_eq!(made(&state("a", &[new(0, 1).with(bold())]), &state("ya", &[new(1, 1), new(0, 1).with(bold())])), None, "one before the first letter");
}

/// A letter of the shape that comes back has the format it had there, which a letter typed has not.
#[test]
fn no_changes_bring_a_letter_of_the_shape_back() {
    assert_eq!(made(&state("a", &[kept(0, 1)]), &state("ab", &[kept(0, 2)])), None);
}

/// Letters in place of others that end as they do go in before those, behind a letter that may have another format than theirs.
#[test]
fn letters_put_in_before_the_same_letters_take_the_format_of_the_one_before() {
    let text = state("ax", &[new(0, 1).with(bold()), new(1, 1)]);
    let plain = state("ayx", &[new(0, 1).with(bold()), new(5, 2)]);
    assert_eq!(made(&text, &plain), None);
    assert_eq!(made(&state("ax", &[new(0, 2)]), &state("ayx", &[new(0, 1), new(5, 2)])), Some((vec![edit(1, 1, "y")], vec![])));
}

/// More places than a step takes are one place, with no format.
#[test]
fn a_text_with_too_many_places_is_made_where_it_has_no_formats() {
    let count = MAX_TEXT_EDITS + 1;
    let text = state(&"a".repeat(count), &[kept(0, count)]);
    let next = |format: Option<Arc<TextFormat>>| {
        let pieces: Vec<Piece> = (0..count).flat_map(|n| [kept(n, 1), new(2 * n, 1).with(format.clone())]).collect();
        state(&"ax".repeat(count), &pieces)
    };
    assert_eq!(made(&text, &next(None)).map(|(edits, _)| edits.len()), Some(1));
    assert_eq!(made(&text, &next(bold())), None);
}

#[test]
fn what_a_file_cannot_hold_is_left_out_with_its_letters() {
    let text = state("a\u{1b}bc\u{7}", &[kept(0, 1), new(0, 3), new(9, 1)]);
    assert_eq!(text.stored(), state("abc", &[kept(0, 1), new(1, 2)]));
    let clean = state("abc", &[kept(0, 1), new(1, 2)]);
    assert_eq!(clean.stored(), clean);
}

#[test]
fn letters_are_held_together_in_their_order_and_their_format() {
    let text = state("abcde", &[kept(0, 2), new(4, 2), new(9, 1).with(bold())]);
    for (letters, held) in [
        (vec![kept(1, 1)], true),
        (vec![kept(1, 1), new(4, 1)], true),
        (vec![new(5, 1), new(9, 1).with(bold())], true),
        (vec![new(5, 1), new(9, 1)], false),
        (vec![new(5, 2)], false),
        (vec![new(4, 1), kept(1, 1)], false),
        (vec![new(9, 1).with(bold()), new(10, 1).with(bold())], false),
        (vec![], false),
    ] {
        assert_eq!(text.holds(&letters), held, "{letters:?}");
    }
}
