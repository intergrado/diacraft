//! A member that is moved or sized by hand goes on following its group: a drag, an arrow key, a handle, and what the Arrange commands do write the share of the group's size again, with a new factor,
//! in each cell that held one. A place or a size that is typed (Size & Position) stands as the number, for that cell alone.

mod group_ties;
mod part_shares;

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::group::group_drawn::{double_width, draw, formula, formulas, near, older_group, rectangle_and_ellipse, set_cell, shares};
use crate::draw::group::group_geometry::{cells_dump, group};
use crate::draw::group::group_size::{FOLLOWS, factor, four_numbers, number, opened};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run};

const ALL: [bool; 4] = [true; 4];

// ---- the Arrange commands ---------------------------------------------------------------------------------------------------------------

/// Three rectangles half an inch square inside the large one, their middles at (1.75, 1.75), (2.5, 1.75) and (4.25, 2.25) on the page.
const THREE: [((f64, f64), (f64, f64)); 3] = [((1.5, 1.5), (2.0, 2.0)), ((2.25, 1.5), (2.75, 2.0)), ((4.0, 2.0), (4.5, 2.5))];

/// A group 4 by 3 inches with its lower left corner at (1, 1): a rectangle of that size, and a rectangle 1 by 1 at (2, 2) inside it. → the group and the small one, whose four numbers
/// (`Width`, `Height`, `PinX`, `PinY`) are 1, 1, 1.5 and 1.5. The small one can move and grow inside with no change of the group's own cells.
fn small_in_large(s: &mut Session) -> (u32, u32) {
    let large = draw(s, "rectangle", (1.0, 1.0), (5.0, 4.0));
    let small = draw(s, "rectangle", (2.0, 2.0), (3.0, 3.0));
    let g = group(s, &[large, small]);
    near(four_numbers(doc(s), small), [1.0, 1.0, 1.5, 1.5], "the small one before");
    assert_eq!(shares(doc(s), small, g), ALL);
    (g, small)
}

/// A group 4 by 3 inches with its lower left corner at (1, 1): a rectangle of that size, and the rectangles `inside` it.
fn several_in_large<const N: usize>(s: &mut Session, inside: [((f64, f64), (f64, f64)); N]) -> (u32, [u32; N]) {
    let large = draw(s, "rectangle", (1.0, 1.0), (5.0, 4.0));
    let small = inside.map(|(from, to)| draw(s, "rectangle", from, to));
    let mut all = vec![large];
    all.extend(small);
    (group(s, &all), small)
}

/// Checks that the member `id` of the group `g` holds the numbers `want`, in the order of `FOLLOWS`, and which of its cells are shares of the group: `tied`. Each share gives its number.
#[track_caller]
fn holds(d: &Document, g: u32, id: u32, want: [f64; 4], tied: [bool; 4], what: &str) {
    near(four_numbers(d, id), want, what);
    assert_eq!(shares(d, id, g), tied, "{what}: {:?}", formulas(d, id));
    for ((name, side), tied) in FOLLOWS.iter().zip(tied) {
        let text = formula(d, id, name);
        if tied {
            let share = factor(text.as_deref().unwrap(), g, side).unwrap();
            let (gives, held) = (share * number(d, g, side), number(d, id, name));
            assert!((gives - held).abs() < 1.0e-12, "{what}, {name}: `{text:?}` gives {gives} and the cell holds {held}");
        } else {
            assert_eq!(text, None, "{what}, {name}: a plain number");
        }
    }
}

/// Checks what the last command made of the member `id` ([`holds`]), that the group's own cells stayed, that one undo gives `was` back and a redo the new cells, and that the group made
/// twice as wide by its cell takes along each cell along x that is a share, and no other.
#[track_caller]
fn follows_after(s: &mut Session, (g, id): (u32, u32), was: &[String], want: [f64; 4], tied: [bool; 4], what: &str) {
    holds(doc(s), g, id, want, tied, what);
    near(four_numbers(doc(s), g), [4.0, 3.0, 3.0, 2.5], &format!("{what}: the group's own cells"));
    let after = cells_dump(doc(s), id);
    run(s, "edit.undo", json!({}));
    assert_eq!(cells_dump(doc(s), id), was, "{what}: undone");
    run(s, "edit.redo", json!({}));
    assert_eq!(cells_dump(doc(s), id), after, "{what}: done again");
    double_width(s, g, true);
    let by = |tied: bool| if tied { 2.0 } else { 1.0 };
    let wide = [want[0] * by(tied[0]), want[1], want[2] * by(tied[2]), want[3]];
    holds(doc(s), g, id, wide, tied, &format!("{what}, the group twice as wide"));
    assert_eq!(check_session(s), Ok(()));
}

// ---- one member changed alone ---------------------------------------------------------------------------------------------------------

#[test]
fn a_member_dragged_inside_its_group_holds_its_place_as_a_share_again_and_follows_the_group() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let was = cells_dump(doc(&s), b);
    let sizes = formulas(doc(&s), b)[..2].to_vec();
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.25}));
    assert_eq!(formulas(doc(&s), b)[..2], sizes, "its size was not touched");
    assert_eq!(formula(doc(&s), b, "PinX"), Some(format!("Sheet.{g}!Width*0.5")), "the new share");
    follows_after(&mut s, (g, b), &was, [1.0, 1.0, 2.0, 1.75], ALL, "a drag");
}

#[test]
fn a_member_moved_by_ten_presses_of_an_arrow_key_follows_the_group() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let up = formula(doc(&s), b, "PinY");
    let mut was = Vec::new();
    for _ in 0..10 {
        was = cells_dump(doc(&s), b);
        run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.0625, "dy": 0.0, "keys": true}));
    }
    assert_eq!(formula(doc(&s), b, "PinY"), up, "nothing moved it up");
    follows_after(&mut s, (g, b), &was, [1.0, 1.0, 2.125, 1.5], ALL, "ten presses");
}

#[test]
fn a_member_sized_by_its_right_handle_holds_its_width_and_its_place_as_shares_again_and_follows_the_group() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let was = cells_dump(doc(&s), b);
    let [_, height, _, up] = formulas(doc(&s), b);
    run(&mut s, "shape.resize", json!({"page": 1, "id": b, "x": 2.0, "y": 2.0, "width": 1.5, "height": 1.0}));
    let [_, height_now, _, up_now] = formulas(doc(&s), b);
    assert_eq!((height_now, up_now), (height, up), "the cells the handle does not change are the ones they were");
    follows_after(&mut s, (g, b), &was, [1.5, 1.0, 1.75, 1.5], ALL, "the right handle");
}

#[test]
fn a_width_typed_for_a_member_is_a_number_and_its_place_and_height_go_on_following_the_group() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let was = cells_dump(doc(&s), b);
    run(&mut s, "shape.size", json!({"page": 1, "ids": [b], "width": 0.75}));
    follows_after(&mut s, (g, b), &was, [0.75, 1.0, 1.5, 1.5], [false, true, true, true], "a width typed");
}

#[test]
fn a_place_typed_for_a_member_is_a_number_on_the_axis_it_was_typed_for() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let was = cells_dump(doc(&s), b);
    run(&mut s, "shape.place", json!({"page": 1, "ids": [b], "x": 4.0}));
    follows_after(&mut s, (g, b), &was, [1.0, 1.0, 3.0, 1.5], [true, true, false, true], "an x typed");
}

#[test]
fn the_height_that_a_locked_proportion_takes_from_a_typed_width_goes_on_following_the_group() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    run(&mut s, "shape.protect", json!({"page": 1, "ids": [b], "locks": {"LockAspect": true}}));
    let was = cells_dump(doc(&s), b);
    run(&mut s, "shape.size", json!({"page": 1, "ids": [b], "width": 0.5}));
    follows_after(&mut s, (g, b), &was, [0.5, 0.5, 1.5, 1.5], [false, true, true, true], "a width typed, the height locked to it");
}

#[test]
fn a_pin_put_elsewhere_in_a_member_keeps_the_place_of_the_member_as_a_share() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let was = cells_dump(doc(&s), b);
    run(&mut s, "shape.pin", json!({"page": 1, "ids": [b], "at": {"x": 0.25, "y": 0.5}, "shape_stays": true}));
    follows_after(&mut s, (g, b), &was, [1.0, 1.0, 1.25, 1.5], ALL, "the pin dragged to the left");
}

#[test]
fn a_member_moved_by_a_distance_follows_the_group() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    let was = cells_dump(doc(&s), b);
    run(&mut s, "shape.move_by", json!({"page": 1, "ids": [b], "distance": 0.5, "angle": 180.0}));
    follows_after(&mut s, (g, b), &was, [1.0, 1.0, 1.0, 1.5], ALL, "Move Shapes");
}

// ---- several members, and groups in groups ----------------------------------------------------------------------------------------------

#[test]
fn two_members_dragged_and_sized_together_both_follow_the_group() {
    let mut s = blank_session();
    let (g, [b, c]) = several_in_large(&mut s, [((2.0, 2.0), (3.0, 3.0)), ((3.5, 1.5), (4.5, 2.5))]);
    let was = [b, c].map(|id| cells_dump(doc(&s), id));
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b, c], "dx": -0.25, "dy": 0.125}));
    holds(doc(&s), g, b, [1.0, 1.0, 1.25, 1.625], ALL, "the first, moved");
    holds(doc(&s), g, c, [1.0, 1.0, 2.75, 1.125], ALL, "the second, moved");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!([b, c].map(|id| cells_dump(doc(&s), id)), was, "one undo step takes both back");
    // Their joint box, 2.5 by 1.5 at (2, 1.5), made 2 wide by its right handle.
    run(&mut s, "shape.resize", json!({"page": 1, "ids": [b, c], "x": 2.0, "y": 1.5, "width": 2.0, "height": 1.5}));
    holds(doc(&s), g, b, [0.8, 1.0, 1.4, 1.5], ALL, "the first, sized");
    holds(doc(&s), g, c, [0.8, 1.0, 2.6, 1.0], ALL, "the second, sized");
    double_width(&mut s, g, true);
    holds(doc(&s), g, b, [1.6, 1.0, 2.8, 1.5], ALL, "the first, the group twice as wide");
    holds(doc(&s), g, c, [1.6, 1.0, 5.2, 1.0], ALL, "the second, the group twice as wide");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_dragged_out_of_the_box_of_its_group_follows_the_larger_group() {
    let mut s = blank_session();
    let [a, b] = rectangle_and_ellipse(&mut s);
    let g = group(&mut s, &[a, b]);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.0}));
    let d = doc(&s);
    assert!((number(d, g, "Width") - 5.0).abs() < 1.0e-9, "the group fits its members: {}", number(d, g, "Width"));
    holds(d, g, a, [2.0, 1.0, 1.0, 0.5], ALL, "the member that stayed");
    holds(d, g, b, [1.5, 1.25, 4.25, 2.625], ALL, "the member dragged");
    double_width(&mut s, g, true);
    holds(doc(&s), g, b, [3.0, 1.25, 8.5, 2.625], ALL, "the group twice as wide");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_of_a_group_in_a_group_follows_both_after_a_drag_and_so_does_the_inner_group() {
    let mut s = blank_session();
    let large = draw(&mut s, "rectangle", (1.0, 1.0), (7.0, 5.0));
    let [box_in, small] = [((2.0, 1.5), (4.5, 3.5)), ((2.5, 2.0), (3.0, 2.5))].map(|(from, to)| draw(&mut s, "rectangle", from, to));
    let inner = group(&mut s, &[box_in, small]);
    let outer = group(&mut s, &[large, inner]);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [small], "dx": 0.5, "dy": 0.0}));
    holds(doc(&s), inner, small, [0.5, 0.5, 1.25, 0.75], ALL, "the member of the inner group");
    holds(doc(&s), outer, inner, [2.5, 2.0, 2.25, 1.5], ALL, "the inner group, not moved");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [inner], "dx": 1.0, "dy": 0.0}));
    holds(doc(&s), outer, inner, [2.5, 2.0, 3.25, 1.5], ALL, "the inner group, moved");
    run(&mut s, "shape.resize", json!({"page": 1, "id": inner, "x": 3.0, "y": 1.5, "width": 3.0, "height": 2.0}));
    holds(doc(&s), outer, inner, [3.0, 2.0, 3.5, 1.5], ALL, "the inner group, sized");
    holds(doc(&s), inner, small, [0.6, 0.5, 1.5, 0.75], ALL, "its member, by the share it has");
    double_width(&mut s, outer, true);
    holds(doc(&s), outer, inner, [6.0, 2.0, 7.0, 1.5], ALL, "the inner group, the outer one twice as wide");
    holds(doc(&s), inner, small, [1.2, 0.5, 3.0, 0.75], ALL, "its member, the outer one twice as wide");
    assert_eq!(check_session(&s), Ok(()));
}

/// A group of a rectangle 1 by 1 at (2, 1.5) and one 0.5 by 1 at (4, 1.5) whose width is guarded: 2.5 by 1 inches.
fn with_a_guarded_width(s: &mut Session) -> u32 {
    let plain = draw(s, "rectangle", (2.0, 1.5), (3.0, 2.5));
    let guarded = draw(s, "rectangle", (4.0, 1.5), (4.5, 2.5));
    set_cell(s, guarded, "Width", "GUARD(0.5 in)");
    group(s, &[plain, guarded])
}

#[test]
fn a_group_in_a_group_sized_by_a_handle_fits_a_member_that_does_not_follow_as_a_group_on_the_page_does() {
    let sized = |s: &mut Session, g: u32| run(s, "shape.resize", json!({"page": 1, "id": g, "x": 2.0, "y": 1.5, "width": 5.0, "height": 1.0}));
    let mut s = blank_session();
    let alone = with_a_guarded_width(&mut s);
    sized(&mut s, alone);
    // The guarded one keeps 0.5 about its place, 4.5 of 5 along, so the box of the two is 4.75 wide.
    let want = number(doc(&s), alone, "Width");
    assert!((want - 4.75).abs() < 1.0e-9, "on the page: {want}");
    let mut s = blank_session();
    let large = draw(&mut s, "rectangle", (1.0, 1.0), (8.0, 4.0));
    let inner = with_a_guarded_width(&mut s);
    let outer = group(&mut s, &[large, inner]);
    sized(&mut s, inner);
    holds(doc(&s), outer, inner, [want, 1.0, 1.0 + want / 2.0, 1.0], ALL, "in a group");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn members_aligned_distributed_flipped_and_turned_together_hold_their_places_as_shares() {
    type Row = (&'static str, Value, [(f64, f64); 3]);
    // The command, what it is asked, and where the middles of the three then are on the page.
    let table: [Row; 4] = [
        ("shape.align", json!({"how": "bottom"}), [(1.75, 1.75), (2.5, 1.75), (4.25, 1.75)]),
        ("shape.distribute", json!({"how": "space_across"}), [(1.75, 1.75), (3.0, 1.75), (4.25, 2.25)]),
        ("shape.flip", json!({"axis": "horizontal"}), [(4.25, 1.75), (3.5, 1.75), (1.75, 2.25)]),
        ("shape.rotate", json!({"by": 180.0}), [(4.25, 2.25), (3.5, 2.25), (1.75, 1.75)]),
    ];
    for (command, mut params, middles) in table {
        let mut s = blank_session();
        let (g, three) = several_in_large(&mut s, THREE);
        let was = three.map(|id| cells_dump(doc(&s), id));
        params["page"] = json!(1);
        params["ids"] = json!(three);
        run(&mut s, command, params);
        for (id, (x, y)) in three.into_iter().zip(middles) {
            holds(doc(&s), g, id, [0.5, 0.5, x - 1.0, y - 1.0], ALL, command);
        }
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(three.map(|id| cells_dump(doc(&s), id)), was, "{command}: undone");
        run(&mut s, "edit.redo", json!({}));
        double_width(&mut s, g, true);
        for (id, (x, y)) in three.into_iter().zip(middles) {
            holds(doc(&s), g, id, [1.0, 0.5, (x - 1.0) * 2.0, y - 1.0], ALL, &format!("{command}, the group twice as wide"));
        }
        assert_eq!(check_session(&s), Ok(()), "{command}");
    }
}

// ---- what is left alone -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_that_holds_plain_numbers_keeps_numbers_whatever_moves_or_sizes_it() {
    let moves = [
        ("shape.move", json!({"ids": [22], "dx": -0.5, "dy": 0.0})),
        ("shape.resize", json!({"id": 22, "x": 5.0, "y": 3.0, "width": 0.5, "height": 1.0})),
        ("shape.size", json!({"ids": [22], "width": 0.5})),
        ("shape.align", json!({"ids": [21, 22], "how": "middle"})),
    ];
    for (command, mut params) in moves {
        let dir = Dir::new();
        let mut s = opened(&dir, &older_group());
        let was = cells_dump(doc(&s), 22);
        params["page"] = json!(1);
        run(&mut s, command, params);
        assert_ne!(cells_dump(doc(&s), 22), was, "{command} changed it");
        for id in [21, 22] {
            assert!(formulas(doc(&s), id).iter().all(Option::is_none), "{command}, shape {id}: {:?}", formulas(doc(&s), id));
        }
    }
}

#[test]
fn a_formula_of_the_members_own_becomes_a_share_and_the_shares_beside_it_stay() {
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    set_cell(&mut s, b, "PinX", &format!("Sheet.{g}!Width*0.25+0.5 in"));
    near(four_numbers(doc(&s), b), [1.0, 1.0, 1.5, 1.5], "the formula gives the place it had");
    let was = cells_dump(doc(&s), b);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.25}));
    follows_after(&mut s, (g, b), &was, [1.0, 1.0, 2.0, 1.75], ALL, "a formula of another form");
}

#[test]
fn the_size_of_a_member_that_is_turned_or_set_to_reposition_only_stays_a_number_when_it_is_dragged() {
    for (command, mut params) in [("shape.rotate", json!({"by": 30.0})), ("shape.set_behavior", json!({"in_group": "reposition"}))] {
        let mut s = blank_session();
        let large = draw(&mut s, "rectangle", (1.0, 1.0), (5.0, 4.0));
        let b = draw(&mut s, "rectangle", (2.0, 2.0), (3.0, 3.0));
        params["page"] = json!(1);
        params["ids"] = json!([b]);
        run(&mut s, command, params);
        let g = group(&mut s, &[large, b]);
        run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.0}));
        holds(doc(&s), g, b, [1.0, 1.0, 2.0, 1.5], [false, false, true, true], command);
        double_width(&mut s, g, true);
        holds(doc(&s), g, b, [1.0, 1.0, 4.0, 1.5], [false, false, true, true], &format!("{command}, the group twice as wide"));
    }
}

// ---- instances and files ----------------------------------------------------------------------------------------------------------------

#[test]
fn an_instance_dragged_and_sized_inside_its_group_follows_the_group() {
    let mut s = blank_session();
    let large = draw(&mut s, "rectangle", (1.0, 1.0), (7.0, 6.0));
    let instance = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let g = group(&mut s, &[large, instance]);
    let [w, h, px, py] = four_numbers(doc(&s), instance);
    assert_eq!(shares(doc(&s), instance, g), ALL);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [instance], "dx": 0.5, "dy": 0.0}));
    holds(doc(&s), g, instance, [w, h, px + 0.5, py], ALL, "an instance dragged");
    let corner = (px + 1.5 - w / 2.0, py + 1.0 - h / 2.0);
    run(&mut s, "shape.resize", json!({"page": 1, "id": instance, "x": corner.0, "y": corner.1, "width": w + 0.5, "height": h}));
    holds(doc(&s), g, instance, [w + 0.5, h, px + 0.75, py], ALL, "an instance sized");
    double_width(&mut s, g, true);
    holds(doc(&s), g, instance, [w * 2.0 + 1.0, h, px * 2.0 + 1.5, py], ALL, "the group twice as wide");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_shares_a_drag_wrote_are_in_the_saved_file_and_a_drag_after_it_is_opened_writes_them_again() {
    let dir = Dir::new();
    let path = dir.path("dragged.vsdx");
    let mut s = blank_session();
    let (g, b) = small_in_large(&mut s);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.25}));
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert_eq!(formulas(doc(&t), b), formulas(doc(&s), b), "the shares as they were saved");
    holds(doc(&t), g, b, [1.0, 1.0, 2.0, 1.75], ALL, "opened");
    run(&mut t, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.25, "dy": 0.0}));
    holds(doc(&t), g, b, [1.0, 1.0, 2.25, 1.75], ALL, "opened, and dragged");
    double_width(&mut t, g, true);
    holds(doc(&t), g, b, [2.0, 1.0, 4.5, 1.75], ALL, "the group twice as wide");
    assert_eq!(check_session(&t), Ok(()));
}
