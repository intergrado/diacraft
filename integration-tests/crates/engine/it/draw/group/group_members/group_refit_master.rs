//! On a group whose members come from a master: a member cell that comes from the master by a formula naming a sheet keeps the group
//! as it is, while a group made on the page is still fitted to its moved member.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::{blank_session, check_session, run};

/// Three rectangles on page 1 grouped, put in a master named "Trio", the group on the page deleted, and an instance dropped at (3, 6).
fn trio(plain_pins: bool) -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    run(&mut s, "page.auto_size", json!({"on": false}));
    let mut rectangles = Vec::new();
    for (x, y) in [(2.0, 5.0), (4.0, 5.0), (3.0, 7.0)] {
        rectangles.push(id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}))));
    }
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": rectangles})));
    let master = id_of(&run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [group], "name": "Trio"})));
    if plain_pins {
        plain_master_pins(&mut s, master);
    }
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [group]}));
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"master": "Trio", "stencil": "document", "page": 1, "x": 3.0, "y": 6.0})));
    let parts = doc(&s)
        .shape(&doc(&s).find_shape(diacraft_doc::Owner::Page(1), dropped).expect("the dropped group"))
        .expect("the dropped group")
        .children
        .iter()
        .map(|part| part.id)
        .collect();
    (s, dropped, parts)
}

/// Replaces the pins of every member of master `master` with plain numbers.
fn plain_master_pins(s: &mut Session, master: u32) {
    let pins: Vec<(u32, [f64; 2])> = {
        let d = doc(s);
        let m = d.master(master).expect("the master");
        let group = m.shapes.iter().next().expect("the master group");
        group
            .children
            .iter()
            .map(|part| {
                let pin = |name: &str| part.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(|value| value.number());
                (part.id, [pin("PinX").expect("PinX"), pin("PinY").expect("PinY")])
            })
            .collect()
    };
    for (id, [x, y]) in pins {
        for (cell, value) in [("PinX", x), ("PinY", y)] {
            run(s, "sheet.set_cell", json!({"master": master, "id": id, "cell": cell, "formula": format!("{value} in")}));
        }
    }
}

fn widths(s: &Session, ids: &[u32]) -> Vec<f64> {
    ids.iter().map(|id| num(doc(s), *id, "Width")).collect()
}

fn assert_widths_stay(before: &[f64], after: &[f64], what: &str) {
    assert_eq!(before.len(), after.len(), "{what}");
    for (at, (was, now)) in before.iter().zip(after).enumerate() {
        assert!((was - now).abs() < 1.0e-9, "{what}: width {at} went from {was} to {now}");
    }
}

#[test]
fn moving_a_member_of_a_master_group_keeps_the_widths_of_its_parts_and_the_group() {
    let (mut s, group, parts) = trio(false);
    let mut ids = vec![group];
    ids.extend(&parts);
    let before = widths(&s, &ids);
    run(&mut s, "shape.move_by", json!({"ids": [parts[1]], "dx": 3.0, "dy": 0.0}));
    assert_eq!(check_session(&s), Ok(()));
    assert_widths_stay(&before, &widths(&s, &ids), "a master group with sheet formulas");
}

#[test]
fn moving_a_member_of_a_master_group_whose_pins_are_plain_numbers_keeps_the_widths() {
    let (mut s, group, parts) = trio(true);
    let mut ids = vec![group];
    ids.extend(&parts);
    let before = widths(&s, &ids);
    run(&mut s, "shape.move_by", json!({"ids": [parts[1]], "dx": 3.0, "dy": 0.0}));
    assert_eq!(check_session(&s), Ok(()));
    assert_widths_stay(&before, &widths(&s, &ids), "a master group with plain pins and sheet width formulas");
}

#[test]
fn a_group_drawn_on_the_page_is_still_fitted_to_its_moved_member() {
    let mut s = blank_session();
    run(&mut s, "page.auto_size", json!({"on": false}));
    let mut rectangles = Vec::new();
    for (x, y) in [(2.0, 5.0), (4.0, 5.0), (3.0, 7.0)] {
        let points = json!([[x - 0.75, y - 0.5], [x + 0.75, y + 0.5]]);
        rectangles.push(id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}))));
    }
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": rectangles})));
    let before = num(doc(&s), group, "Width");
    run(&mut s, "shape.move_by", json!({"ids": [rectangles[1]], "dx": 3.0, "dy": 0.0}));
    assert_eq!(check_session(&s), Ok(()));
    let after = num(doc(&s), group, "Width");
    assert!((before - 3.5).abs() < 1.0e-9, "the three rectangles span 3.5 in before the move, not {before}");
    assert!((after - 6.5).abs() < 1.0e-9, "the group fits the moved rectangle at 6.5 in wide, not {after}");
}
