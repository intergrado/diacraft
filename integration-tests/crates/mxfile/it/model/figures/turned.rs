//! The shapes draw.io draws itself, turned by `direction` and holding members: drawn as their own outline, with their name, their values and
//! the direction kept for a save.

use diacraft_doc::ShapeType;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx, warning};

const NAMES: [&str; 10] = ["cloud", "singleArrow", "doubleArrow", "curlyBracket", "module", "folder", "cube", "umlFrame", "callout", "umlLifeline"];

#[test]
fn dlib_v36_an_outline_of_draw_ios_own_is_drawn_for_every_direction_and_with_members() {
    for name in NAMES {
        let upright = S(&only(&read_cells(&vtx("a", "1", &format!("shape={name};"), 0.0, 0.0, 120.0, 80.0)))).geo().len();
        for direction in ["", "south", "west", "north"] {
            for member in [false, true] {
                let style = if direction.is_empty() { format!("shape={name};") } else { format!("shape={name};direction={direction};") };
                let mut cells = vtx("a", "1", &style, 0.0, 0.0, 120.0, 80.0);
                if member {
                    cells.push_str(&vtx("k", "a", "", 40.0, 30.0, 10.0, 10.0));
                }
                let read = read_cells(&cells);
                let shape = only(&read);
                let what = format!("{style} with a member: {member}");
                assert_eq!(shape.kind == ShapeType::Group, member, "{what}");
                assert!(shape.master.is_none(), "{what}");
                let s = S(&shape);
                assert_eq!(s.geo().len(), upright, "{what}: its own outline");
                let user = s.user();
                assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{what}");
                assert_eq!(user.get("drawio_direction").map(String::as_str), (!direction.is_empty()).then_some(direction), "{what}");
                assert!(!user.keys().any(|key| key.starts_with("library_master")), "{what}: no master is asked for: {user:?}");
                for class in ["drawio_library_shape_drawn", "drawio_shape_approximated"] {
                    assert_eq!(warning(&read, class).0, 0, "{what}: {class}");
                }
            }
        }
    }
}

#[test]
fn dlib_v36_the_look_up_is_exact_and_a_turned_or_filled_actor_is_a_stand_in() {
    for (style, name) in [("shape=UmlActor;", "UmlActor"), ("shape=Cloud;", "Cloud"), ("shape=umlActor;direction=south;", "umlActor")] {
        let read = read_cells(&vtx("a", "1", style, 0.0, 0.0, 30.0, 60.0));
        assert_eq!(warning(&read, "drawio_shape_approximated"), (1, vec![format!("{name} 1")]), "{style}");
        assert_eq!(warning(&read, "drawio_library_shape_drawn").0, 0, "{style}");
    }
    let holding = format!("{}{}", vtx("a", "1", "shape=umlActor;", 0.0, 0.0, 30.0, 60.0), vtx("k", "a", "", 5.0, 5.0, 10.0, 10.0));
    let read = read_cells(&holding);
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 1, "an actor with a member");
    assert_eq!(S(&only(&read)).user().get("drawio_shape").map(String::as_str), Some("umlActor"));
}

/// A picture on such a shape makes it a group of itself and the picture, as on any shape: its outline is drawn, and its name is not kept.
#[test]
fn an_outline_with_a_picture_is_a_group_and_keeps_no_name() {
    const PICTURE: &str = "image=data:image/png,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
    let read = read_cells(&vtx("a", "1", &format!("shape=folder;{PICTURE}"), 0.0, 0.0, 120.0, 80.0));
    let shape = only(&read);
    assert_eq!(shape.kind, ShapeType::Group);
    assert_eq!(S(&shape).geo()[0].kinds().len(), 10, "the folder's outline");
    assert_eq!(S(&shape).user().get("drawio_shape"), None);
}
