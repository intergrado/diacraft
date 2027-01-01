//! The strip's own rules that need no window: where it stands, how its keys move, what its table holds.

use egui::{Rect, Vec2, pos2, vec2};

use super::ends_the_strip;
use super::keys::tab;
use super::place::{EDGE, GAP, Side, kept, over_words, place};
use super::strip::{BUTTON, layout};
use crate::ribbon::mini_strip::{self, Band};

const STRIP: Vec2 = vec2(270.0, 60.0);

fn window() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0))
}

/// Near the right side the strip's right edge is the menu's, its bottom edge [`GAP`] above it.
#[test]
fn the_strip_stands_above_the_menu_and_inside_the_window() {
    let menu = Rect::from_min_size(pos2(800.0, 400.0), vec2(190.0, 300.0));
    let at = place(window(), menu, STRIP);
    assert_eq!(at.side, Side::Above);
    assert_eq!(at.strip.y + STRIP.y, menu.top() - GAP);
    assert_eq!(at.strip.x + STRIP.x, menu.right());
    let strip = Rect::from_min_size(at.strip, STRIP);
    assert!(!strip.intersects(menu));
    // A menu that reaches past the window keeps the strip inside it.
    let past = Rect::from_min_size(pos2(900.0, 400.0), vec2(190.0, 300.0));
    assert_eq!(place(window(), past, STRIP).strip.x, window().right() - STRIP.x);
}

/// The pixels between the strip and the menu.
#[test]
fn the_gap_is_fifteen_pixels() {
    assert_eq!(GAP, 15.0);
}

#[test]
fn the_strip_keeps_the_menus_left_edge_when_it_fits() {
    let menu = Rect::from_min_size(pos2(120.0, 400.0), vec2(190.0, 200.0));
    let at = place(window(), menu, STRIP);
    assert_eq!((at.strip.x, at.side), (120.0, Side::Above));
}

/// With too little room above the menu the strip goes below it at the same gap, and with too little room there too the menu moves down with the strip above it.
#[test]
fn the_strip_goes_below_the_menu_where_there_is_no_room_above_and_the_menu_moves_where_there_is_none_below() {
    let short = Rect::from_min_size(pos2(100.0, 20.0), vec2(190.0, 300.0));
    let below = place(window(), short, STRIP);
    assert_eq!(below.side, Side::Below);
    assert_eq!(below.strip.y, short.bottom() + GAP);
    assert!(!Rect::from_min_size(below.strip, STRIP).intersects(short));

    let tall = Rect::from_min_size(pos2(100.0, 20.0), vec2(190.0, 660.0));
    let moved = place(window(), tall, STRIP);
    assert_eq!(moved.side, Side::Moved);
    let top = moved.menu_top.expect("the menu is given a top");
    assert_eq!(moved.strip.y + STRIP.y + GAP, top);
    assert!(!Rect::from_min_size(moved.strip, STRIP).intersects(Rect::from_min_size(pos2(100.0, top), tall.size())));
    // A strip that moved the menu keeps it moved, however the menu's size changes.
    let again = kept(window(), (100.0, 290.0), top, STRIP);
    assert_eq!((again.strip, again.menu_top, again.side), (moved.strip, Some(top), Side::Moved));
}

#[test]
fn a_menu_or_window_that_is_not_a_plain_rectangle_leaves_the_strip_in_the_corner() {
    let menu = Rect::from_min_size(pos2(f32::NAN, 400.0), vec2(190.0, 200.0));
    assert_eq!(place(window(), menu, STRIP).strip, window().min);
    let ok = Rect::from_min_size(pos2(100.0, 400.0), vec2(190.0, 200.0));
    assert_eq!(place(window(), ok, vec2(f32::INFINITY, 60.0)).strip, window().min);
    assert_eq!(kept(window(), (f32::NAN, 290.0), 90.0, STRIP).strip, window().min);
    // A strip wider than the window stands at its left edge.
    let narrow = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 700.0));
    assert_eq!(place(narrow, ok, STRIP).strip.x, 0.0);
}

/// The strip of words stands [`GAP`] above them, below them where there is no room above, and nowhere where neither has room: it covers none of them.
#[test]
fn the_strip_of_words_stands_above_or_below_them_and_never_on_them() {
    let words = Rect::from_min_size(pos2(120.0, 300.0), vec2(80.0, 20.0));
    let above = over_words(window(), words, STRIP).expect("room above");
    assert_eq!((above.x, above.y + STRIP.y), (120.0, words.top() - GAP));
    let near_top = Rect::from_min_size(pos2(120.0, 30.0), vec2(80.0, 20.0));
    let below = over_words(window(), near_top, STRIP).expect("room below");
    assert_eq!(below.y, near_top.bottom() + GAP);
    assert!(!Rect::from_min_size(below, STRIP).intersects(near_top));
    let right = Rect::from_min_size(pos2(950.0, 300.0), vec2(30.0, 20.0));
    assert_eq!(over_words(window(), right, STRIP).expect("room above").x, window().right() - EDGE - STRIP.x);
    let tall = Rect::from_min_size(pos2(120.0, 30.0), vec2(80.0, 650.0));
    assert_eq!(over_words(window(), tall, STRIP), None, "no room on either side");
    let broken = Rect::from_min_size(pos2(f32::NAN, 300.0), vec2(80.0, 20.0));
    assert_eq!(over_words(window(), broken, STRIP), None);
}

/// For words at every height, above the window, in it and under it, and strips of all heights: the strip stands its gap above the words, below them where it has no room above, and nowhere only where
/// neither side has room. It stays in the window up and down.
#[test]
fn a_strip_by_words_stands_in_the_window_at_every_height() {
    let room = window();
    for (first, high, strip) in
        (-900..=900_i32).flat_map(|first| [1, 20, 333, 640].into_iter().flat_map(move |high| [30, 60, 97].map(|strip| (first, high, strip))))
    {
        let words = Rect::from_min_size(pos2(120.0, first as f32), vec2(80.0, high as f32));
        let found = over_words(room, words, vec2(270.0, strip as f32)).map(|at| at.y);
        let (above, below) = (first - 15 - strip, first + high + 15);
        let wanted = [above, below].into_iter().find(|top| *top >= 0 && top + strip <= 700);
        assert_eq!(found, wanted.map(|y| y as f32), "{strip} high by words from {first}, {high} high");
    }
}

/// By words that a person scrolled out of the window, up or down, in the moment before the strip opens, it stands in the window or nowhere.
#[test]
fn a_strip_by_words_out_of_view_stands_in_the_window_or_nowhere() {
    for (top, high) in [(-300.0, 20.0), (-90.0, 14.0), (800.0, 20.0), (5_000.0, 300.0)] {
        let gone = Rect::from_min_size(pos2(120.0, top), vec2(80.0, high));
        let found = over_words(window(), gone, STRIP);
        assert!(found.is_none_or(|at| window().contains_rect(Rect::from_min_size(at, STRIP))), "by words at {top}: {found:?}");
    }
}

/// The table: thirteen controls, the top band, Styles between the bands, the bottom band, with the names the reference shows.
#[test]
fn the_table_holds_the_thirteen_controls_of_the_shape_strip_in_reading_order() {
    assert_eq!(
        mini_strip::shape_strip().iter().map(|place| place.ctl.label).collect::<Vec<_>>(),
        [
            "Drawing Tools",
            "Increase Font Size",
            "Decrease Font Size",
            "Bold",
            "Italic",
            "Format Painter",
            "Change Shape",
            "Styles",
            "Connector",
            "Align Text",
            "Align",
            "Bring to Front",
            "Send to Back",
        ]
    );
    let bands: Vec<Band> = mini_strip::shape_strip().iter().map(|place| place.band).collect();
    assert_eq!(bands.iter().filter(|b| **b == Band::Top).count(), 7);
    assert_eq!(bands.iter().filter(|b| **b == Band::Bottom).count(), 5);
    assert_eq!(bands.iter().filter(|b| **b == Band::Tall).count(), 1);
}

/// Align Text has the nine places, row by row, and each sets both ways in one command.
#[test]
fn align_text_holds_the_nine_places() {
    let align =
        mini_strip::shape_strip().iter().find(|place| place.ctl.label == "Align Text").map(|place| place.ctl).expect("Align Text is in the strip");
    assert_eq!(
        align.items.iter().map(|row| row.label).collect::<Vec<_>>(),
        [
            "Align Top Left",
            "Align Top Center",
            "Align Top Right",
            "Align Center Left",
            "Align Center",
            "Align Center Right",
            "Align Bottom Left",
            "Align Bottom Center",
            "Align Bottom Right",
        ]
    );
    for row in align.items {
        assert_eq!(row.command, Some("format.text"), "{}", row.label);
        assert!(row.args.contains("valign") && row.args.contains("\"align\""), "{}: {}", row.label, row.args);
    }
}

/// The strip's Connector has no arrow, Bring to Front and Send to Back are split buttons that run `arrange.order` with the ribbon's two rows in their menus.
#[test]
fn connector_has_no_arrow_and_the_order_buttons_are_split() {
    use crate::ribbon::spec::Kind;
    let find = |id: &str| mini_strip::shape_strip().iter().map(|place| place.ctl).find(|ctl| ctl.id == id).expect("in the strip");
    let connector = find("ConnectorTool");
    assert_eq!((connector.kind, connector.items.len(), connector.command), (Kind::Button, 0, Some("tool.connector")));
    let front = find(mini_strip::BRING_TO_FRONT);
    assert_eq!((front.kind, front.command, front.args), (Kind::Split, Some("arrange.order"), r#"{"to":"front"}"#));
    assert_eq!(front.items.iter().map(|row| row.label).collect::<Vec<_>>(), ["Bring Forward", "Bring to Front"]);
    let back = find(mini_strip::SEND_TO_BACK);
    assert_eq!((back.kind, back.args), (Kind::Split, r#"{"to":"back"}"#));
    assert_eq!(back.items.iter().map(|row| row.label).collect::<Vec<_>>(), ["Send Backward", "Send to Back"]);
}

/// Two bands of buttons 24 high with 2 between them, Styles at the right as tall as both, and no two controls meet.
#[test]
fn the_layout_has_two_bands_and_styles_as_tall_as_both() {
    let table = mini_strip::shape_strip();
    let lay = layout(table);
    assert_eq!(lay.cells.len(), 13);
    assert_eq!(lay.size.y, 2.0 * BUTTON + 2.0);
    for cell in &lay.cells {
        if cell.tall {
            assert_eq!((cell.rect.top(), cell.rect.height()), (0.0, lay.size.y));
            assert_eq!(cell.rect.right(), lay.size.x);
        } else {
            assert_eq!(cell.rect.height(), BUTTON);
            assert!(cell.rect.top() == 0.0 || cell.rect.top() == BUTTON + 2.0);
        }
    }
    for (n, a) in lay.cells.iter().enumerate() {
        for b in &lay.cells[n + 1..] {
            assert!(!a.rect.intersects(b.rect), "{:?} meets {:?}", table[a.at].ctl.label, table[b.at].ctl.label);
        }
    }
    let band_gap = |top: bool| {
        let row: Vec<&Rect> = lay.cells.iter().filter(|c| !c.tall && (c.rect.top() == 0.0) == top).map(|c| &c.rect).collect();
        row.windows(2).all(|pair| pair[1].left() - pair[0].right() == 2.0)
    };
    assert!(band_gap(true) && band_gap(false));
}

/// The bands are 27 high, so that the strip with its frame of 5 round it is 66.
#[test]
fn the_bands_are_27_high() {
    assert_eq!(BUTTON, 27.0);
    assert_eq!(layout(mini_strip::shape_strip()).size.y, 56.0);
}

/// Tab runs through the strip in reading order and past its ends.
#[test]
fn tab_runs_in_reading_order_and_past_the_ends() {
    assert_eq!((tab(13, None, false), tab(13, None, true)), (Some(0), Some(12)));
    assert_eq!((tab(13, Some(3), false), tab(13, Some(3), true)), (Some(4), Some(2)));
    assert_eq!((tab(13, Some(12), false), tab(13, Some(0), true), tab(0, None, false)), (None, None, None));
}

/// A tool and a master of Change Shape end the strip's job; Format Painter, a style, Bold, a size, Align and the order buttons leave it.
#[test]
fn the_choices_that_end_the_strips_job_are_a_tool_and_a_new_shape() {
    for id in ["tool.rectangle", "tool.connector", "tool.pencil", "tool.text", "arrange.changeShape"] {
        assert!(ends_the_strip(id), "{id}");
    }
    for id in
        ["format.painter", "format.quickStyle", "format.toggle", "format.size", "format.text", "arrange.align", "arrange.order", "clipboard.cut"]
    {
        assert!(!ends_the_strip(id), "{id}");
    }
}

/// The table: the fifteen controls of the text strip, six in the top band and nine in the bottom, the three colour controls split buttons with their palettes, and the two order buttons
/// running `arrange.order` as the ribbon menu's rows do.
#[test]
fn the_text_strip_holds_fifteen_controls_in_two_bands() {
    use crate::ribbon::spec::Kind;
    let table = mini_strip::text_strip();
    assert_eq!(
        table.iter().map(|place| place.ctl.label).collect::<Vec<_>>(),
        [
            "Font",
            "Font Size",
            "Increase Font Size",
            "Decrease Font Size",
            "Bring Forward",
            "Send Backward",
            "Bold",
            "Italic",
            "Align Left",
            "Center",
            "Align Right",
            "Font Color",
            "Fill",
            "Line",
            "Format Painter",
        ]
    );
    assert_eq!(table.iter().filter(|place| place.band == Band::Top).count(), 6);
    assert_eq!(table.iter().filter(|place| place.band == Band::Bottom).count(), 9);
    for id in ["FontColorGallery", "FillColorGallery", "LineColorGallery"] {
        let ctl = table.iter().map(|place| place.ctl).find(|ctl| ctl.id == id).expect("in the strip");
        assert!(ctl.kind == Kind::Split && ctl.palette.is_some(), "{id}");
    }
    let order: Vec<(&str, &str)> =
        table.iter().map(|place| place.ctl).filter(|ctl| ctl.command == Some("arrange.order")).map(|ctl| (ctl.id, ctl.args)).collect();
    assert_eq!(order, [(mini_strip::BRING_FORWARD, r#"{"to":"forward"}"#), (mini_strip::SEND_BACKWARD, r#"{"to":"backward"}"#)]);
    let lay = layout(table);
    assert_eq!(lay.size.y, 2.0 * BUTTON + 2.0);
    for (n, a) in lay.cells.iter().enumerate() {
        for b in &lay.cells[n + 1..] {
            assert!(!a.rect.intersects(b.rect), "{:?} meets {:?}", table[a.at].ctl.label, table[b.at].ctl.label);
        }
    }
}
