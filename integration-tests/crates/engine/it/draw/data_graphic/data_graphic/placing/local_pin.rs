//! The sideways offset of an item: the member's pin stays at the item's place, its local pin moves it, and `User.CalloutOffset` holds
//! how far. A member that has the offset in its pin, and one of another program's file with an amount of its own, are written in the test.

use diacraft_doc::Shape;
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{Horizontal, Vertical};
use serde_json::{Value as Json, json};

use super::super::saved_form::{
    bare, members, named, own_member, own_position, placed_master, put_cells, put_detail, put_user, string, style_masters, top,
};
use super::super::{doc, num, shape, user_of};
use super::{GAP, define, formula_of, give, items, local_box, square};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

/// The row that holds how far an offset moves an item.
const AMOUNT_ROW: &str = "CalloutOffset";

/// The words of an offset, each with the way it moves an item.
const WORDS: [(&str, f64); 3] = [("None", 0.0), ("Left", -1.0), ("Right", 1.0)];

/// The files a drawing is saved in.
const FILES: [&str; 3] = ["offset.diacraft", "offset.vsdx", "offset.odg"];

#[track_caller]
fn exact(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-9, "{what}: {got}, wanted {want}");
}

/// A drawing in US units or a metric one, and how far an offset moves an item on it, in inches.
fn drawing(metric: bool) -> (Session, f64) {
    let mut s = blank_session();
    if metric {
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    }
    (s, if metric { 3.0 / 25.4 } else { 0.125 })
}

/// An item of `kind` on the field Owner at `place` (the default position where that is none), its Callout Offset `word`.
fn item(kind: &str, place: Option<(&str, &str)>, word: &str) -> Json {
    let mut item = json!({"type": kind, "field": "{Owner}", "details": {"Callout Offset": word}});
    if let Some((horizontal, vertical)) = place {
        item["use_default_position"] = json!(false);
        item["horizontal"] = json!(horizontal);
        item["vertical"] = json!(vertical);
    }
    item
}

fn amount_of(shape: &Shape) -> Option<f64> {
    user_of(shape, AMOUNT_ROW).and_then(|text| text.parse().ok())
}

/// The pin, the local pin and the width of a member across.
fn across(s: &Session, id: u32) -> (f64, f64, f64) {
    (num(s, id, "PinX"), num(s, id, "LocPinX"), num(s, id, "Width"))
}

/// The boxes of the members of shape `host`, each in the frame of the shape.
fn boxes(s: &Session, host: u32) -> Vec<(f64, f64, f64, f64)> {
    items(s, host).iter().map(|m| local_box(s, m.id)).collect()
}

#[track_caller]
fn same_boxes(got: &[(f64, f64, f64, f64)], want: &[(f64, f64, f64, f64)], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (n, (g, w)) in got.iter().zip(want).enumerate() {
        for (a, b) in [(g.0, w.0), (g.1, w.1), (g.2, w.2), (g.3, w.3)] {
            exact(a, b, &format!("{what}: member {n}"));
        }
    }
}

// ---- the form -------------------------------------------------------------------------------------------------------------------

#[test]
fn an_offset_leaves_the_pin_across_at_the_items_place_and_moves_the_local_pin_by_the_amount() {
    for metric in [false, true] {
        let (mut s, amount) = drawing(metric);
        let a = square(&mut s);
        for kind in ["text", "data_bar"] {
            for place in [None, Some(("left_edge", "middle")), Some(("center", "middle")), Some(("far_right", "above")), Some(("far_left", "below"))]
            {
                let mut pins = Vec::new();
                for (word, way) in WORDS {
                    let what = format!("metric {metric}, {kind} at {place:?}, {word}");
                    define(&mut s, "Off", json!([item(kind, place, word)]));
                    give(&mut s, "Off", &[a]);
                    let (pin, local, width) = across(&s, items(&s, a)[0].id);
                    exact(local, width * 0.5 - way * amount, &format!("{what}: the local pin"));
                    // The box of the member is its place moved by the offset.
                    let left = match place.map(|p| p.0) {
                        None | Some("far_right") => 1.0 + GAP,
                        Some("far_left") => -GAP - width,
                        Some("center") => 0.5 - width * 0.5,
                        _ => -width * 0.5,
                    };
                    exact(pin - local, left + way * amount, &format!("{what}: the left edge"));
                    pins.push(pin);
                }
                exact(pins[1], pins[0], "the pin does not move to the left");
                exact(pins[2], pins[0], "the pin does not move to the right");
            }
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn the_amount_stands_on_each_member_on_the_definitions_and_on_the_style_masters() {
    for metric in [false, true] {
        let (mut s, amount) = drawing(metric);
        let a = square(&mut s);
        define(
            &mut s,
            "Off",
            json!([item("text", None, "Right"), item("data_bar", None, "None"), {"type": "text", "style": "Sail Tag", "field": "{Owner}"}]),
        );
        give(&mut s, "Off", &[a]);
        let same = |found: Option<f64>, what: &str| exact(found.unwrap_or_else(|| panic!("{what}: no amount")), amount, what);
        let page = items(&s, a);
        same(amount_of(&page[0]), "the callout");
        same(amount_of(&page[1]), "the bar");
        assert_eq!(amount_of(&page[2]), None, "a style with no offset has no amount");
        let d = doc(&s);
        // The members of a definition stand in the reverse of the list.
        let held = members(named(d, "Off"));
        same(amount_of(held[2]), "the definition's callout");
        same(amount_of(held[1]), "the definition's bar");
        assert_eq!(amount_of(held[0]), None);
        for master in style_masters(d) {
            let name = master.name_u.as_deref().unwrap_or_default();
            if name == "Sail Tag" {
                assert_eq!(amount_of(top(master)), None);
            } else {
                same(amount_of(top(master)), name);
            }
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_heading_moves_sideways_by_its_local_pin_and_up_and_down_by_its_pin() {
    let mut s = blank_session();
    let a = square(&mut s);
    let mut still = None;
    for (sideways, way) in WORDS {
        for (vertical, up) in [("None", 0.0), ("Up", 1.0), ("Down", -1.0)] {
            let details = json!({"Horizontal Offset": sideways, "Vertical Offset": vertical});
            define(&mut s, "Off", json!([{"type": "text", "style": "Heading 2", "field": "{Owner}", "details": details}]));
            give(&mut s, "Off", &[a]);
            let id = items(&s, a)[0].id;
            let (pin, local, width) = across(&s, id);
            let (x, y) = *still.get_or_insert((pin, num(&s, id, "PinY")));
            exact(pin, x, sideways);
            exact(local, width * 0.5 - way * 0.125, sideways);
            exact(num(&s, id, "PinY"), y + up * 0.125, vertical);
            exact(num(&s, id, "LocPinY"), num(&s, id, "Height") * 0.5, vertical);
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn on_a_drawing_of_a_foot_to_the_inch_the_amount_is_a_length_of_paper() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 1, "drawing_unit": "ft"}));
    let a = square(&mut s);
    let mut pins = Vec::new();
    for (word, way) in WORDS {
        define(&mut s, "Off", json!([item("text", None, word)]));
        give(&mut s, "Off", &[a]);
        let member = items(&s, a)[0].clone();
        let (pin, local, width) = across(&s, member.id);
        exact(local, width * 0.5 - way * 0.125 * 12.0, word);
        exact(amount_of(&member).expect("an amount"), 0.125, word);
        pins.push(pin);
    }
    exact(pins[1], pins[0], "the pin does not move to the left");
    exact(pins[2], pins[0], "the pin does not move to the right");
    check_session(&s).unwrap();
}

#[test]
fn a_word_typed_into_the_members_shape_data_moves_the_item() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "Off", json!([item("text", None, "Left")]));
    give(&mut s, "Off", &[a]);
    let id = items(&s, a)[0].id;
    let left = local_box(&s, id).0;
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Prop.msvCalloutPropOffset.Value", "formula": "\"Right\""}));
    exact(local_box(&s, id).0, left + 0.25, "from the left of its place to the right");
    check_session(&s).unwrap();
}

#[test]
fn two_items_at_one_place_keep_their_stack_and_the_border_takes_both_in() {
    let mut s = blank_session();
    let a = square(&mut s);
    let mut heights = Vec::new();
    for (first, second) in [("None", "None"), ("Right", "Left")] {
        run(
            &mut s,
            "data_graphic.define",
            json!({"name": "Off", "show_border": true, "items": [item("text", None, first), item("data_bar", None, second)]}),
        );
        give(&mut s, "Off", &[a]);
        let is_border = |m: &Shape| m.master.and_then(|id| doc(&s).master(id)).is_some_and(|m| m.name_u.as_deref() == Some("Border rectangle"));
        let (border, drawn): (Vec<Shape>, Vec<Shape>) = items(&s, a).into_iter().partition(is_border);
        let at: Vec<_> = drawn.iter().map(|m| local_box(&s, m.id)).collect();
        assert_eq!((border.len(), at.len()), (1, 2));
        exact(at[0].1, at[1].3, "one under the other");
        heights.push(at.iter().flat_map(|b| [b.1, b.3]).collect::<Vec<_>>());
        let round = local_box(&s, border[0].id);
        for b in &at {
            assert!(round.0 < b.0 && round.1 < b.1 && round.2 > b.2 && round.3 > b.3, "{first} and {second}: {round:?} round {b:?}");
        }
    }
    for (moved, still) in heights[1].iter().zip(&heights[0]) {
        exact(*moved, *still, "an offset sideways moves nothing up or down");
    }
    check_session(&s).unwrap();
}

#[test]
fn an_items_own_place_is_told_without_the_offset_of_its_local_pin() {
    // A member 0.5 wide at Left and Top, 1/8 in right of its place by its local pin: its edges are at no place.
    let mut moved = own_member("0.5", ("0.25", "0.875"));
    put_detail(&mut moved, "msvCalloutPropOffset", "Callout Offset", "1", string("Right"));
    put_user(&mut moved, AMOUNT_ROW, bare("0.125"));
    put_cells(&mut moved, &[("LocPinX", "0.125")]);
    assert_eq!(own_position(&placed_master(vec![moved]), 0), (Horizontal::Left, Vertical::Top));
    // A member with no amount stands where its local pin says: its left edge a gap right of the group.
    let mut turned = own_member("0.5", ("1.3958", "0.875"));
    put_cells(&mut turned, &[("LocPinX", "0")]);
    assert_eq!(own_position(&placed_master(vec![turned]), 0), (Horizontal::FarRight, Vertical::Top));
}

// ---- an amount of a file's own ---------------------------------------------------------------------------------------------------

/// Writes the amount 0.25 on the member `held` of the sheet `of` (`page` or `master`, and its number), and a local pin that is moved by it, as another program's file holds a member moved to the
/// right.
fn gives_its_own_amount(s: &mut Session, (of, number): (&str, u32), held: &Shape) {
    if user_of(held, AMOUNT_ROW).is_none() {
        run(s, "sheet.add_row", json!({of: number, "id": held.id, "section": "User", "name": AMOUNT_ROW}));
    }
    for (cell, formula) in [("User.CalloutOffset", "0.25 in"), ("LocPinX", "Width*0.5-User.CalloutOffset")] {
        run(s, "sheet.set_cell", json!({of: number, "id": held.id, "cell": cell, "formula": formula}));
    }
}

#[test]
fn an_amount_of_a_file_moves_its_item_and_stays_through_saves_and_edits() {
    for name in FILES {
        let mut s = blank_session();
        let (a, b) = (square(&mut s), square(&mut s));
        define(&mut s, "Theirs", json!([item("text", None, "Right")]));
        give(&mut s, "Theirs", &[a]);
        let place = 1.0 + GAP;
        let member = items(&s, a)[0].clone();
        gives_its_own_amount(&mut s, ("page", 1), &member);
        let (definition, held) = (named(doc(&s), "Theirs").id, members(named(doc(&s), "Theirs"))[0].clone());
        gives_its_own_amount(&mut s, ("master", definition), &held);
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));

        let mut s = opened(&path);
        let standing = |s: &Session, id: u32, what: &str| {
            let member = items(s, id)[0].clone();
            exact(local_box(s, member.id).0, place + 0.25, &format!("{name}, {what}: 1/4 in to the right"));
            exact(amount_of(&member).expect("an amount"), 0.25, &format!("{name}, {what}: the amount"));
        };
        standing(&s, a, "opened");
        // Drawn again on its shape, given to another shape, its item edited, and saved: the amount of the file stays.
        run(&mut s, "data_graphic.edit", json!({"name": "Theirs", "hides_text": true}));
        standing(&s, a, "drawn again");
        give(&mut s, "Theirs", &[b]);
        standing(&s, b, "given to another shape");
        let mut edited = item("text", None, "Right");
        edited["details"]["Fill Type"] = json!("Filled");
        run(&mut s, "data_graphic.item", json!({"name": "Theirs", "index": 1, "item": edited}));
        standing(&s, a, "its item edited");
        exact(amount_of(members(named(doc(&s), "Theirs"))[0]).expect("an amount"), 0.25, "the definition's");
        run(&mut s, "file.save", json!({}));
        let mut s = opened(&path);
        standing(&s, a, "saved and opened");
        standing(&s, b, "saved and opened, the other");
        // The other way is as far.
        run(&mut s, "data_graphic.edit", json!({"name": "Theirs", "items": [item("text", None, "Left")]}));
        exact(local_box(&s, items(&s, a)[0].id).0, place - 0.25, "to the left");
        check_session(&s).unwrap();
    }
}

// ---- a member whose pin holds its offset ------------------------------------------------------------------------------------------

/// Writes the member `id` as one whose pin across holds its offset, `by` inches, as a term of its formula or in its number, with its local pin in its middle.
fn offset_in_the_pin(s: &mut Session, id: u32, by: f64) {
    let (sign, far) = (if by < 0.0 { '-' } else { '+' }, by.abs());
    let held = formula_of(&shape(s, id), "PinX");
    // The place without the offset, whichever of the two forms the member has.
    let place = num(s, id, "PinX") - num(s, id, "LocPinX") + num(s, id, "Width") * 0.5 - by;
    let at_place = held.strip_suffix(&format!("{sign}{far} in")).unwrap_or(&held);
    let pin = if held.is_empty() { format!("{} in", place + by) } else { format!("{at_place}{sign}{far} in") };
    for (cell, formula) in [("PinX", pin.as_str()), ("LocPinX", "Width*0.5")] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
    }
}

/// Takes the amount off every member and every master, with the local pin that reads it.
fn no_amounts(s: &mut Session, host: u32) {
    let mut held: Vec<(&str, u32, u32)> = Vec::new();
    held.extend(items(s, host).iter().filter(|m| amount_of(m).is_some()).map(|m| ("page", 1, m.id)));
    for master in doc(s).masters.iter() {
        let shapes = master.shapes.iter().flat_map(|group| std::iter::once(&**group).chain(group.children.iter().map(|c| &**c)));
        held.extend(shapes.filter(|m| amount_of(m).is_some()).map(|m| ("master", master.id, m.id)));
    }
    // The masters first: a row that a master gives is not taken out of a member, but marked deleted.
    held.reverse();
    for (of, sheet, id) in held {
        run(s, "sheet.set_cell", json!({of: sheet, "id": id, "cell": "LocPinX", "formula": "Width*0.5"}));
        run(s, "sheet.delete_row", json!({of: sheet, "id": id, "section": "User", "row": AMOUNT_ROW}));
    }
}

#[test]
fn a_graphic_with_the_offsets_in_its_pins_opens_and_an_edit_puts_them_in_the_local_pins() {
    for name in FILES {
        let mut s = blank_session();
        let a = square(&mut s);
        let list = json!([
            item("text", None, "Right"),
            item("data_bar", None, "None"),
            item("text", Some(("left_edge", "bottom_edge")), "Left"),
            item("text", Some(("far_left", "top")), "Right")
        ]);
        define(&mut s, "Off", list);
        give(&mut s, "Off", &[a]);
        let (want, ids) = (boxes(&s, a), items(&s, a).iter().map(|m| m.id).collect::<Vec<_>>());
        for (id, by) in ids.iter().zip([0.125, 0.0, -0.125, 0.125]).filter(|(_, by)| *by != 0.0) {
            offset_in_the_pin(&mut s, *id, by);
        }
        no_amounts(&mut s, a);
        same_boxes(&boxes(&s, a), &want, "the pins hold the offsets");
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));

        let mut s = opened(&path);
        same_boxes(&boxes(&s, a), &want, &format!("{name}, opened"));
        run(&mut s, "data_graphic.edit", json!({"name": "Off", "hides_text": true}));
        same_boxes(&boxes(&s, a), &want, &format!("{name}, drawn again"));
        for (member, (way, half, place)) in
            items(&s, a).iter().zip([(1.0, 0.5, 1.0 + GAP), (0.0, 0.5, 1.0 + GAP), (-1.0, 0.0, 0.0), (1.0, -0.5, -GAP)])
        {
            let (pin, local, width) = across(&s, member.id);
            exact(local, width * 0.5 - way * 0.125, &format!("{name}: the local pin"));
            exact(amount_of(member).expect("an amount"), 0.125, name);
            exact(pin, place + width * half, &format!("{name}: the pin is at the place"));
        }
        // Saved in the new form, it opens in it.
        run(&mut s, "file.save", json!({}));
        let s = opened(&path);
        same_boxes(&boxes(&s, a), &want, &format!("{name}, saved and opened"));
        exact(across(&s, items(&s, a)[0].id).1, (want[0].2 - want[0].0) * 0.5 - 0.125, name);
        check_session(&s).unwrap();
    }
}

#[test]
fn an_item_moved_by_hand_keeps_its_place_in_either_form_and_a_new_offset_moves_it_on() {
    for in_the_pin in [false, true] {
        let mut s = blank_session();
        let a = square(&mut s);
        define(&mut s, "Off", json!([item("text", None, "Right"), item("text", Some(("left_edge", "middle")), "Left")]));
        give(&mut s, "Off", &[a]);
        let ids: Vec<u32> = items(&s, a).iter().map(|m| m.id).collect();
        if in_the_pin {
            offset_in_the_pin(&mut s, ids[0], 0.125);
            offset_in_the_pin(&mut s, ids[1], -0.125);
            no_amounts(&mut s, a);
        }
        run(&mut s, "shape.move", json!({"ids": ids, "dx": 0.5, "dy": 0.75}));
        let want = boxes(&s, a);
        // Drawn again, twice: the members stand where they were put.
        for hidden in [true, false] {
            run(&mut s, "data_graphic.edit", json!({"name": "Off", "hides_text": hidden}));
            same_boxes(&boxes(&s, a), &want, &format!("offset in the pin {in_the_pin}, drawn again"));
        }
        assert_eq!(items(&s, a).iter().map(|m| m.id).collect::<Vec<_>>(), ids, "the same members");
        // The offset of each is taken off: it goes back by the amount, from where the hand put it.
        let list = json!([item("text", None, "None"), item("text", Some(("left_edge", "middle")), "None")]);
        run(&mut s, "data_graphic.edit", json!({"name": "Off", "items": list}));
        let now = boxes(&s, a);
        exact(now[0].0, want[0].0 - 0.125, "the first goes back to the left");
        exact(now[1].0, want[1].0 + 0.125, "the second goes back to the right");
        exact(now[0].1, want[0].1, "and neither up nor down");
        check_session(&s).unwrap();
    }
}
