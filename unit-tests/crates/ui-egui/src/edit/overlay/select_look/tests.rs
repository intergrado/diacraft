use egui::pos2;

use super::*;

fn item(lo: P, hi: P) -> Item {
    Item {
        id: 1,
        kind: Kind::Shape,
        is_group: false,
        open_line: false,
        corners: [lo, (hi.0, lo.1), hi, (lo.0, hi.1)],
        frame: (lo, hi),
        turned: false,
        in_turned_group: false,
        groups_turn: Default::default(),
        rotate_locked: false,
        size_locks: Default::default(),
        guards: Default::default(),
        end_locks: [false, false],
        no_obj_handles: false,
        no_align_box: false,
        pin: ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0),
        parent: None,
        select_mode: 1,
        holds_members: false,
        snap_members: true,
        degrees: 0.0,
        outline: Vec::new(),
        painted: Vec::new(),
        filled: Vec::new(),
        curves: Vec::new(),
        more: Vec::new(),
        own_blocks: 0,
        inks: Vec::new(),
        fill_shows: Default::default(),
        dress: crate::edit::scene::Dress::UNREAD,
        said: None,
        hidden: false,
        text_blocks: Vec::new(),
        ends: None,
        glue: [None, None],
        bounds: (lo, hi),
        resizing: Default::default(),
    }
}

/// The box round `items`, grown by `margin`, as the combined box of several shapes is drawn.
fn combined_box(items: &[&Item], margin: f64) -> Option<(P, P)> {
    grown(SetFrame::of(items.iter().copied())?.joint, margin)
}

/// The combined box takes in every item and is grown by the margin on each side; nothing selected, or a box that is not a number, has none.
#[test]
fn the_combined_box_takes_in_every_item_and_grows_by_the_margin() {
    let (a, b) = (item((1.0, 2.0), (2.0, 3.0)), item((4.0, 1.0), (5.0, 2.5)));
    assert_eq!(combined_box(&[&a, &b], 0.0), Some(((1.0, 1.0), (5.0, 3.0))));
    assert_eq!(combined_box(&[&a, &b], 0.25), Some(((0.75, 0.75), (5.25, 3.25))));
    assert_eq!(combined_box(&[&a], 0.0), Some(a.bounds), "one item is its own box");
    assert_eq!(combined_box(&[], 0.0), None);
    let broken = item((f64::NAN, f64::NAN), (f64::NAN, f64::NAN));
    assert_eq!(combined_box(&[&broken], 0.0), None, "a box that is not a number is not drawn");
}

/// Four points are a rectangle with its sides along the screen's only when each is at a corner of their bounds, whichever way round they are given.
#[test]
fn four_points_are_upright_only_when_they_are_the_corners_of_their_bounds() {
    let square = [pos2(0.0, 0.0), pos2(4.0, 0.0), pos2(4.0, 3.0), pos2(0.0, 3.0)];
    assert_eq!(upright(&square), Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(4.0, 3.0))));
    let flipped = [square[1], square[0], square[3], square[2]];
    assert!(upright(&flipped).is_some(), "a flipped box is still upright");
    let turned = [pos2(2.0, 0.0), pos2(4.0, 1.5), pos2(2.0, 3.0), pos2(0.0, 1.5)];
    assert_eq!(upright(&turned), None, "a box turned 45 degrees is not");
}
