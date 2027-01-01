use super::*;
use crate::draw::data_graphic::definition::{Item, ItemType};

fn bar_with(label: &str, value: &str) -> Board {
    let mut item = Item::new(ItemType::DataBar, "{Progress}");
    "Progress bar".clone_into(&mut item.style);
    item.details = vec![("Label Position".to_owned(), label.to_owned()), ("Value Position".to_owned(), value.to_owned())];
    draw(&item, "Progress", (String::new(), None), Linked::No)
}

/// The box of the part called `name`: left, top, width and height.
fn frame_of(board: &Board, name: &str) -> (f64, f64, f64, f64) {
    board.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part {name}")).frame
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-9, "{what}: {got}, wanted {want}");
}

#[test]
fn a_label_and_a_value_both_on_the_bar_stand_three_units_in_from_its_ends() {
    let board = bar_with("Interior", "Interior");
    let bar = frame_of(&board, "track");
    let (label, value) = (frame_of(&board, "label"), frame_of(&board, TAG_PART));
    close(label.0, bar.0 + 3.0, "the label begins inside the bar's left end");
    close(label.0 + label.2, bar.0 + bar.2 * 0.5, "the label ends at the middle");
    close(value.0, bar.0 + bar.2 * 0.5, "the value begins at the middle");
    close(value.0 + value.2, bar.0 + bar.2 - 3.0, "the value ends inside the bar's right end");
}

#[test]
fn one_word_alone_on_the_bar_stays_in_its_middle() {
    for board in [bar_with("Not Shown", "Interior"), bar_with("Interior", "Not Shown")] {
        let bar = frame_of(&board, "track");
        let word = board.parts.iter().find(|part| part.name == "label" || part.name == TAG_PART).expect("a word").frame;
        close(word.0, bar.0, "from the bar's left end");
        close(word.2, bar.2, "over the whole bar");
    }
}
