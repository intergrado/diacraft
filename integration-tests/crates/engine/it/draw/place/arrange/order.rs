//! Drawing order: to the front and the back, one place forward and backward, within a band and among a group's members.

use super::*;

// ---- drawing order ----------------------------------------------------------------------------------------------------------------

/// Five stencil shapes, 1 to 5, bottom first.
fn five() -> Session {
    let mut s = blank_session();
    for (i, master) in ["legacy.rectangle", "legacy.circle", "legacy.hexagon", "legacy.triangle", "legacy.ellipse"].into_iter().enumerate() {
        drop_shape(&mut s, master, 1.5 + 2.0 * f64::from(u32::try_from(i).unwrap()), 2.0);
    }
    assert_eq!(order(doc(&s)), [1, 2, 3, 4, 5]);
    s
}
fn put(s: &mut Session, ids: &[u32], to: &str) -> Json {
    run(s, "shape.order", json!({"ids": ids, "to": to}))
}

#[test]
fn bring_to_front_and_send_to_back_move_to_the_ends_of_the_page_part() {
    let mut s = five();
    assert_eq!(put(&mut s, &[2], "front"), json!({"page": 1, "moved": 1}), "the shapes named that changed place");
    assert_eq!(order(doc(&s)), [1, 3, 4, 5, 2]);
    put(&mut s, &[4], "back");
    assert_eq!(order(doc(&s)), [4, 1, 3, 5, 2]);
    // Several keep the order they have among themselves, whatever order they are named in.
    put(&mut s, &[5, 1], "front");
    assert_eq!(order(doc(&s)), [4, 3, 2, 1, 5]);
    put(&mut s, &[2, 3], "back");
    assert_eq!(order(doc(&s)), [3, 2, 4, 1, 5]);
    // Already there: nothing moves, no undo step.
    let before = snapshot(&s);
    assert_eq!(put(&mut s, &[5], "front"), json!({"page": 1, "moved": 0}));
    assert_eq!(put(&mut s, &[3, 2], "back"), json!({"page": 1, "moved": 0}));
    assert_unchanged(&s, &before, "");
}

#[test]
fn bring_forward_and_send_backward_move_one_place_and_a_block_at_the_end_stays() {
    let mut s = five();
    put(&mut s, &[2], "forward");
    assert_eq!(order(doc(&s)), [1, 3, 2, 4, 5]);
    put(&mut s, &[2], "backward");
    assert_eq!(order(doc(&s)), [1, 2, 3, 4, 5]);
    // Two together move past one shape each.
    put(&mut s, &[2, 3], "forward");
    assert_eq!(order(doc(&s)), [1, 4, 2, 3, 5]);
    put(&mut s, &[2, 3], "backward");
    assert_eq!(order(doc(&s)), [1, 2, 3, 4, 5]);
    // Apart: each past its neighbour. At the end: stays.
    put(&mut s, &[1, 3, 5], "forward");
    assert_eq!(order(doc(&s)), [2, 1, 4, 3, 5]);
    let before = snapshot(&s);
    assert_eq!(put(&mut s, &[3, 5], "forward"), json!({"page": 1, "moved": 0}));
    assert_eq!(put(&mut s, &[2], "backward"), json!({"page": 1, "moved": 0}));
    assert_unchanged(&s, &before, "no undo step for an order that does not change");
}

#[test]
fn an_order_is_one_undo_step_and_a_save_keeps_it() {
    let mut s = five();
    run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": {"id": 5}}));
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    put(&mut s, &[1, 2], "front");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(order(doc(&s)), [3, 4, 5, 6, 1, 2]);
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    // The writer keeps the order of the page part, and a drawing read from a file keeps it too.
    let dir = Dir::new();
    let path = dir.path("order.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert_eq!(order(doc(&t)), [3, 4, 5, 6, 1, 2]);
    // Reorder the file as read and save it over: the order is the new one.
    put(&mut t, &[6], "back");
    run(&mut t, "file.save", json!({}));
    let mut u = Session::isolated();
    run(&mut u, "file.open", json!({"path": path}));
    assert_eq!(order(doc(&u)), [6, 3, 4, 5, 1, 2]);
    // The shapes themselves are where they were.
    assert_corners("read back", doc(&u), 3, corners(doc(&s), 3));
}

/// Shapes 1, 2 and 3 with these `DisplayLevel`s, in that order.
#[expect(clippy::cast_precision_loss, reason = "the three shapes of a band are exact in f64")]
fn banded(levels: [&str; 3]) -> (Session, Dir) {
    let shapes: String = levels
        .iter()
        .enumerate()
        .map(|(i, level)| file_box(u32::try_from(i).unwrap() + 1, 2.0 + i as f64, 3.0, &format!(r#"<Cell N="DisplayLevel" V="{level}"/>"#)))
        .collect();
    open_page(&shapes, "")
}
#[test]
fn a_shape_is_moved_within_its_band_and_never_past_a_higher_one() {
    // Bands 0, 0 and 25000; Bring to Front on the first puts it just before the third.
    let (mut s, _dir) = banded(["0", "0", "25000"]);
    put(&mut s, &[1], "front");
    assert_eq!(order(doc(&s)), [2, 1, 3]);
    assert_eq!(put(&mut s, &[3], "front"), json!({"page": 1, "moved": 0}));
    assert_eq!(put(&mut s, &[3], "back"), json!({"page": 1, "moved": 0}), "the third is at the back of its own band");
    assert_eq!(put(&mut s, &[1], "forward"), json!({"page": 1, "moved": 0}), "one place forward is past the band");
    put(&mut s, &[1], "back");
    assert_eq!(order(doc(&s)), [1, 2, 3]);
    // Nothing is written for the band: the order commands never carry a shape out of it (does not arise).
    assert_eq!(local(doc(&s), 3, "DisplayLevel").unwrap().1.as_deref(), Some("25000"));
    assert!(local(doc(&s), 1, "DisplayLevel").unwrap().1.as_deref() == Some("0"));
    // A shape in the reserved band -32768 has none to keep: it goes to the very front.
    let (mut t, _dir2) = banded(["0", "-32768", "25000"]);
    put(&mut t, &[2], "front");
    assert_eq!(order(doc(&t)), [1, 3, 2]);
    put(&mut t, &[2], "back");
    assert_eq!(order(doc(&t)), [2, 1, 3]);
}

#[test]
fn the_members_of_a_group_are_ordered_among_themselves() {
    let member = |id: u32| shape(id, &format!(r#"<Cell N="PinX" V="{id}"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#));
    let group = shape_with(
        10,
        r#" Type="Group""#,
        &format!(
            r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="5"/><Cell N="Width" V="4"/><Cell N="Height" V="2"/><Shapes>{}{}{}</Shapes>"#,
            member(11),
            member(12),
            member(13)
        ),
    );
    let (mut s, _dir) = open_page(&format!("{}{group}", file_box(1, 1.0, 1.0, "")), "");
    let ids = |d: &Document| shape_of(d, 10).children.iter().map(|m| m.id).collect::<Vec<_>>();
    // The page part and the group's own list are separate: 11 to the front of its group, 1 to the front of the page.
    assert_eq!(put(&mut s, &[11, 1], "front"), json!({"page": 1, "moved": 2}));
    assert_eq!(ids(doc(&s)), [12, 13, 11]);
    assert_eq!(order(doc(&s)), [10, 1]);
    put(&mut s, &[13], "back");
    assert_eq!(ids(doc(&s)), [13, 12, 11]);
}
