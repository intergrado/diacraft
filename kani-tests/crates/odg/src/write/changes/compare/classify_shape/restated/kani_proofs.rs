//! Kani proofs of the notes that an edit of a line end, of a margin or of a fill makes of the cells beside it ([`of_a_size`], [`of_a_margin`] and [`of_a_fill`]).
//!
//! [`cells`] calls them once for each of its eight cells, so that it makes one note of a cell at the most. **Not proved here:** [`cells`] itself, which finds the cells by their names in a list and in a map (traps
//! of `docs/proofs.md`), and leaves out the note of a cell that the data of the shape cannot hold. A unit test goes over every edit of two cells. That the note is one a read holds to under any style above the shape is
//! proved in `ext::tier3::markup_cell`.

use super::*;

/// Any of what a shape holds of a cell.
fn any_held() -> Held {
    let held = match kani::any::<u8>() {
        0 => Held::Nothing,
        1 => Held::Value,
        _ => Held::Formula,
    };
    // No arm for the rest: another variant does not compile until it is drawn above.
    match held {
        Held::Nothing | Held::Value | Held::Formula => held,
    }
}

/// Any of what an edit writes of a fill, with any number of the pattern.
fn any_kind() -> Kind {
    let kind = match kani::any::<u8>() {
        0 => Kind::Gradient,
        1 => Kind::Empty,
        2 => Kind::Plain,
        3 => Kind::Pattern(kani::any()),
        _ => Kind::Unwritten,
    };
    match kind {
        Kind::Gradient | Kind::Empty | Kind::Plain | Kind::Pattern(_) | Kind::Unwritten => kind,
    }
}

/// [`of_a_size`] for **every** end and size and none: a note just where the end is written. A line that has the end is noted with the size as it is, or with 2 where none is said, and one that has none is noted with none.
#[kani::proof]
fn a_size_has_a_note_just_where_its_end_is_written() {
    let is_written: bool = kani::any();
    let (arrow, size): (Option<f64>, Option<f64>) = (kani::any(), kani::any());
    let said = of_a_size(is_written, arrow, size);
    assert!(said.is_some() == is_written);
    let has_no_end = match arrow {
        None => true,
        Some(number) => number == 0.0,
    };
    match said {
        Some(Said::Number(number)) => {
            assert!(!has_no_end);
            assert!(match size {
                Some(size) => number.to_bits() == size.to_bits(),
                None => number == 2.0,
            });
        }
        Some(Said::Nothing) => {
            assert!(has_no_end);
        }
        Some(Said::Unjudged) => {
            assert!(false, "a size is always judged");
        }
        None => {}
    }
    let (is_number, is_nothing) = (matches!(said, Some(Said::Number(_))), matches!(said, Some(Said::Nothing)));
    kani::cover!(is_number & size.is_none(), "an end of the middle size");
    kani::cover!(is_number & size.is_some(), "an end of a size of its own");
    kani::cover!(is_nothing & arrow.is_some(), "an end that is taken away");
    kani::cover!(said.is_none(), "an end that is not written");
}

/// [`of_a_margin`] for **every** margin and none: a note just where the margins are written, of what is written of this one.
#[kani::proof]
fn a_margin_has_a_note_just_where_the_margins_are_written() {
    let (is_written, written): (bool, Option<f64>) = (kani::any(), kani::any());
    let said = of_a_margin(is_written, written);
    assert!(said.is_some() == is_written);
    match said {
        Some(Said::Number(number)) => {
            assert!(written.is_some_and(|written| written.to_bits() == number.to_bits()));
        }
        Some(Said::Nothing) => {
            assert!(written.is_none());
        }
        Some(Said::Unjudged) => {
            assert!(false, "a margin is always judged");
        }
        None => {}
    }
    let (is_number, is_nothing) = (matches!(said, Some(Said::Number(_))), matches!(said, Some(Said::Nothing)));
    kani::cover!(is_number, "a margin that is written");
    kani::cover!(is_nothing, "a margin of which nothing is written");
    kani::cover!(said.is_none(), "no note");
}

/// [`of_a_fill`] for **every** kind of fill, every number of the pattern, and all that the shape may hold: the pattern and the switch have a note just where the edit writes the markup that says them. A fill of one color is a
/// pattern of 1 and no fill one of 0, each with the switch off. Beside a gradient the pattern is not judged, and the switch is on, or not judged where the shape holds none. A pattern that is a plain value is never judged.
#[kani::proof]
fn the_notes_of_a_fill_say_what_its_markup_gives() {
    let (kind, held): (Kind, [Held; 2]) = (any_kind(), [any_held(), any_held()]);
    let [pattern, switch] = of_a_fill(kind, held);
    // The edit of the pattern itself writes a cell of its own, which is no note's. A pattern that no attribute says writes nothing.
    let writes = match kind {
        Kind::Gradient | Kind::Empty | Kind::Plain | Kind::Pattern(None) => [true, true],
        Kind::Pattern(Some(number)) => [false, (number == 0.0) | (number == 1.0)],
        Kind::Unwritten => [false, false],
    };
    assert!(pattern.is_some() == writes[0]);
    assert!(switch.is_some() == writes[1]);
    let of_the_markup = match kind {
        Kind::Empty => Some(0.0),
        Kind::Plain => Some(1.0),
        _ => None,
    };
    let (is_value, is_gone) = (matches!(held[0], Held::Value), matches!(held[1], Held::Nothing));
    match pattern {
        Some(Said::Number(number)) => {
            assert!((of_the_markup == Some(number)) & !is_value);
        }
        Some(Said::Nothing) => {
            assert!(false, "a fill has a pattern");
        }
        Some(Said::Unjudged) => {
            assert!(of_the_markup.is_none() | is_value);
        }
        None => {}
    }
    let is_gradient = matches!(kind, Kind::Gradient);
    match switch {
        Some(Said::Number(number)) => {
            assert!((number == 0.0) | (number == 1.0));
            assert!((number == 1.0) == is_gradient);
        }
        Some(Said::Nothing) => {
            assert!(false, "a fill says the switch");
        }
        Some(Said::Unjudged) => {
            assert!(matches!(kind, Kind::Pattern(None)) | (is_gradient & is_gone));
        }
        None => {}
    }
    let (is_plain, is_pattern) = (matches!(kind, Kind::Plain), matches!(kind, Kind::Pattern(Some(_))));
    let (is_on, is_off) = (switch == Some(Said::Number(1.0)), switch == Some(Said::Number(0.0)));
    let (is_empty, is_kept) = (pattern == Some(Said::Number(0.0)), pattern == Some(Said::Unjudged));
    let is_unjudged = switch == Some(Said::Unjudged);
    kani::cover!(is_gradient & is_unjudged, "a switch that is gone beside a gradient");
    kani::cover!(is_on, "a switch that is on");
    kani::cover!(is_empty & is_off, "no fill");
    kani::cover!(is_plain & is_kept, "a plain value beside a fill of one color");
    kani::cover!(is_pattern & pattern.is_none() & is_off, "the switch beside a pattern that is written");
    kani::cover!(is_pattern & switch.is_none(), "a pattern that no attribute says");
}
