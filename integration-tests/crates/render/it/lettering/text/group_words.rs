//! The colour of a group's words on a theme of DiaCraft's own: the root style's black where it reads on what lies under the words, and else a colour
//! that does. A theme gives a group no colour, so the cell says black throughout; what is drawn, and what every reader says is drawn, is worked out. So is it for a group that asks the theme for its
//! words itself, whose cell says the theme's answer.
//!
//! Each group here is 3 by 2 inches over the lower left of the page, with one word in its middle.

use diacraft_color::Rgba;
use diacraft_doc::{Document, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_render::{CellValue, read_cell, with_face_reader};
use diacraft_testkit::build::theme::ThemeXml;
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};

use crate::support::*;

/// The GUID of a theme of another program, and one of the pattern of DiaCraft's own.
pub(super) const ANOTHER: &str = "{11111111-2222-4333-8444-555555555555}";
pub(super) const OURS: &str = "{D1AC4AF7-0000-4000-8000-000000000028}";

pub(super) const DARK: &str = "#203050";
pub(super) const PALE: &str = "#F0E8D8";
/// The light colour of the composed theme, which its fourth entry of the list of fonts names.
pub(super) const LIGHT: Option<&str> = Some("FEFEFE");
/// The words keep the colour of their cell, the root style's black.
const BLACK: Option<&str> = None;

const SCHEMES: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// A shape with a plain fill and its lower left corner at (`x`, `y`) of its group.
pub(super) fn member(id: u32, (x, y, w, h): (f64, f64, f64, f64), fill: &str) -> ShapeBuilder {
    rect(id, x, y, w, h).cell("FillForegnd", fill)
}

/// A member that covers the group.
pub(super) fn whole(id: u32, fill: &str) -> ShapeBuilder {
    member(id, (0.0, 0.0, 3.0, 2.0), fill)
}

/// The shape with a text block of 3 by 2 inches over all of it, and letters of a quarter of an inch.
pub(super) fn with_block(shape: ShapeBuilder) -> ShapeBuilder {
    let block =
        [("TxtWidth", "3"), ("TxtHeight", "2"), ("TxtPinX", "1.5"), ("TxtPinY", "1"), ("TxtLocPinX", "1.5"), ("TxtLocPinY", "1"), ("TxtAngle", "0")];
    block.into_iter().fold(shape, |shape, (cell, value)| shape.cell(cell, value)).row_cell("Character", None, RowKey::Ix(0), "Size", "0.25")
}

/// The group with a word on it, and no member yet.
fn group() -> ShapeBuilder {
    with_block(shape_at(1, 0.5, 0.5, 3.0, 2.0).group().text("Word"))
}

pub(super) fn themed_page() -> PageBuilder {
    SCHEMES.iter().fold(page(4.0, 4.0), |page, cell| page.cell(cell, "40"))
}

pub(super) fn drawing_on(page: PageBuilder, guid: &str) -> Document {
    let mut doc = base().root(|root| root.row_cell("Character", None, RowKey::Ix(0), "Color", "0")).page(1, page).build();
    doc.themes.push(ThemeXml::default().part_with_guid(guid));
    doc
}

pub(super) fn drawing(group: ShapeBuilder) -> Document {
    drawing_on(themed_page().shape(group), OURS)
}

fn at(path: &[u32]) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: path.to_vec() }
}

/// The colour that the words of the shape at `path` are drawn in, where it is not their cell's.
pub(super) fn colour_at(doc: &Document, path: &[u32]) -> Option<String> {
    with_face_reader(doc, |read| read.words_colour(&at(path), 0)).map(|colour| colour.hex())
}

fn colour(group: ShapeBuilder) -> Option<String> {
    colour_at(&drawing(group), &[0])
}

/// How many pixels of the drawing are `colour`, or as good as.
fn pixels_of(doc: &Document, colour: Rgba) -> usize {
    let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
    draw(doc).r.rgba_premul.as_chunks::<4>().0.iter().filter(|p| near(p[0], colour.r) && near(p[1], colour.g) && near(p[2], colour.b)).count()
}

#[test]
fn words_on_a_dark_member_are_white_and_on_a_pale_one_they_stay_black() {
    for (what, group, want) in [
        ("a dark member", group().child(whole(2, DARK)), LIGHT),
        ("a pale member", group().child(whole(2, PALE)), BLACK),
        ("a grey on which black reads", group().child(whole(2, "#808080")), BLACK),
        ("no member: the paper", group(), BLACK),
        ("a pale member on a dark one", group().child(whole(2, DARK)).child(whole(3, PALE)), BLACK),
        ("a dark member on a pale one", group().child(whole(2, PALE)).child(whole(3, DARK)), LIGHT),
        ("a dark member beside the words", group().child(member(2, (0.0, 0.0, 0.9, 2.0), DARK)), BLACK),
    ] {
        assert_eq!(colour(group).as_deref(), want, "{what}");
    }
}

#[test]
fn a_member_that_paints_no_fill_shows_what_lies_behind_it() {
    let hollow = |id| whole(id, DARK).cell("FillPattern", "0");
    for (what, group, want) in [
        ("no fill: the paper", group().child(hollow(2)), BLACK),
        ("a path that is not filled", group().child(geom_flag(whole(2, DARK), "NoFill", "1")), BLACK),
        ("a path that is not shown", group().child(geom_flag(whole(2, DARK), "NoShow", "1")), BLACK),
        ("no fill over a dark member", group().child(whole(2, DARK)).child(whole(3, PALE).cell("FillPattern", "0")), LIGHT),
        ("a dark fill one sees through", group().child(whole(2, DARK).cell("FillForegndTrans", "0.8")), BLACK),
        ("a pale veil on a dark member", group().child(whole(2, DARK)).child(whole(3, PALE).cell("FillForegndTrans", "0.9")), LIGHT),
        ("a deleted member", group().child(whole(2, DARK).deleted()), BLACK),
    ] {
        assert_eq!(colour(group).as_deref(), want, "{what}");
    }
}

/// Each member of a picture may have the whole box of the group for its frame and paint a corner of it.
#[test]
fn the_outline_of_a_member_counts_and_not_its_frame() {
    let corner = geometry_of(shape_at(3, 0.0, 0.0, 3.0, 2.0), rect_rows(0.4, 0.4));
    assert_eq!(colour(group().child(whole(2, DARK)).child(corner.clone().cell("FillForegnd", PALE))).as_deref(), LIGHT);
    assert_eq!(colour(group().child(whole(2, PALE)).child(corner.cell("FillForegnd", DARK))).as_deref(), BLACK);
}

/// The word is reckoned some 0.55 inches wide and stands at the middle of the group, 1.5 inches from its left.
#[test]
fn over_two_colours_the_words_go_by_the_larger_part_of_them() {
    let halves = |edge: f64| group().child(whole(2, PALE)).child(member(3, (0.0, 0.0, edge, 2.0), DARK));
    assert_eq!(colour(halves(1.6)).as_deref(), LIGHT, "the dark half is the larger");
    assert_eq!(colour(halves(1.4)).as_deref(), BLACK, "the pale half is the larger");
}

#[test]
fn a_gradient_counts_as_the_colour_at_its_middle() {
    let stops = |member: ShapeBuilder, colours: [&str; 2]| {
        colours.iter().zip(0_u32..).fold(member.cell("FillGradientEnabled", "1"), |member, (colour, ix)| {
            member.row_cell("FillGradient", None, RowKey::Ix(ix), "GradientStopColor", colour).row_cell(
                "FillGradient",
                None,
                RowKey::Ix(ix),
                "GradientStopPosition",
                &ix.to_string(),
            )
        })
    };
    assert_eq!(colour(group().child(stops(whole(2, PALE), ["#101030", "#304060"]))).as_deref(), LIGHT);
    assert_eq!(colour(group().child(stops(whole(2, DARK), ["#FFFFFF", "#C0C0A0"]))).as_deref(), BLACK);
}

#[test]
fn a_hatch_asks_for_no_other_colour() {
    let hatched = whole(2, DARK).cell("FillPattern", "5").cell("FillBkgnd", DARK);
    assert_eq!(colour(group().child(hatched)), None);
}

#[test]
fn a_member_at_any_depth_counts_where_it_stands_on_the_group() {
    // The dark member stands to the left of the words in its own group, which carries it under them.
    let inner = shape_at(2, 1.0, 0.0, 2.0, 2.0).group().child(member(3, (0.0, 0.0, 1.0, 2.0), DARK));
    assert_eq!(colour(group().child(inner.clone())).as_deref(), LIGHT);
    assert_eq!(colour(group().child(whole(9, PALE)).child(inner.clone())).as_deref(), LIGHT);
    assert_eq!(colour(group().child(inner).child(whole(9, PALE))).as_deref(), BLACK, "a pale member in front of the inner group");
    // Turned by a quarter about its corner, it stands beside them.
    let turned = shape_at(2, 1.0, 0.0, 2.0, 2.0).cell("Angle", "1.5707963").group().child(member(3, (0.0, 0.0, 1.0, 2.0), DARK));
    assert_eq!(colour(group().child(turned)).as_deref(), BLACK);
}

#[test]
fn a_group_in_a_group_goes_by_its_own_members() {
    let inner = with_block(shape_at(2, 0.0, 0.0, 3.0, 2.0).group().text("Word")).child(whole(3, DARK));
    let doc = drawing(group().child(inner).child(whole(4, PALE)));
    assert_eq!(colour_at(&doc, &[0]).as_deref(), BLACK);
    assert_eq!(colour_at(&doc, &[0, 0]).as_deref(), LIGHT);
}

#[test]
fn the_words_go_by_where_the_text_block_puts_them() {
    let low = || group().child(member(2, (0.0, 0.0, 3.0, 0.5), DARK));
    for (what, group, want) in [
        ("in the middle", low(), BLACK),
        ("at the bottom of the block", low().cell("VerticalAlign", "2"), LIGHT),
        ("at the top of the block", low().cell("VerticalAlign", "0"), BLACK),
        ("a block moved down", low().cell("TxtPinY", "0.25"), LIGHT),
        ("a block below the group", group().child(whole(2, DARK)).cell("TxtPinY", "-1"), BLACK),
    ] {
        assert_eq!(colour(group).as_deref(), want, "{what}");
    }
    let left = || group().child(member(2, (0.0, 0.0, 0.7, 2.0), DARK));
    for (what, align, want) in [("left", "0", LIGHT), ("centred", "1", BLACK), ("right", "2", BLACK)] {
        assert_eq!(colour(left().row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", align)).as_deref(), want, "{what}");
    }
    // Words that run down the block, along a dark band as wide as a line of them.
    let band = || group().child(member(2, (1.42, 0.0, 0.16, 2.0), DARK));
    assert_eq!(colour(band()).as_deref(), BLACK, "across the band");
    assert_eq!(colour(band().cell("TextDirection", "1")).as_deref(), LIGHT, "along it");
    assert_eq!(colour(band().cell("TxtAngle", "1.5707963")).as_deref(), LIGHT, "turned along it");
}

#[test]
fn the_figure_of_the_group_itself_stands_where_its_display_mode_puts_it() {
    let figure = |fill: &str| geometry_of(group(), rect_rows(3.0, 2.0)).cell("FillForegnd", fill);
    for (what, group, want) in [
        ("in front of its members", figure(DARK).child(whole(2, PALE)), LIGHT),
        ("behind its members, with its words", figure(DARK).cell("DisplayMode", "1").child(whole(2, PALE)), LIGHT),
        ("words behind a dark member stand on the paper", group().cell("DisplayMode", "1").child(whole(2, DARK)), BLACK),
        ("words that are not drawn", group().cell("DisplayMode", "0").child(whole(2, DARK)), BLACK),
    ] {
        assert_eq!(colour(group).as_deref(), want, "{what}");
    }
}

#[test]
fn a_member_on_a_hidden_layer_is_not_seen() {
    for (visible, want) in [("1", LIGHT), ("0", BLACK)] {
        let page = themed_page()
            .row_cell("Layer", None, RowKey::Ix(0), "Visible", visible)
            .row_cell("Layer", None, RowKey::Ix(0), "Name", "Dark")
            .shape(group().child(whole(2, DARK).cell("LayerMember", "0")));
        assert_eq!(colour_at(&drawing_on(page, OURS), &[0]).as_deref(), want, "visible {visible}");
    }
}

#[test]
fn a_colour_that_was_chosen_stays_and_so_do_the_words_of_other_themes_and_shapes() {
    let dark = || group().child(whole(2, DARK));
    let chosen = dark().row_cell("Character", None, RowKey::Ix(0), "Color", "#000000");
    assert_eq!(colour(chosen), None, "black, chosen");
    assert_eq!(colour_at(&drawing_on(themed_page().shape(dark()), ANOTHER), &[0]), None, "the theme of another program");
    assert_eq!(colour_at(&drawing_on(page(4.0, 4.0).shape(dark()), OURS), &[0]), None, "a page with no theme");
    // A shape that is no group keeps the root style's black too, and so does a member.
    let doc = drawing_on(themed_page().shape(whole(1, DARK).text("Word")).shape(group().child(whole(2, DARK).text("Word"))), OURS);
    assert_eq!((colour_at(&doc, &[0]), colour_at(&doc, &[1, 0])), (None, None));
}

/// A UML classifier and a BPMN task hold the theme's call for the colour of their words, and no fill that says what lies under them.
#[test]
fn a_group_that_asks_the_theme_keeps_its_answer_where_that_reads_on_the_members_and_else_takes_another() {
    let asking = |call: &str, answer: &str| group().row_formula("Character", None, RowKey::Ix(0), "Color", call, answer);
    let (light, dark) = ("#FFE0E0", "#101010");
    for (what, group, want) in [
        ("a light answer on a dark member", asking("THEMEVAL()", light).child(whole(2, DARK)), None),
        ("a dark answer on a pale member", asking("THEMEVAL()", dark).child(whole(2, PALE)), None),
        ("a light answer on a pale member", asking("THEMEVAL()", light).child(whole(2, PALE)), Some("111111")),
        ("a light answer on the paper", asking("THEMEVAL()", light), Some("111111")),
        ("a dark answer on a dark member", asking("THEMEVAL()", dark).child(whole(2, DARK)), LIGHT),
        ("a colour of the theme that a person named", asking("THEMEVAL(\"AccentColor\")", dark).child(whole(2, DARK)), None),
    ] {
        assert_eq!(colour(group).as_deref(), want, "{what}");
    }
}

/// A run that asks the theme and one that nobody gave a colour begin with two colours, so the answer for the one is not taken for the other.
#[test]
fn a_run_that_asks_the_theme_and_one_that_does_not_have_an_answer_each() {
    let group = group()
        .row_formula("Character", None, RowKey::Ix(0), "Color", "THEMEVAL()", "#FFE0E0")
        .row_cell("Character", None, RowKey::Ix(1), "Size", "0.25")
        .child(whole(2, DARK));
    let doc = drawing(group);
    let read = with_face_reader(&doc, |read| [0, 1, 0].map(|run| read.words_colour(&at(&[0]), run).map(|colour| colour.hex())));
    assert_eq!(read.each_ref().map(Option::as_deref), [None, LIGHT, None]);
}

/// The colour of words that nobody chose is the root style's: another than black stays where it reads as well, and the theme's dark colour comes before white.
#[test]
fn the_root_styles_colour_is_the_first_asked_and_the_themes_dark_colour_the_second() {
    let mut doc = base()
        .root(|root| root.row_cell("Character", None, RowKey::Ix(0), "Color", "#FFE0E0"))
        .page(1, themed_page().shape(group().child(whole(2, DARK))).shape(group().child(whole(2, PALE))))
        .build();
    doc.themes.push(ThemeXml::default().part_with_guid(OURS));
    assert_eq!(colour_at(&doc, &[0]), None, "the root style's pink on the dark member");
    assert_eq!(colour_at(&doc, &[1]).as_deref(), Some("111111"), "the theme's dark colour on the pale one");
}

/// The letters are drawn in the colour that the readers name, and no cell says it.
#[test]
fn the_picture_shows_the_colour_and_the_drawing_holds_the_cell_as_before() {
    let doc = drawing(group().child(whole(2, DARK).cell("LinePattern", "0")));
    let on_another = drawing_on(themed_page().shape(group().child(whole(2, DARK).cell("LinePattern", "0"))), ANOTHER);
    // The member is 300 by 200 pixels, and the paper is outside of it. The letters cover some of its pixels wholly.
    let around = 400 * 400 - 300 * 200;
    let light = pixels_of(&doc, Rgba::rgb(0xFE, 0xFE, 0xFE));
    assert!(light > 60, "{light} light pixels on the member");
    assert_eq!(pixels_of(&doc, Rgba::BLACK), 0, "no black letters");
    assert_eq!(pixels_of(&on_another, Rgba::WHITE), around);
    assert!(pixels_of(&on_another, Rgba::BLACK) > 60);
    let cell = diacraft_doc::CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    assert_eq!(read_cell(&doc, &SheetRef::Shape(at(&[0])), &cell), CellValue::Num(0.0), "the cell holds black");
}

/// A move of a member is an edit of its cells: the next picture and the next answer go by where it stands then.
#[test]
fn a_member_that_moves_from_under_the_words_changes_their_colour() {
    let with_the_member_at = |x: f64| drawing(group().child(member(2, (x, 0.0, 1.2, 2.0), DARK)));
    assert_eq!(colour_at(&with_the_member_at(0.9), &[0]).as_deref(), LIGHT);
    assert_eq!(colour_at(&with_the_member_at(1.8), &[0]).as_deref(), BLACK);
}

/// Members past the limit are not looked at, and words over what is not known keep their colour: a group of any number of members costs a bounded look.
#[test]
fn a_group_of_very_many_members_is_looked_at_from_the_top_as_far_as_the_limit_goes() {
    // The root style's pink reads neither on the pale member nor on the paper.
    let crowd = |over: u32| {
        let group = (0..over).fold(group().child(whole(2, PALE)), |group, n| group.child(member(3 + n, (2.8, 1.8, 0.1, 0.1), DARK)));
        let mut doc =
            base().root(|root| root.row_cell("Character", None, RowKey::Ix(0), "Color", "#FFE0E0")).page(1, themed_page().shape(group)).build();
        doc.themes.push(ThemeXml::default().part_with_guid(OURS));
        colour_at(&doc, &[0])
    };
    assert_eq!(crowd(4_095).as_deref(), Some("111111"), "the pale member is the last that is looked at");
    assert_eq!(crowd(4_096), None, "it is past the limit, and is not taken for the paper");
}
