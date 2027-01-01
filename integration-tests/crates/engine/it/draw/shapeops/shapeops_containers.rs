//! The containers of the shapes that an operation makes: a command that makes many shapes puts each where it is made.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::container::container::{add_container, assert_box, boxed, members};
use crate::draw::shapeops::shapeops::{doc, ids, rect, session_with};
use crate::draw::shapeops::shapeops_cases::{formula_of, make_container, relationships, tie};
use crate::draw::shapes::edit::{doc as doc_of, drop_shape};
use crate::{blank_session, check_session, run};

/// Two squares that overlap, and a container round them. → (session, the squares, the container)
fn overlapping_in_a_container() -> (Session, [u32; 2], u32) {
    let mut s = blank_session();
    let two = [drop_shape(&mut s, "rectangle", 3.0, 4.0), drop_shape(&mut s, "rectangle", 3.5, 4.3)];
    let c = add_container(&mut s, json!({"ids": two, "heading": "Stage"}));
    assert_eq!(members(&mut s, c), two, "the fixture: the container holds both");
    (s, two, c)
}

#[test]
fn a_command_that_makes_many_shapes_puts_each_in_the_container_it_is_made_inside() {
    let a = rect(1, (1.0, 1.0, 3.0, 3.0)).cell("Relationships", relationships(&[tie(4, &[3])])).build();
    let container = rect(3, (0.0, 0.0, 6.0, 6.0)).cell("Relationships", relationships(&[tie(1, &[1])])).build();
    let mut s = session_with(vec![a, rect(2, (2.0, 2.0, 4.0, 4.0)).build(), container]);
    make_container(&mut s, 3, "Container");
    let made_by_fragment = ids(&run(&mut s, "shape.fragment", json!({"ids": [1, 2]})), "ids");
    let d = doc(&s);
    for id in &made_by_fragment {
        assert_eq!(
            formula_of(d, *id, "Relationships").as_deref(),
            Some("SUM(DEPENDSON(4,Sheet.3!SheetRef()))"),
            "shape {id} is made inside the container"
        );
    }
    let holds = formula_of(d, 3, "Relationships").unwrap();
    for id in &made_by_fragment {
        assert!(holds.contains(&format!("Sheet.{id}!SheetRef()")), "the container names shape {id}: {holds}");
    }
}

#[test]
fn the_pieces_of_fragment_and_trim_take_the_places_of_two_members_and_the_frame_stays() {
    for (command, pieces) in [("shape.fragment", 3), ("shape.trim", 6)] {
        let (mut s, two, c) = overlapping_in_a_container();
        let was = boxed(doc_of(&s), c);
        let made = ids(&run(&mut s, command, json!({"ids": two})), "ids");
        assert_eq!(made.len(), pieces, "{command}: {made:?}");
        assert_eq!(members(&mut s, c), made, "{command}: every piece is a member, and nothing else is");
        assert_box(command, boxed(doc_of(&s), c), was);
        check_session(&s).unwrap();
    }
}

#[test]
fn the_copies_of_offset_join_their_shape_in_its_container_and_the_frame_grows_round_them() {
    let (mut s, [a, b], c) = overlapping_in_a_container();
    let was = boxed(doc_of(&s), c);
    let made = ids(&run(&mut s, "shape.offset", json!({"ids": [a], "distance": 0.1})), "ids");
    let [outer, inner] = made[..] else { panic!("one copy outside and one inside: {made:?}") };
    assert_eq!(members(&mut s, c), [a, b, outer, inner]);
    // The first square is at the lower left, so the frame grows by the distance there and stays at the other two sides.
    assert_box("Offset", boxed(doc_of(&s), c), (was.0 - 0.1, was.1 - 0.1, was.2, was.3));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(members(&mut s, c), [a, b], "one undo step takes the copies and the growth back");
    assert_box("undone", boxed(doc_of(&s), c), was);
}
