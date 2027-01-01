//! The colour of the words of a member of a group, and of an item of a container, on a theme of DiaCraft's own: where the shape paints no fill under them and
//! they ask the theme, they stand on what the group, or the container, paints behind them.
//!
//! Each group here is 3 by 2 inches over the lower left of the page. The label is as large, with one word in its middle.

use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::ShapeBuilder;

use super::automatic_letters::ring;
use super::group_words::{ANOTHER, DARK, LIGHT, OURS, PALE, colour_at, drawing, drawing_on, member, themed_page, whole, with_block};
use crate::support::*;

/// The words keep the colour of their cell.
const KEPT: Option<&str> = None;

/// The answer of the theme to words on the paper, and one that reads on the dark fill alone.
const DARK_ANSWER: &str = "#101010";
const LIGHT_ANSWER: &str = "#FFE0E0";

/// The shape with a word that asks the theme, whose answer was `answer`.
fn asking(shape: ShapeBuilder, answer: &str) -> ShapeBuilder {
    with_block(shape).text("Word").row_formula("Character", None, RowKey::Ix(0), "Color", "THEMEVAL()", answer)
}

/// A shape as large as the group with a word, and no fill.
fn label(id: u32) -> ShapeBuilder {
    asking(whole(id, PALE).cell("FillPattern", "0"), DARK_ANSWER)
}

fn group(id: u32) -> ShapeBuilder {
    shape_at(id, 0.5, 0.5, 3.0, 2.0).group()
}

/// `shape` as one that the shapes with these numbers hold, as an item of a list (5) or a member of a container (4).
fn held(shape: ShapeBuilder, code: u32, holders: &[u32]) -> ShapeBuilder {
    let calls: Vec<String> = holders.iter().map(|id| format!("DEPENDSON({code},Sheet.{id}!SheetRef())")).collect();
    shape.formula("Relationships", &format!("SUM({})", calls.join(",")), "0")
}

fn page_of(shapes: Vec<ShapeBuilder>) -> Document {
    drawing_on(shapes.into_iter().fold(themed_page(), |page, shape| page.shape(shape)), OURS)
}

#[test]
fn themed_letters_take_the_dark_colour_in_a_ring_and_the_light_colour_over_its_fill() {
    let ring = |y| asking(ring(shape_at(1, 0.5, 0.5, 3.0, 2.0), DARK), LIGHT_ANSWER).cell("TxtPinY", y);
    assert_eq!(colour_at(&drawing(ring("1.75")), &[0]).as_deref(), KEPT, "over the ring");
    assert_eq!(colour_at(&drawing(ring("1")), &[0]).as_deref(), Some("111111"), "in its hole");
}

#[test]
fn themed_letters_in_the_hole_of_a_member_go_by_what_the_group_paints_behind_them() {
    let ring = || asking(ring(shape_at(3, 0.0, 0.0, 3.0, 2.0), DARK), LIGHT_ANSWER);
    assert_eq!(colour_at(&drawing(group(1).child(whole(2, DARK)).child(ring())), &[0, 1]).as_deref(), KEPT);
    assert_eq!(colour_at(&drawing(group(1).child(ring())), &[0, 0]).as_deref(), Some("111111"));
}

#[test]
fn themed_letters_stay_light_on_translucent_dark_fill_and_read_on_paper_below_it() {
    let plate = || whole(1, "#000020").cell("FillForegndTrans", "0.3");
    assert_eq!(colour_at(&drawing(asking(plate(), LIGHT_ANSWER)), &[0]).as_deref(), KEPT);
    assert_eq!(colour_at(&drawing(asking(plate(), DARK_ANSWER).cell("TxtPinY", "-1.2")), &[0]).as_deref(), KEPT);
    assert_eq!(colour_at(&drawing(asking(plate(), LIGHT_ANSWER).cell("TxtPinY", "-1.2")), &[0]).as_deref(), Some("111111"));
}

#[test]
fn words_of_a_member_with_no_fill_go_by_what_the_group_paints_behind_them() {
    let on = |behind: &str| drawing(group(1).child(whole(2, behind)).child(label(3)));
    assert_eq!(colour_at(&on(DARK), &[0, 1]).as_deref(), LIGHT, "on a dark member");
    assert_eq!(colour_at(&on(PALE), &[0, 1]).as_deref(), KEPT, "on a pale one");
    for (what, group, path, want) in [
        ("the paper", group(1).child(label(3)), [0, 0], KEPT),
        ("a dark member that is painted later", group(1).child(label(3)).child(whole(2, DARK)), [0, 0], KEPT),
        ("a dark member beside the words", group(1).child(member(2, (0.0, 0.0, 0.9, 2.0), DARK)).child(label(3)), [0, 1], KEPT),
        ("a pale member on a dark one", group(1).child(whole(2, DARK)).child(whole(4, PALE)).child(label(3)), [0, 2], KEPT),
        ("a member with no fill on a dark one", group(1).child(whole(2, DARK)).child(label(4)).child(label(3)), [0, 2], LIGHT),
        ("a hatch", group(1).child(whole(2, DARK).cell("FillPattern", "5").cell("FillBkgnd", DARK)).child(label(3)), [0, 1], KEPT),
        ("a deleted member", group(1).child(whole(2, DARK).deleted()).child(label(3)), [0, 1], KEPT),
    ] {
        assert_eq!(colour_at(&drawing(group), &path).as_deref(), want, "{what}");
    }
}

#[test]
fn a_shape_paints_no_fill_by_its_pattern_its_paths_or_its_transparency() {
    let dark = || whole(3, DARK);
    for (what, shape, want) in [
        ("no pattern", dark().cell("FillPattern", "0"), LIGHT),
        ("a path that is not filled", geom_flag(dark(), "NoFill", "1"), LIGHT),
        ("a fill that is wholly transparent", dark().cell("FillForegndTrans", "1"), LIGHT),
        ("no geometry at all", shape_at(3, 0.0, 0.0, 3.0, 2.0), LIGHT),
        // On a fill of its own the theme's answer is for that fill.
        ("a pale fill of its own", whole(3, PALE), KEPT),
        ("a hatch of its own", dark().cell("FillPattern", "5"), KEPT),
    ] {
        let doc = drawing(group(1).child(whole(2, DARK)).child(asking(shape, DARK_ANSWER)));
        assert_eq!(colour_at(&doc, &[0, 1]).as_deref(), want, "{what}");
    }
}

#[test]
fn the_words_that_ask_no_theme_and_those_of_other_themes_stay() {
    let on_dark = |label: ShapeBuilder| group(1).child(whole(2, DARK)).child(label);
    let chosen = label(3).row_cell("Character", None, RowKey::Ix(0), "Color", "#101010");
    let black = with_block(whole(3, PALE).cell("FillPattern", "0")).text("Word");
    for (what, shape) in [("a colour of a person's", chosen), ("the root style's black", black)] {
        assert_eq!(colour_at(&drawing(on_dark(shape)), &[0, 1]), None, "{what}");
    }
    let on = |guid: &str| colour_at(&drawing_on(themed_page().shape(on_dark(label(3))), guid), &[0, 1]);
    assert_eq!((on(ANOTHER), on(OURS).as_deref()), (None, LIGHT));
}

/// An answer for a dark fill that the shape does not paint does not read on the pale member.
#[test]
fn a_light_answer_on_a_pale_member_gives_way_to_the_themes_dark_colour() {
    let of = |behind: &str| {
        let label = asking(whole(3, DARK).cell("FillPattern", "0"), LIGHT_ANSWER);
        colour_at(&drawing(group(1).child(whole(2, behind)).child(label)), &[0, 1])
    };
    assert_eq!((of(PALE).as_deref(), of(DARK).as_deref()), (Some("111111"), None));
}

#[test]
fn what_lies_behind_is_looked_for_in_the_outermost_group() {
    let inner = |shapes: Vec<ShapeBuilder>| shapes.into_iter().fold(shape_at(5, 1.0, 0.0, 2.0, 2.0).group(), ShapeBuilder::child);
    // In the inner group the word stands 1.5 inches from its left, 2.5 from the left of the outer one.
    let of = |under: ShapeBuilder, inner: ShapeBuilder, path: &[u32]| colour_at(&drawing(group(1).child(under).child(inner)), path);
    assert_eq!(of(whole(2, DARK), inner(vec![label(3)]), &[0, 1, 0]).as_deref(), LIGHT);
    assert_eq!(of(member(2, (2.0, 0.0, 1.0, 2.0), DARK), inner(vec![label(3)]), &[0, 1, 0]).as_deref(), LIGHT, "under the word");
    assert_eq!(of(member(2, (0.0, 0.0, 2.0, 2.0), DARK), inner(vec![label(3)]), &[0, 1, 0]).as_deref(), KEPT, "beside it");
    assert_eq!(of(whole(2, DARK), inner(vec![whole(4, PALE), label(3)]), &[0, 1, 1]).as_deref(), KEPT, "a pale member of the inner group");
    // The figure of a group lies over its members, or behind them.
    let figure = |mode: &str| geometry_of(group(1), rect_rows(3.0, 2.0)).cell("FillForegnd", DARK).cell("DisplayMode", mode).child(label(3));
    assert_eq!(colour_at(&drawing(figure("1")), &[0, 0]).as_deref(), LIGHT, "the group's own figure behind its members");
    assert_eq!(colour_at(&drawing(figure("2")), &[0, 0]).as_deref(), KEPT, "over them");
}

/// The words of a group in a group, where nothing of its own lies under them.
#[test]
fn a_group_that_asks_the_theme_goes_on_to_what_lies_behind_it() {
    let inner = |answer: &str| asking(shape_at(3, 0.0, 0.0, 3.0, 2.0).group(), answer);
    let of = |inner: ShapeBuilder| colour_at(&drawing(group(1).child(whole(2, DARK)).child(inner)), &[0, 1]);
    assert_eq!(of(inner(DARK_ANSWER)).as_deref(), LIGHT);
    assert_eq!(of(inner(DARK_ANSWER).child(whole(4, PALE))).as_deref(), KEPT, "a pale member of its own");
}

#[test]
fn an_item_goes_by_the_list_or_the_container_that_holds_it() {
    let class = |fill: &str| group(1).child(whole(2, fill));
    let item = |id: u32| asking(shape_at(id, 0.5, 0.5, 3.0, 2.0).cell("FillPattern", "0"), DARK_ANSWER);
    let last = |shapes: Vec<ShapeBuilder>| {
        let place = u32::try_from(shapes.len() - 1).expect("a few shapes");
        colour_at(&page_of(shapes), &[place])
    };
    for code in [4, 5] {
        assert_eq!(last(vec![class(DARK), held(item(9), code, &[1])]).as_deref(), LIGHT, "code {code}: a dark one");
        assert_eq!(last(vec![class(PALE), held(item(9), code, &[1])]).as_deref(), KEPT, "code {code}: a pale one");
    }
    assert_eq!(last(vec![class(DARK), item(9)]), None, "a shape that it only lies on");
    assert_eq!(last(vec![class(DARK), held(item(9), 6, &[1])]), None, "the target of a callout");
    let before = page_of(vec![held(item(9), 5, &[1]), class(DARK)]);
    assert_eq!(colour_at(&before, &[0]), None, "a container that is painted later");
    // A list in a container: the list paints nothing under the item, and the container does.
    let lane = held(shape_at(8, 0.5, 0.5, 3.0, 2.0).group(), 4, &[1]);
    assert_eq!(last(vec![class(DARK), lane, held(item(9), 5, &[8])]).as_deref(), LIGHT, "through the list");
    // The member of a group that is an item.
    let of_a_group = held(group(7).child(label(3)), 5, &[1]);
    assert_eq!(colour_at(&page_of(vec![class(DARK), of_a_group]), &[1, 0]).as_deref(), LIGHT, "a member of an item");
}

/// What lies past the limit is not known, and the words there keep their colour. Two containers that hold each other end the look.
#[test]
fn the_look_is_bounded() {
    let crowd = |members: u32| {
        let group = (0..members).fold(group(1).child(whole(2, DARK)), |group, n| group.child(member(10 + n, (2.8, 1.8, 0.1, 0.1), PALE)));
        colour_at(&drawing(group.child(label(3))), &[0, members + 1])
    };
    // The group itself, the dark member and the label are three of the 4,096.
    assert_eq!(crowd(4_093).as_deref(), LIGHT);
    assert_eq!(crowd(4_094), None);
    let one = held(group(1).child(whole(2, DARK)), 4, &[5]);
    let other = held(group(5).child(whole(6, PALE)), 4, &[1]);
    let item = held(asking(shape_at(9, 0.5, 0.5, 3.0, 2.0).cell("FillPattern", "0"), DARK_ANSWER), 4, &[1]);
    assert_eq!(colour_at(&page_of(vec![one, other, item]), &[2]), None, "the pale one is the upper of the two");
}

/// The time of a frame for a group of 4,000 labels on one dark member, and of one of labels that nothing lies behind.
#[test]
#[ignore = "it measures"]
fn the_time_of_four_thousand_labels_of_one_group() {
    let labels = |under: Option<ShapeBuilder>, first: u32| {
        let group = under.into_iter().fold(group(1), ShapeBuilder::child);
        (0..4_000).fold(group, |group, n| group.child(label(first + n)))
    };
    let theme = |doc: &Document| {
        let start = std::time::Instant::now();
        draw(doc);
        start.elapsed().as_secs_f64()
    };
    let (dark, bare) = (drawing(labels(Some(whole(2, DARK)), 10)), drawing(labels(None, 10)));
    let other = drawing_on(themed_page().shape(labels(Some(whole(2, DARK)), 10)), ANOTHER);
    for (what, doc) in [("on a dark member", &dark), ("on the paper", &bare), ("another program's theme", &other)] {
        println!("{what}: {:.3} s, {:.3} s", theme(doc), theme(doc));
    }
}
