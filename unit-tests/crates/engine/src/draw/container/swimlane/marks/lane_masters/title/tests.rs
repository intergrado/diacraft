use diacraft_doc::Value;

use super::Title;
use crate::stencil::container::Side;

fn title(side: Side) -> Title {
    Title { side, depth: 0.5, size: (6.0, 2.0) }
}

/// The box of a member with the cells: left, bottom, right and top.
fn room(title: &Title) -> [f64; 4] {
    let cells = title.cells(7);
    let number = |name: &str| cells.iter().find(|(cell, _)| *cell == name).unwrap().1.value.as_ref().and_then(Value::number).unwrap();
    let (x, y, along, across) = (number("PinX"), number("PinY"), number("LocPinX"), number("LocPinY"));
    assert_eq!((along * 2.0, across * 2.0), (number("Width"), number("Height")));
    let (dx, dy) = if number("Angle") == 0.0 { (along, across) } else { (across, along) };
    [x - dx, y - dy, x + dx, y + dy]
}

#[test]
fn the_cells_make_the_strip_along_each_side_of_the_part_and_name_its_inner_edge() {
    for (side, want, edge) in [
        (Side::Top, [0.0, 1.5, 6.0, 2.0], "Bottom"),
        (Side::Bottom, [0.0, 0.0, 6.0, 0.5], "Top"),
        (Side::Left, [0.0, 0.0, 0.5, 2.0], "Right"),
        (Side::Right, [5.5, 0.0, 6.0, 2.0], "Left"),
    ] {
        assert_eq!((room(&title(side)), title(side).edge()), (want, edge), "{side:?}");
    }
}

#[test]
fn a_place_is_the_titles_when_every_number_of_it_is() {
    for side in Side::AROUND {
        let cells = title(side).cells(1);
        let held = |name: &str| cells.iter().find(|(cell, _)| *cell == name).and_then(|(_, cell)| cell.value.as_ref()).and_then(Value::number);
        assert!(title(side).is_the_box_of(held), "{side:?}");
        assert!(title(side).is_the_box_of(|name| held(name).map(|n| n + 1.0e-9)), "{side:?}: rounded");
        for moved in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"] {
            assert!(!title(side).is_the_box_of(|name| held(name).map(|n| if name == moved { n + 0.01 } else { n })), "{side:?}: {moved}");
            assert!(!title(side).is_the_box_of(|name| held(name).filter(|_| name != moved)), "{side:?}: no {moved}");
        }
        assert!(!title(side).is_the_box_of(|name| if name == "FlipX" { Some(1.0) } else { held(name) }), "{side:?}: flipped");
    }
}
