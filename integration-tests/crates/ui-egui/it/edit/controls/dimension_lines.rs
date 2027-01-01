//! A dimension line of the Dimensioning stencils in the window: its ends are dragged to the shapes it measures and stay glued to them, its label is the
//! distance between them, and its right-click menu opens its precision and units.

use diacraft_engine::doc::{CellAddr, Member, Owner, Resolver, SheetRef, TextPart};
use diacraft_engine::draw::shown_parts_with;
use egui::{Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::edit::guides::guides::page_id;
use crate::edit::text::editing::{at, click_at, drag_with, edit_window, key, type_text};
use crate::support::{Rest, Window, click, move_to, run_command};
use diacraft_engine::draw::worked::Worked;

const HORIZONTAL: &str = "dimensioning-engineering.horizontal";

const BASELINE: &str = "dimensioning-engineering.horizontal-baseline";

const MM: f64 = 1.0 / 25.4;

fn dropped(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// What shape `id` shows, its field among it.
fn words(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let shape = doc.find_shape(Owner::Page(page_id(w)), id).unwrap();
    let parts = shown_parts_with(&Worked::new(doc), &shape).into_owned();
    parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn placement(w: &mut Window, id: u32) -> Value {
    let page = page_id(w);
    w.state_mut().execute("shape.placement", &json!({"ids": [id], "page": page})).unwrap()["shapes"][0].clone()
}

/// Where the end of line `id` stands, in inches of the page.
fn end_at(w: &mut Window, id: u32, end: &str) -> (f64, f64) {
    let placed = placement(w, id);
    (placed[end]["x"].as_f64().unwrap(), placed[end]["y"].as_f64().unwrap())
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The length the label says, a number in the page's unit.
fn length(w: &Window, id: u32) -> f64 {
    let shown = words(w, id);
    shown.parse().unwrap_or_else(|_| panic!("{shown:?} is no number"))
}

#[test]
fn the_ends_of_a_dimension_line_dragged_to_two_shapes_stay_glued_and_its_label_is_their_distance() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = (dropped(&mut w, "rectangle", 2.5, 4.0), dropped(&mut w, "rectangle", 6.5, 4.0));
    let line = dropped(&mut w, HORIZONTAL, 4.5, 6.5);
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    let top = |w: &mut Window, id: u32| {
        let placed = placement(w, id);
        let of = |name: &str| placed[name].as_f64().unwrap();
        (of("x"), of("y") + of("height") / 2.0)
    };
    for (end, shape) in [("begin", a), ("end", b)] {
        let (from, to) = (end_at(&mut w, line, end), top(&mut w, shape));
        drag_with(&mut w, from, to, Modifiers::NONE);
        w.rest();
        assert_eq!(placement(&mut w, line)[end]["glued"]["id"], json!(shape), "the {end} of the line is glued to the shape it was let go on");
    }
    let four = length(&w, line);
    run_command(&mut w, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 0.0}));
    assert!((length(&w, line) / four - 5.0 / 4.0).abs() < 2.0e-3, "4 inches apart, then 5: {four} and {}", length(&w, line));
    assert_eq!(placement(&mut w, line)["end"]["glued"]["id"], json!(b), "still glued");
}

#[test]
fn the_menu_of_a_dimension_line_opens_its_precision_and_units_and_the_label_follows_them() {
    let mut w = edit_window([1280.0, 900.0]);
    let line = dropped(&mut w, HORIZONTAL, 4.0, 5.0);
    let before = words(&w, line);
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    let (x0, y0) = end_at(&mut w, line, "begin");
    let (x1, y1) = end_at(&mut w, line, "end");
    let placed = placement(&mut w, line);
    let height = placed["height"].as_f64().unwrap();
    // The ends stand at the foot of the box, and the dimension line runs along its top.
    let on_line = at(&w, (x0 + x1) / 2.0, (y0 + y1) / 2.0 + height);
    right_click(&mut w, on_line);
    let row = w.state().element("menu.ShapeAction.PrecisionUnits").expect("Precision & Units... is on the line's menu").clone();
    assert!(row.enabled);
    click(&mut w, row.rect.center());
    w.rest();
    let card = w.state().window_state()["shapeData"]["ask"].clone();
    assert_eq!(card["id"], json!(line), "its card is open: {card}");
    let rows: Vec<&str> = card["fields"].as_array().unwrap().iter().filter_map(|field| field["row"].as_str()).collect();
    assert_eq!(rows, ["Precision", "Units", "UnitsDisplay"]);
    run_command(&mut w, "shapedata.set", json!({"id": line, "row": "Precision", "value": "0.0000"}));
    run_command(&mut w, "shapedata.set", json!({"id": line, "row": "UnitsDisplay", "value": "Show Units"}));
    // On a page in inches the unit is the inch mark, as `0.9843"`.
    let after = words(&w, line);
    let number: String = after.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    assert_eq!(number.split_once('.').map(|(_, decimals)| decimals.len()), Some(4), "four decimals: {before} and {after}");
    assert!(after.len() > number.len(), "a unit follows the number: {before} and {after}");
}

#[test]
fn an_end_dragged_to_another_height_leaves_the_line_level_and_a_click_on_its_number_takes_it() {
    let mut w = edit_window([1280.0, 900.0]);
    for (master, y) in [(HORIZONTAL, 3.0), ("dimensioning-architectural.horizontal", 5.5)] {
        let line = dropped(&mut w, master, 4.0, y);
        let page = page_id(&w);
        run_command(&mut w, "edit.select", json!({"ids": [line]}));
        let (begin, end) = (end_at(&mut w, line, "begin"), end_at(&mut w, line, "end"));
        let was = words(&w, line);
        // Straight up, and to the place over the old one to the last digit after the drag of a pixel or two beside it.
        drag_with(&mut w, end, (end.0, end.1 + 1.5), Modifiers::NONE);
        w.rest();
        let now = end_at(&mut w, line, "end");
        assert!((now.0 - end.0).abs() < 0.07 && (now.1 - end.1 - 1.5).abs() < 0.07, "{master}: the end went up: {end:?} to {now:?}");
        run_command(&mut w, "shape.set_end", json!({"id": line, "page": page, "end": "end", "x": end.0, "y": now.1}));
        assert_eq!(words(&w, line), was, "{master}: the length along the page");
        run_command(&mut w, "edit.select", json!({"ids": []}));
        let block = w.state_mut().execute("text.block", &json!({"id": line, "page": page})).unwrap()["corners"].clone();
        let of = |corner: usize, axis: usize| block[corner][axis].as_f64().unwrap();
        let number = (f64::midpoint(of(0, 0), of(2, 0)), f64::midpoint(of(0, 1), of(2, 1)));
        assert!((number.0 - f64::midpoint(begin.0, end.0)).abs() < 1.0e-6, "{master}: over the middle of the line: {number:?}");
        assert!(number.1 - begin.1 > 0.24 && number.1 - begin.1 < 0.45, "{master}: at its height over the begin: {number:?}");
        click_at(&mut w, number.0, number.1);
        assert_eq!(w.state().selection(), [line], "{master}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// What shape `id` and its members show, each that shows its words, the least number first.
fn numbers(w: &Window, id: u32) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let worked = Worked::new(doc);
    let res = Resolver::new(doc);
    let mut left = vec![doc.find_shape(Owner::Page(page_id(w)), id).unwrap()];
    let mut found = Vec::new();
    while let Some(shape) = left.pop() {
        for member in res.effective_members(&shape).unwrap_or_default() {
            let (Member::Local(child) | Member::Omitted(child)) = member;
            left.push(child);
        }
        let hidden = worked.number_at(&res, &SheetRef::Shape(shape.clone()), &CellAddr::direct("HideText"));
        let said: String = shown_parts_with(&worked, &shape)
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect();
        if hidden.unwrap_or(0.0) == 0.0 && !said.trim().is_empty() {
            found.push(said.trim().to_owned());
        }
    }
    found.sort();
    found
}

/// A Horizontal baseline, the `master` of one of the two stencils, selected, whose begin is on the page at the place answered, in inches. On the page in inches it is 1 in long, its levels are 0.25 in
/// apart, and the lower handles stand half way along it.
fn baseline(w: &mut Window, master: &str) -> (u32, (f64, f64)) {
    let line = dropped(w, master, 4.0, 5.0);
    run_command(w, "edit.select", json!({"ids": [line]}));
    let begin = end_at(w, line, "begin");
    (line, begin)
}

#[test]
fn the_lower_handle_of_a_baseline_pulled_past_its_end_brings_a_second_line_with_its_number_and_its_own_handle() {
    let mut w = edit_window([1280.0, 900.0]);
    let (line, begin) = baseline(&mut w, BASELINE);
    assert_eq!(numbers(&w, line), ["1.00"]);
    let is_drawn = |w: &Window, index: usize| w.state().element(&format!("shape.control.{index}")).is_some();
    assert!(is_drawn(&w, 0) && is_drawn(&w, 3), "the lower handle and the one of the height");
    assert!(!is_drawn(&w, 4), "and none for a second line");
    // The lower handles stand on the line of the ends, half way along it.
    drag_with(&mut w, (begin.0 + 0.5, begin.1), (begin.0 + 50.8 * MM, begin.1), Modifiers::NONE);
    w.rest();
    let shown = numbers(&w, line);
    assert_eq!(shown.len(), 2, "{shown:?}");
    let second: f64 = shown[1].parse().unwrap();
    assert!((second - 2.0).abs() < 0.03, "as long as the pointer went, to a pixel: {shown:?}");
    assert!(is_drawn(&w, 4), "the second line has a handle for its height");
    // That handle stands at the begin of the second line, half an inch up.
    let handle = w.state().control_handle_point(line, 4).unwrap();
    assert!((handle - at(&w, begin.0, begin.1 + 0.5)).length() < 1.5, "{handle:?}");
    drag_with(&mut w, (begin.0, begin.1 + 0.5), (begin.0, begin.1 + 25.0 * MM), Modifiers::NONE);
    w.rest();
    let handle = w.state().control_handle_point(line, 4).unwrap();
    assert!((handle - at(&w, begin.0, begin.1 + 25.0 * MM)).length() < 1.5, "it goes with the pointer: {handle:?}");
    assert_eq!(numbers(&w, line), shown, "and the numbers stay");
    // Back between the ends: one line, one number, and no handle at a second line.
    drag_with(&mut w, (begin.0 + 50.8 * MM, begin.1), (begin.0 + 16.0 * MM, begin.1), Modifiers::NONE);
    w.rest();
    assert_eq!(numbers(&w, line), ["1.00"]);
    assert!(!is_drawn(&w, 4));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_click_into_a_further_number_takes_the_whole_dimension_and_typing_writes_beside_the_first_number() {
    let mut w = edit_window([1280.0, 900.0]);
    // Architectural's, whose numbers stand above their lines, so that the click meets the words and no line.
    let (line, begin) = baseline(&mut w, "dimensioning-architectural.horizontal-baseline");
    let page = page_id(&w);
    run_command(&mut w, "sheet.set_cell", json!({"page": page, "id": line, "cell": "Controls.Row_1", "formula": "50.8 mm"}));
    assert_eq!(numbers(&w, line), ["1\"", "2\""]);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    // The number of the second line, above the middle of it. A second click goes no deeper than the first.
    for click in ["first", "second"] {
        click_at(&mut w, begin.0 + 25.4 * MM, begin.1 + 0.5 + 2.4 * MM);
        assert_eq!(w.state().selection(), [line], "the {click} click");
    }
    type_text(&mut w, "wide");
    assert_eq!(w.state().edited_text_shape(), Some(line), "the first number is the text of the dimension");
    assert_eq!(w.state().edited_text(), Some("wide"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    // A field is not typed over (`docs/commands/text.md`), on a dimension as on every other shape.
    assert_eq!(numbers(&w, line), ["2\"", "wide1\""], "beside the measure, and the second number stays one");
    assert_eq!(w.state().ui_panics(), 0);
}
