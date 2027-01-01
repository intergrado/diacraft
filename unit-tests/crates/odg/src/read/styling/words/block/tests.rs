//! The formulas of a block of words by what the markup says.

use std::sync::Arc;

use super::*;

const T: &str = "TEXTWIDTH(TheText)";

/// No cell at all: the words are left as they are.
const NONE: Formulas = [None, None, None];

fn said(place: Option<Place>) -> WordsSaid {
    WordsSaid { breaks: Some(false), grows_high: Some(false), place, ..WordsSaid::default() }
}

fn formulas(holder: Holder, said: WordsSaid, area: Option<Area>, flips: (bool, bool)) -> Formulas {
    WordBlock::of(holder, said, area.map(Arc::new)).formulas(flips)
}

fn of(cells: [Option<&str>; 3]) -> Formulas {
    cells.map(|cell| cell.map(str::to_owned))
}

fn area() -> Area {
    Area {
        width: "Width*3/4".to_owned(),
        left: "Width*1/8".to_owned(),
        middle: "Width*1/2".to_owned(),
        right: "Width*7/8".to_owned(),
        height: "Height*3/4".to_owned(),
        top: "Height*7/8".to_owned(),
        upright_middle: "Height*1/2".to_owned(),
        bottom: "Height*1/8".to_owned(),
    }
}

#[test]
fn a_stated_place_puts_a_block_as_wide_as_the_words_there() {
    for holder in [Holder::Custom, Holder::Plain] {
        assert_eq!(formulas(holder, said(Some(Place::Left)), None, (false, false)), of([Some(T), Some("Width*0"), Some("TxtWidth*0")]));
        assert_eq!(formulas(holder, said(Some(Place::Center)), None, (false, false)), of([Some(T), None, None]));
        assert_eq!(formulas(holder, said(Some(Place::Right)), None, (false, false)), of([Some(T), Some("Width*1"), Some("TxtWidth*1")]));
    }
}

#[test]
fn a_mirror_changes_the_sides_and_not_the_end_of_the_line() {
    // The pin of the area goes by whether there is exactly one mirror; the pin of the block goes to the other edge where the shape is mirrored left to right, since the block is mirrored with it.
    for (flips, pin, local) in [
        ((true, false), ["Width*1", "Width*1/8"], ["TxtWidth*1", "TxtWidth*0"]),
        ((false, true), ["Width*1", "Width*1/8"], ["TxtWidth*0", "TxtWidth*1"]),
    ] {
        assert_eq!(formulas(Holder::Custom, said(Some(Place::Left)), None, flips), of([Some(T), Some(pin[0]), Some(local[0])]));
        assert_eq!(formulas(Holder::Custom, said(Some(Place::Right)), Some(area()), flips), of([Some(T), Some(pin[1]), Some(local[1])]));
    }
    assert_eq!(formulas(Holder::Custom, said(Some(Place::Left)), None, (true, true)), of([Some(T), Some("Width*0"), Some("TxtWidth*1")]));
}

#[test]
fn with_no_place_the_block_is_no_narrower_than_the_area() {
    let wide = "MAX(Width,TEXTWIDTH(TheText))";
    for place in [None, Some(Place::Justify)] {
        assert_eq!(formulas(Holder::Custom, said(place), None, (false, false)), of([Some(wide), Some("Width*0"), Some("TxtWidth*0")]));
        let centred = WordsSaid { centred: Some(true), ..said(place) };
        assert_eq!(formulas(Holder::Custom, centred, None, (false, false)), of([Some(wide), None, None]));
    }
    let of_area = "MAX(Width*3/4,TEXTWIDTH(TheText))";
    assert_eq!(formulas(Holder::Custom, said(None), Some(area()), (false, false)), of([Some(of_area), Some("Width*1/8"), Some("TxtWidth*0")]));
}

#[test]
fn a_shape_that_grows_hangs_over_on_both_sides() {
    let custom = WordsSaid { grows_high: None, ..said(None) };
    assert_eq!(formulas(Holder::Custom, custom, None, (false, false)), of([Some(T), None, None]));
    assert_eq!(formulas(Holder::Custom, custom, Some(area()), (false, false)), of([Some(T), Some("Width*1/2"), None]));
    let block = WordBlock::of(Holder::Custom, custom, None).with_held_frame().formulas((false, false));
    assert_eq!(block, of([Some("MAX(Width,TEXTWIDTH(TheText))"), Some("Width*0"), Some("TxtWidth*0")]));
    let text_box = WordsSaid { grows_wide: Some(true), ..WordsSaid::default() };
    assert_eq!(formulas(Holder::TextBox, text_box, None, (false, false)), of([Some("MAX(Width,TEXTWIDTH(TheText))"), None, None]));
}

#[test]
fn words_that_break_have_a_block_only_where_a_place_is_stated() {
    let breaks = |place| WordsSaid { breaks: Some(true), ..said(place) };
    assert_eq!(formulas(Holder::Custom, breaks(None), None, (false, false)), NONE);
    assert_eq!(formulas(Holder::Custom, breaks(Some(Place::Justify)), None, (false, false)), NONE);
    let narrow = "MIN(Width,TEXTWIDTH(TheText))";
    assert_eq!(formulas(Holder::Custom, breaks(Some(Place::Right)), None, (false, false)), of([Some(narrow), Some("Width*1"), Some("TxtWidth*1")]));
    assert_eq!(formulas(Holder::TextBox, said(None), None, (false, false)), NONE);
}

#[test]
fn a_shape_that_shrinks_its_words_breaks_them_but_for_a_text_box_that_grows() {
    let shrinks = |said: WordsSaid| WordsSaid { fit: Some(Fit::Shrink), ..said };
    for holder in [Holder::Custom, Holder::Plain, Holder::Connector] {
        assert_eq!(formulas(holder, shrinks(said(None)), None, (false, false)), NONE);
    }
    let grows = WordsSaid { grows_wide: Some(true), ..WordsSaid::default() };
    assert_eq!(formulas(Holder::TextBox, shrinks(grows), None, (false, false)), of([Some("MAX(Width,TEXTWIDTH(TheText))"), None, None]));
}

#[test]
fn stretched_words_and_lines_down_the_height_are_left_as_they_are() {
    assert_eq!(formulas(Holder::Custom, WordsSaid { fit: Some(Fit::Stretch), ..said(Some(Place::Left)) }, None, (false, false)), NONE);
    assert_eq!(formulas(Holder::Plain, WordsSaid { vertical: Some(true), ..said(None) }, None, (false, false)), NONE);
}

#[test]
fn a_connector_keeps_its_pin_and_says_the_place_with_the_local_pin() {
    let place = |place| formulas(Holder::Connector, said(place), None, (false, false));
    assert_eq!(place(Some(Place::Left)), of([Some(T), None, Some("ABS(EndX-BeginX)*0.5")]));
    assert_eq!(place(Some(Place::Right)), of([Some(T), None, Some("TxtWidth-ABS(EndX-BeginX)*0.5")]));
    assert_eq!(place(Some(Place::Center)), of([Some(T), None, None]));
    assert_eq!(place(None), of([Some("MAX(ABS(EndX-BeginX),TEXTWIDTH(TheText))"), None, Some("ABS(EndX-BeginX)*0.5")]));
}

#[test]
fn the_values_are_those_of_words_as_wide_as_the_area() {
    let values = |holder, place, flips| WordBlock::of(holder, said(Some(place)), None).values(flips, [3.0, 0.5, 3.5]);
    assert_eq!(values(Holder::Custom, Place::Left, (false, false)), [3.0, 0.5, 0.0]);
    assert_eq!(values(Holder::Custom, Place::Left, (true, false)), [3.0, 3.5, 3.0]);
    assert_eq!(values(Holder::Custom, Place::Left, (false, true)), [3.0, 3.5, 0.0]);
    assert_eq!(values(Holder::Custom, Place::Right, (false, false)), [3.0, 3.5, 3.0]);
    assert_eq!(values(Holder::Connector, Place::Right, (false, false))[2], 1.5);
}

#[test]
fn an_element_written_as_a_custom_shape_holds_its_frame_and_says_whether_its_words_break() {
    let plain = WordBlock::of(Holder::Plain, WordsSaid { breaks: None, grows_high: None, ..said(None) }, None);
    assert_eq!(
        plain.clone().as_custom(false).formulas((false, false)),
        of([Some("MAX(Width,TEXTWIDTH(TheText))"), Some("Width*0"), Some("TxtWidth*0")])
    );
    assert_eq!(plain.as_custom(true).formulas((false, false)), NONE);
}

#[test]
fn the_alignment_counts_where_nothing_else_places_the_line() {
    let rests = |holder, said| {
        let block = |centred| WordBlock::of(holder, WordsSaid { centred: Some(centred), ..said }, None).formulas((false, false));
        block(true) != block(false)
    };
    assert!(rests(Holder::Custom, said(None)) && rests(Holder::Plain, said(None)) && rests(Holder::Connector, said(None)));
    assert!(!rests(Holder::Custom, said(Some(Place::Right))), "a place is stated");
    assert!(!rests(Holder::Custom, WordsSaid { grows_high: None, ..said(None) }), "it grows, and hangs over on both sides");
    assert!(!rests(Holder::Custom, WordsSaid { breaks: Some(true), ..said(None) }), "its words break");
    assert!(!rests(Holder::TextBox, WordsSaid { grows_wide: Some(true), ..said(None) }));
}
