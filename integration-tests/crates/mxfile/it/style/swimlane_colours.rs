//! The colour word `swimlane` (S-R17): the same key of the lane the cell stands in.

use diacraft_mxfile::style::{Colour, Paints, Parent};

use crate::style::style_vectors::style_strings::{BAD, Run, paints, rgb};

#[test]
fn s_r17_swimlane_names_the_same_key_of_the_lane() {
    let mut run = Run::new();
    let lane = run.shape(";shape=swimlane;fillColor=#123456;strokeColor=#234567;gradientColor=#456789");
    let lane_paints = paints(&lane);
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane;gradientColor=swimlane");
    let p = card.paints(Parent::Cell(&lane_paints));
    assert_eq!((p.fill, p.stroke, p.gradient), (Some(rgb(0x12, 0x34, 0x56)), Some(rgb(0x23, 0x45, 0x67)), Some(rgb(0x45, 0x67, 0x89))));
    // The lane's gradient does not come with its fill.
    let plain = run.shape(";fillColor=swimlane").paints(Parent::Cell(&lane_paints));
    assert_eq!((plain.fill, plain.gradient), (Some(rgb(0x12, 0x34, 0x56)), None));
    assert_eq!(run.warning(BAD).0, 0, "the word is a colour and warns nothing");
}

#[test]
fn s_r17_swimlane_is_no_colour_in_any_other_key() {
    let mut run = Run::new();
    let lane = run.shape("swimlane;fillColor=#123456;strokeColor=#234567;fontColor=#345678");
    let lane_paints = paints(&lane);
    let card =
        run.shape(";fontColor=swimlane;labelBackgroundColor=swimlane;swimlaneFillColor=light-dark(swimlane,#000000);labelBorderColor=swimlane");
    let p = card.paints(Parent::Cell(&lane_paints));
    assert_eq!(
        (p.font, p.label_background, p.swimlane_fill, p.label_border),
        (Some(Colour::BLACK), Some(Colour::WHITE), Some(Colour::WHITE), Some(Colour::BLACK))
    );
    let (count, mut cases) = run.warning(BAD);
    cases.sort();
    assert_eq!(
        (count, cases),
        (4, vec!["fontColor".to_owned(), "labelBackgroundColor".to_owned(), "labelBorderColor".to_owned(), "swimlaneFillColor".to_owned()])
    );
}

#[test]
fn s_r17_swimlane_of_a_lane_that_names_itself_is_no_colour_whatever_the_outer_lane_has() {
    let mut run = Run::new();
    let outer = run.shape(";shape=swimlane;fillColor=#111111;strokeColor=#222222");
    let outer_paints = paints(&outer);
    let own = run.shape(";shape=swimlane;fillColor=swimlane;strokeColor=swimlane");
    let own_paints = own.paints(Parent::Cell(&outer_paints));
    assert_eq!((own_paints.fill, own_paints.stroke), (None, None), "the lane finds itself");
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
    let p = card.paints(Parent::Cell(&own_paints));
    assert_eq!((p.fill, p.stroke), (None, None));
    assert_eq!(run.warning(BAD).0, 0);
}

#[test]
fn s_r17_swimlane_takes_a_table_and_a_table_row_as_a_lane_and_passes_other_cells() {
    let mut run = Run::new();
    for shape in ["swimlane", "table", "tableRow"] {
        let lane = run.shape(&format!(";shape={shape};fillColor=#aa00aa;strokeColor=#00aa00"));
        let lane_paints = paints(&lane);
        let between = run.shape("fillColor=#111111;strokeColor=#222222").paints(Parent::Cell(&lane_paints));
        let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
        let p = card.paints(Parent::Cell(&between));
        assert_eq!((p.fill, p.stroke), (Some(rgb(0xaa, 0, 0xaa)), Some(rgb(0, 0xaa, 0))), "{shape}");
    }
}

#[test]
fn s_r17_swimlane_reaches_a_card_in_a_group_in_a_lane() {
    let mut run = Run::new();
    let lane = run.shape("swimlane;fillColor=#112233;strokeColor=#445566");
    let lane_paints = paints(&lane);
    let group = run.shape("group");
    let group_paints = group.paints(Parent::Cell(&lane_paints));
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
    let p = card.paints(Parent::Cell(&group_paints));
    assert_eq!((p.fill, p.stroke), (Some(rgb(0x11, 0x22, 0x33)), Some(rgb(0x44, 0x55, 0x66))));
    assert_eq!(run.warning(BAD).0, 0);
}

#[test]
fn s_r17_swimlane_takes_the_nearest_lane_and_an_inherit_of_it() {
    let mut run = Run::new();
    let outer = run.shape(";shape=swimlane;fillColor=#111111;strokeColor=#222222");
    let outer_paints = paints(&outer);
    let inner = run.shape(";shape=swimlane;fillColor=#333333;strokeColor=inherit");
    let inner_paints = inner.paints(Parent::Cell(&outer_paints));
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
    let p = card.paints(Parent::Cell(&inner_paints));
    assert_eq!((p.fill, p.stroke), (Some(rgb(0x33, 0x33, 0x33)), Some(rgb(0x22, 0x22, 0x22))));
    assert_eq!(run.warning(BAD).0, 0);
}

#[test]
fn s_r17_swimlane_outside_a_lane_is_the_keys_default() {
    let mut run = Run::new();
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane;gradientColor=swimlane");
    let bare = Paints::default();
    let plain = run.shape("fillColor=#123456;strokeColor=#234567");
    let plain_paints = paints(&plain);
    for parent in [Parent::Layer, Parent::Cell(&bare), Parent::Cell(&plain_paints)] {
        let p = card.paints(parent);
        assert_eq!((p.fill, p.stroke, p.gradient), (Some(Colour::WHITE), Some(Colour::BLACK), Some(Colour::BLACK)));
    }
    assert_eq!(run.warning(BAD).0, 0, "no cell warns of the word");
}

#[test]
fn s_r17_swimlane_on_a_lane_without_a_fill_of_its_own() {
    let mut run = Run::new();
    // A lane of the default style has the default's fill; a lane that starts from nothing has no key of its own, which is the key's default for a card.
    for (lane, stroke) in
        [("shape=swimlane;strokeColor=#102030", rgb(0x10, 0x20, 0x30)), (";shape=swimlane;strokeColor=#405060", rgb(0x40, 0x50, 0x60))]
    {
        let lane = run.shape(lane);
        let lane_paints = paints(&lane);
        let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
        let p = card.paints(Parent::Cell(&lane_paints));
        assert_eq!((p.fill, p.stroke), (Some(Colour::WHITE), Some(stroke)));
    }
    assert_eq!(run.warning(BAD).0, 0);
}

#[test]
fn s_r17_swimlane_on_a_lane_with_none_has_no_colour() {
    let mut run = Run::new();
    let lane = run.shape("shape=swimlane;fillColor=none;strokeColor=none");
    let lane_paints = paints(&lane);
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
    let p = card.paints(Parent::Cell(&lane_paints));
    assert_eq!((p.fill, p.stroke), (None, None));
    assert_eq!(run.warning(BAD).0, 0);
}

#[test]
fn s_r17_swimlane_in_light_dark_is_the_lane_in_light_mode() {
    let mut run = Run::new();
    let lane = run.shape("shape=swimlane;fillColor=#2468ac;strokeColor=#13579b");
    let lane_paints = paints(&lane);
    let card = run.shape(";fillColor=light-dark(swimlane, #000000);strokeColor=light-dark(swimlane, #ffffff)");
    let p = card.paints(Parent::Cell(&lane_paints));
    assert_eq!((p.fill, p.stroke), (Some(rgb(0x24, 0x68, 0xac)), Some(rgb(0x13, 0x57, 0x9b))));
    let outside = run.shape(";fillColor=light-dark(swimlane,#000000)");
    assert_eq!(outside.paints(Parent::Layer).fill, Some(Colour::WHITE), "outside a lane it is the key's default, not the dark colour");
    assert_eq!(run.warning(BAD).0, 0);
}

#[test]
fn s_r17_ten_thousand_cards_in_one_lane_take_its_colours() {
    let mut run = Run::new();
    let lane = run.shape("shape=swimlane;fillColor=#123456;strokeColor=#654321");
    let lane_paints = paints(&lane);
    let card = run.shape(";fillColor=swimlane;strokeColor=swimlane");
    for i in 0..10_000 {
        let p = card.paints(Parent::Cell(&lane_paints));
        assert_eq!((p.fill, p.stroke), (Some(rgb(0x12, 0x34, 0x56)), Some(rgb(0x65, 0x43, 0x21))), "card {i}");
    }
    assert_eq!(run.warning(BAD).0, 0);
}
