use diacraft_doc::{Owner, SheetRef};
use serde_json::{Value, json};

use super::Seats;
use crate::Session;
use crate::draw::Reader;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn dropped(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A metric page at 1:100 with a wall that runs up at 60 degrees from (1, 1) and a Room, turned by 30 degrees and mirrored, at (6, 4): paper inches.
fn page() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    let wall = dropped(&mut s, "walls-shell-structure.wall", (2.0, 2.0));
    let (x, y) = (1.0 + 60.0_f64.to_radians().cos(), 1.0 + 60.0_f64.to_radians().sin());
    run(&mut s, "shape.set_end", json!({"id": wall, "end": "begin", "x": 1.0, "y": 1.0}));
    run(&mut s, "shape.set_end", json!({"id": wall, "end": "end", "x": x, "y": y}));
    let room = dropped(&mut s, "walls-shell-structure.room", (6.0, 4.0));
    run(&mut s, "shape.rotate", json!({"ids": [room], "by": 30, "page": 1}));
    run(&mut s, "shape.flip", json!({"ids": [room], "axis": "horizontal", "page": 1}));
    s
}

/// Where the window says a master would sit is where its drop puts it, over a wall and over each side of a room, for a door and for a switch on either side.
#[test]
fn a_seat_is_where_the_drop_puts_the_shape() {
    let mut s = page();
    let room = Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(s.document().unwrap().find_shape(Owner::Page(1), 2).unwrap()));
    let on_room = |x: f64, y: f64| {
        let p = room.up((x * 3000.0 / 25.4, y * 2500.0 / 25.4));
        (p.0 / 100.0, p.1 / 100.0)
    };
    let places = [
        (1.25, 1.43),
        (1.27, 1.44),
        on_room(0.5, 0.02),
        on_room(0.97, 0.6),
        on_room(0.4, 0.97),
        on_room(0.03, 0.5),
        on_room(0.4, 0.07),
        on_room(0.4, -0.02),
    ];
    for master in ["walls-shell-structure.door", "electrical-telecom.switches"] {
        for place in places {
            let doc = s.document().unwrap();
            let seats = Seats::of(doc, 1, master).expect("a page with a wall and a room");
            let id = dropped(&mut s, master, place);
            let doc = s.document().unwrap();
            let reader = Reader::new(doc);
            let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
            let (pose, width, height) = (reader.pose(&sheet), reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
            assert!(
                doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.cell("PinX").unwrap().formula.text().is_some(),
                "{master} at {place:?} is held"
            );
            let seat = seats.at(place, (width / 100.0, height / 100.0)).unwrap_or_else(|| panic!("{master} at {place:?} has no seat"));
            let near = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
            assert!(
                near(seat.centre.0 * 100.0, pose.pin.0) && near(seat.centre.1 * 100.0, pose.pin.1),
                "{master} at {place:?}: {seat:?} and {pose:?}"
            );
            assert!(near(seat.height * 100.0, height), "{master} at {place:?}: {seat:?} and {height}");
            // Both flips are half a turn of the picture.
            let shown = pose.angle + if pose.flip_x && pose.flip_y { std::f64::consts::PI } else { 0.0 };
            let off = (seat.angle - shown).rem_euclid(std::f64::consts::TAU);
            assert!(near(off, 0.0) || near(off, std::f64::consts::TAU), "{master} at {place:?}: {seat:?} and {pose:?}");
            run(&mut s, "edit.undo", json!({}));
        }
    }
}

#[test]
fn no_seat_is_given_off_the_walls_nor_for_a_master_that_sits_in_none() {
    let s = page();
    let doc = s.document().unwrap();
    assert!(Seats::of(doc, 1, "walls-shell-structure.door").unwrap().at((9.0, 7.0), (0.35, 0.06)).is_none(), "over no wall");
    assert!(Seats::of(doc, 1, "walls-shell-structure.door").unwrap().at((f64::NAN, 7.0), (0.35, 0.06)).is_none(), "no place");
    assert!(Seats::of(doc, 1, "rectangle").is_none() && Seats::of(doc, 1, "walls-shell-structure.wall").is_none());
    let mut bare = Session::new();
    run(&mut bare, "file.new", json!({"units": "metric"}));
    assert!(Seats::of(bare.document().unwrap(), 1, "walls-shell-structure.door").is_none(), "a page with no wall");
}
