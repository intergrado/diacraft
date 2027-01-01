//! **One picture that two shapes show**, over the saves into one `.vsdx`: a shape duplicated after a save, on its page and on another, and the copy that is left when the first shape goes. The copy
//! may have a PNG part of its own, and no save adds another.

use serde_json::json;

use super::{Change, Desk, FILE, a_box_on_the_page, first_id, for_both_kinds, nothing};

#[test]
fn a_picture_duplicated_after_a_save_stays_on_both_shapes() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, change) in [("no change", nothing as Change), ("a box more", a_box_on_the_page)] {
            let (mut desk, id) = Desk::saved_with(format!("{kind:?}, {name}"), kind);
            desk.run("shape.duplicate", json!({"ids": [id], "dx": 3.0, "dy": 0.0}));
            let both = [kind.picture(), kind.picture()];
            desk.save("with the copy", &both, 2);
            desk.four_saves(&both, 2, change);
            found.extend(desk.ended());
        }
        found
    });
}

/// The copy of the shape stands on another page, and so does the picture of a copied page.
#[test]
fn a_picture_copied_to_another_page_after_a_save_stays_on_both() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for whole_page in [false, true] {
            let case = format!("{kind:?}, {}", if whole_page { "the page duplicated" } else { "the shape pasted" });
            let (mut desk, id) = Desk::saved_with(case, kind);
            if whole_page {
                desk.run("page.duplicate", json!({ "id": 1 }));
            } else {
                desk.run("page.add", json!({ "name": "Second" }));
                desk.run("edit.copy", json!({ "ids": [id] }));
                desk.run("edit.paste", json!({ "page": 2 }));
            }
            let both = [kind.picture(), kind.picture()];
            desk.save("with the copy", &both, 2);
            desk.four_saves(&both, 2, a_box_on_the_page);
            found.extend(desk.ended());
        }
        found
    });
}

/// The picture has one part again once one shape shows it.
#[test]
fn the_copy_of_a_picture_stays_when_the_first_shape_is_deleted() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for saved_between in [false, true] {
            let case = format!("{kind:?}, {}", if saved_between { "a save with both" } else { "no save with both" });
            let (mut desk, id) = Desk::saved_with(case, kind);
            let copy = first_id(&desk.run("shape.duplicate", json!({"ids": [id], "dx": 3.0, "dy": 0.0})));
            if saved_between {
                desk.save("with the copy", &[kind.picture(), kind.picture()], 2);
            }
            desk.run("shape.delete", json!({ "ids": [id] }));
            desk.save("with the copy alone", &[kind.picture()], 1);
            desk.four_saves(&[kind.picture()], 1, |desk, _| {
                desk.run("shape.move", json!({"ids": [copy], "dx": 0.25, "dy": 0.0}));
            });
            found.extend(desk.ended());
        }
        found
    });
}

#[test]
fn a_picture_that_two_shapes_show_from_the_start_stays_on_both() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, change) in [("no change", nothing as Change), ("a box more", a_box_on_the_page)] {
            let mut desk = Desk::new(format!("{kind:?}, {name}"));
            desk.put(kind, 1, 2.0);
            desk.put(kind, 1, 6.0);
            let both = [kind.picture(), kind.picture()];
            desk.save_as(FILE, &both, 2);
            desk.four_saves(&both, 2, change);
            found.extend(desk.ended());
        }
        found
    });
}

/// Two frames of one SVG with two sizes: the change of one leaves the other its picture.
#[test]
fn the_two_shapes_of_one_picture_stay_when_one_is_resized_before_each_save() {
    for_both_kinds(|kind| {
        let mut desk = Desk::new(format!("{kind:?}"));
        desk.put(kind, 1, 2.0);
        let second = desk.put(kind, 1, 6.0);
        let both = [kind.picture(), kind.picture()];
        desk.save_as(FILE, &both, 2);
        desk.four_saves(&both, 2, |desk, number| {
            let width = 2.0 + number as f64 * 0.5;
            desk.run("shape.resize", json!({"id": second, "x": 4.0, "y": 3.0, "width": width, "height": width / 2.0}));
        });
        desk.ended()
    });
}
