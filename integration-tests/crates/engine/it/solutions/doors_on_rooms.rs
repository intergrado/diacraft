//! A door, a window, an opening and a wall fixture on the sides of a room: each straight side of a Room, an "L" Room and a "T" Room does what a wall does, by
//! the commands a person's program runs. Lengths are millimetres of the drawing unless a test says otherwise.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, RowKey, Section, SheetRef, Value as CellValue};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::Dir;

/// Millimetres a length may be out by, and radians an angle may.
const NEAR_MM: f64 = 1.0e-3;
const NEAR_ANGLE: f64 = 1.0e-6;

const ROOM: &str = "walls-shell-structure.room";
const L_ROOM: &str = "walls-shell-structure.l-room";
const T_ROOM: &str = "walls-shell-structure.t-room";
const DOOR: &str = "walls-shell-structure.door";

/// The middle of each side of a Room, as shares of its size, counterclockwise from the lower one.
const MIDDLES: [P; 4] = [(0.5, 0.025), (0.98, 0.5), (0.5, 0.975), (0.02, 0.5)];

/// What a door on each of those sides of a room that is not turned holds: its turn in degrees, and whether both its flips are on.
const HOLDS: [(f64, bool); 4] = [(180.0, true), (-90.0, true), (0.0, false), (90.0, false)];

/// A drawing at a scale of 1 to `scale`, and where its shapes are.
struct Plan {
    s: Session,
    scale: f64,
}

/// A shape's frame as its cells say it, in millimetres.
#[derive(Clone, Copy, Debug)]
struct Frame {
    pin: P,
    loc: P,
    size: P,
    angle: f64,
    flip: (bool, bool),
}

type P = (f64, f64);

impl Plan {
    fn new(scale: f64) -> Plan {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "metric"}));
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": scale, "drawing_unit": "mm"}));
        Plan { s, scale }
    }

    fn run(&mut self, command: &str, params: Value) -> Value {
        run(&mut self.s, command, params)
    }

    fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    /// Millimetres of the drawing as inches on paper, which the commands take.
    fn paper(&self, mm: f64) -> f64 {
        mm / 25.4 / self.scale
    }

    fn drop(&mut self, master: &str, at: P) -> u32 {
        let (x, y) = (self.paper(at.0), self.paper(at.1));
        let answer = self.run("shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
        u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id: {answer}"))).unwrap()
    }

    fn shift(&mut self, ids: &[u32], by: P) {
        let (dx, dy) = (self.paper(by.0), self.paper(by.1));
        self.run("shape.move", json!({"ids": ids, "dx": dx, "dy": dy, "page": 1}));
    }

    fn sheet(&self, id: u32) -> SheetRef {
        SheetRef::Shape(self.doc().find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")))
    }

    fn cell(&self, id: u32, addr: &CellAddr) -> f64 {
        let found = Resolver::new(self.doc()).resolve(&self.sheet(id), addr);
        found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref()).and_then(CellValue::number).unwrap_or(0.0)
    }

    fn number(&self, id: u32, name: &str) -> f64 {
        self.cell(id, &CellAddr::direct(name))
    }

    fn mm(&self, id: u32, name: &str) -> f64 {
        self.number(id, name) * 25.4
    }

    fn frame(&self, id: u32) -> Frame {
        Frame {
            pin: (self.mm(id, "PinX"), self.mm(id, "PinY")),
            loc: (self.mm(id, "LocPinX"), self.mm(id, "LocPinY")),
            size: (self.mm(id, "Width"), self.mm(id, "Height")),
            angle: self.number(id, "Angle"),
            flip: (self.number(id, "FlipX") != 0.0, self.number(id, "FlipY") != 0.0),
        }
    }

    /// The point of the page at the shares `at` of the room's width and height.
    fn at(&self, room: u32, at: P) -> P {
        let frame = self.frame(room);
        frame.up((at.0 * frame.size.0, at.1 * frame.size.1))
    }

    /// The formula of the shape's own cell, if it holds one.
    fn formula(&self, id: u32, name: &str) -> Option<String> {
        let at = self.doc().find_shape(Owner::Page(1), id)?;
        match &self.doc().shape(&at)?.sheet.cell(name)?.formula {
            FormulaSlot::Local(formula) => Some(formula.source.to_string()),
            _ => None,
        }
    }

    /// Whether the cells that place the shape name `room`.
    fn held(&self, id: u32, room: u32) -> bool {
        ["PinX", "PinY", "Angle"].iter().all(|cell| self.formula(id, cell).is_some_and(|text| text.contains(&format!("Sheet.{room}!"))))
    }

    /// The `Geometry` sections the shape itself holds.
    fn own_geometry(&self, id: u32) -> Vec<Section> {
        let at = self.doc().find_shape(Owner::Page(1), id).unwrap();
        self.doc().shape(&at).unwrap().sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| (**s).clone()).collect()
    }

    /// The lines the room draws, on the page: the stretches of each section that is shown and strokes, of the room's own and of its master's figure.
    fn drawn(&self, room: u32) -> Vec<(P, P)> {
        let (doc, sheet, frame) = (self.doc(), self.sheet(room), self.frame(room));
        let resolver = Resolver::new(doc);
        let mut out = Vec::new();
        for key in resolver.effective_sections(&sheet, "Geometry").unwrap() {
            let flag = |name: &str| self.cell(room, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
            if flag("NoShow") || flag("NoLine") {
                continue;
            }
            let mut pen: Option<P> = None;
            for row in resolver.effective_rows(&sheet, &key).unwrap() {
                let value = |name: &str| {
                    self.cell(room, &CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: diacraft_doc::CellName::new(name) })
                };
                let point = frame.up((value("X") * 25.4, value("Y") * 25.4));
                if row.row_type.as_deref() == Some("LineTo") {
                    out.push((pen.unwrap(), point));
                }
                pen = Some(point);
            }
        }
        out
    }

    /// What is wrong with the opening of `room` at `door`: a line of the room across it, or an edge of it where the room's band is not closed. `open_ends` are the edges (the door's low
    /// end and its high one) another opening stands at, where no line is wanted.
    fn fault_of_gap(&self, room: u32, door: u32, open_ends: [bool; 2]) -> Option<String> {
        let (lines, frame) = (self.drawn(room), self.frame(door));
        let local: Vec<(P, P)> = lines.iter().map(|(a, b)| (frame.down(*a), frame.down(*b))).collect();
        let (width, height) = frame.size;
        let step = |(a, b): &(P, P), n: u32| (a.0 + (b.0 - a.0) * f64::from(n) / 200.0, a.1 + (b.1 - a.1) * f64::from(n) / 200.0);
        for line in &local {
            let inside = |p: P| p.0 > 0.01 && p.0 < width - 0.01 && p.1 > -0.01 && p.1 < height + 0.01;
            if let Some(p) = (0..=200).map(|n| step(line, n)).find(|p| inside(*p)) {
                return Some(format!("a line of the room crosses the opening at {p:?} of its {width} by {height}: {line:?}"));
            }
        }
        for (end, open) in [0.0, width].into_iter().zip(open_ends) {
            let closed = local
                .iter()
                .any(|(a, b)| (a.0 - end).abs() < 0.01 && (b.0 - end).abs() < 0.01 && a.1.min(b.1) < 0.01 && a.1.max(b.1) > height - 0.01);
            if closed == open {
                return Some(format!(
                    "the band at the opening's edge {end} is {}",
                    if closed { "closed between two openings" } else { "not closed" }
                ));
            }
        }
        None
    }

    /// Three points of the shape's picture in the frame of `room`: what a move, a turn, a flip or a copy of the room does not change.
    fn picture_in(&self, room: u32, id: u32) -> [P; 3] {
        let (room, frame) = (self.frame(room), self.frame(id));
        [(0.0, 0.0), (frame.size.0, 0.0), (0.0, frame.size.1)].map(|p| room.down(frame.up(p)))
    }
}

impl Frame {
    fn up(&self, p: P) -> P {
        let (x, y) = (p.0 - self.loc.0, p.1 - self.loc.1);
        let (x, y) = (if self.flip.0 { -x } else { x }, if self.flip.1 { -y } else { y });
        let (sin, cos) = self.angle.sin_cos();
        (self.pin.0 + x * cos - y * sin, self.pin.1 + x * sin + y * cos)
    }

    fn down(&self, p: P) -> P {
        let (x, y) = (p.0 - self.pin.0, p.1 - self.pin.1);
        let (sin, cos) = self.angle.sin_cos();
        let (x, y) = (x * cos + y * sin, y * cos - x * sin);
        (if self.flip.0 { -x } else { x } + self.loc.0, if self.flip.1 { -y } else { y } + self.loc.1)
    }
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < NEAR_MM && (a.1 - b.1).abs() < NEAR_MM
}

/// A Room with its middle at (8000, 8000), a door on the middle of its lower side.
fn room_with_a_door() -> (Plan, u32, u32) {
    let mut plan = Plan::new(100.0);
    let room = plan.drop(ROOM, (8000.0, 8000.0));
    let door = plan.drop(DOOR, plan.at(room, MIDDLES[0]));
    (plan, room, door)
}

#[test]
fn a_door_let_go_on_any_side_of_a_turned_or_mirrored_room_turns_to_it_and_opens_it() {
    let mut wrong = Vec::new();
    for turn in [0.0, 30.0, 90.0] {
        for flips in [&[][..], &["horizontal"], &["vertical"], &["horizontal", "vertical"]] {
            let mut plan = Plan::new(100.0);
            let room = plan.drop(ROOM, (8000.0, 8000.0));
            plan.run("shape.rotate", json!({"ids": [room], "by": turn, "page": 1}));
            for axis in flips {
                plan.run("shape.flip", json!({"ids": [room], "axis": axis, "page": 1}));
            }
            for (side, middle) in MIDDLES.into_iter().enumerate() {
                let case = format!("side {side} of a room turned by {turn} and flipped {flips:?}");
                let door = plan.drop(DOOR, plan.at(room, middle));
                let (frame, wanted) = (plan.frame(door), plan.at(room, middle));
                if !plan.held(door, room) {
                    wrong.push(format!("{case}: the door is not held"));
                    continue;
                }
                let thickness = if side % 2 == 0 { 0.05 * 2500.0 } else { 0.04 * 3000.0 };
                if !near(frame.pin, wanted) || (frame.size.1 - thickness).abs() > NEAR_MM || (frame.size.0 - 900.0).abs() > NEAR_MM {
                    wrong.push(format!("{case}: at {:?} and not {wanted:?}, {:?} wide and thick", frame.pin, frame.size));
                }
                // The door's picture in the room: its width runs as on a level wall or on one that runs up, the other way in a mirrored room, and its leaf to the same side of both.
                let [low, high, _] = plan.picture_in(room, door);
                let mirrored = if flips.len() == 1 { -900.0 } else { 900.0 };
                let (way, leaf) = [((1.0, 0.0), (0.0, 1.0)), ((0.0, 1.0), (-1.0, 0.0))][side % 2];
                if !near((high.0 - low.0, high.1 - low.1), (way.0 * mirrored, way.1 * mirrored)) {
                    wrong.push(format!("{case}: the door's width runs from {low:?} to {high:?} in the room"));
                }
                let [from, to] = [0.0, 500.0].map(|y| plan.frame(room).down(frame.up((0.5 * frame.size.0, frame.size.1 + y))));
                if !near((to.0 - from.0, to.1 - from.1), (leaf.0 * 500.0, leaf.1 * 500.0)) {
                    wrong.push(format!("{case}: the leaf swings from {from:?} to {to:?} in the room"));
                }
                if let Some(fault) = plan.fault_of_gap(room, door, [false, false]) {
                    wrong.push(format!("{case}: {fault}"));
                }
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// Degrees from just over -180 up to 180.
fn degrees(plan: &Plan, id: u32) -> f64 {
    let turn = plan.number(id, "Angle").to_degrees().rem_euclid(360.0);
    if turn > 180.0 + 1.0e-6 { turn - 360.0 } else { turn }
}

/// A Room of 5 by 4 m with its middle at (8000, 8000), and a door on the middle of each of its sides.
fn wide_room_with_four_doors() -> (Plan, u32, [u32; 4]) {
    let mut plan = Plan::new(50.0);
    let room = plan.drop(ROOM, (8000.0, 8000.0));
    let (width, height) = (plan.paper(5000.0), plan.paper(4000.0));
    plan.run("shape.size", json!({"ids": [room], "width": width, "height": height, "page": 1}));
    let doors = MIDDLES.map(|middle| plan.drop(DOOR, plan.at(room, middle)));
    (plan, room, doors)
}

#[test]
fn a_door_on_each_wall_of_a_room_holds_the_turn_the_flips_and_the_thickness_of_that_wall() {
    let (mut plan, room, doors) = wide_room_with_four_doors();
    let thickness = [0.05 * 4000.0, 0.04 * 5000.0, 0.05 * 4000.0, 0.04 * 5000.0];
    for (n, door) in doors.into_iter().enumerate() {
        let frame = plan.frame(door);
        assert!(plan.held(door, room), "the door on side {n}");
        assert!((degrees(&plan, door) - HOLDS[n].0).abs() < 1.0e-6, "side {n} turns it by {} degrees", degrees(&plan, door));
        assert_eq!(frame.flip, (HOLDS[n].1, HOLDS[n].1), "the flips on side {n}");
        assert!((frame.size.1 - thickness[n]).abs() < NEAR_MM, "side {n}: {frame:?}");
    }
    // Moved and turned by a quarter turn, the room takes the four along, in one step each.
    let start = plan.doc().clone();
    plan.shift(&[room], (2000.0, 0.0));
    plan.run("shape.rotate", json!({"ids": [room], "angle": 90, "page": 1}));
    for (door, turned) in doors.into_iter().zip([-90.0, 0.0, 90.0, 180.0]) {
        assert!(plan.held(door, room) && (degrees(&plan, door) - turned).abs() < 1.0e-6, "{} and not {turned}", degrees(&plan, door));
    }
    plan.run("edit.undo", json!({}));
    plan.run("edit.undo", json!({}));
    assert_eq!(*plan.doc(), start);
}

/// How far from the middle of a wall of a room, inside it (more than 0) and outside, a door let go is taken.
#[test]
fn a_wall_of_a_room_takes_a_door_let_go_near_it_from_further_outside_than_inside() {
    for (off, taken) in [(100.0, true), (200.0, true), (300.0, true), (500.0, false), (-100.0, true), (-200.0, true), (-300.0, true), (-500.0, true)]
    {
        let (mut plan, room, doors) = wide_room_with_four_doors();
        plan.run("shape.delete", json!({"ids": doors, "page": 1}));
        let middle = plan.at(room, MIDDLES[0]);
        let door = plan.drop(DOOR, (middle.0, middle.1 + off));
        assert_eq!(plan.held(door, room), taken, "{off} mm from the middle of the lower wall");
        if !taken {
            assert!(near(plan.frame(door).pin, (middle.0, middle.1 + off)) && plan.number(door, "Angle") == 0.0, "left where it was let go");
        }
    }
}

/// Reverse In/Out Opening is the door's own: it stays with the door from side to side, onto a wall and off it.
#[test]
fn a_door_reversed_by_its_menu_or_by_a_flip_stays_reversed_on_every_side() {
    for by_menu in [true, false] {
        let (mut plan, room, door) = room_with_a_door();
        let flips = |plan: &Plan| plan.frame(door).flip;
        assert_eq!(flips(&plan), (true, true), "on the lower side");
        if by_menu {
            plan.run("shape.run_action", json!({"id": door, "page": 1, "row": "ReverseInOutOpening"}));
        } else {
            plan.run("shape.flip", json!({"ids": [door], "axis": "vertical", "page": 1}));
        }
        assert_eq!(flips(&plan), (true, false), "reversed on the lower side, by its menu {by_menu}");
        plan.shift(&[door], (200.0, 0.0));
        assert_eq!(flips(&plan), (true, false), "slid along the lower side");
        let up = 0.95 * 2500.0;
        plan.shift(&[door], (0.0, up));
        assert!(plan.held(door, room));
        assert_eq!(flips(&plan), (false, true), "on the upper side");
        plan.run("shape.run_action", json!({"id": door, "page": 1, "row": "ReverseInOutOpening"}));
        assert_eq!(flips(&plan), (false, false), "and back by its menu");
        // From the lower side onto a wall.
        plan.shift(&[door], (0.0, -up));
        assert_eq!(flips(&plan), (true, true));
        let wall = plan.drop("walls-shell-structure.wall", (8000.0, 3000.0));
        let to = plan.frame(wall).pin;
        let (x, y) = (plan.paper(to.0), plan.paper(to.1));
        plan.run("shape.place", json!({"ids": [door], "x": x, "y": y, "page": 1}));
        assert!(plan.formula(door, "PinX").is_some_and(|text| text.contains(&format!("Sheet.{wall}!"))));
        assert_eq!(flips(&plan), (false, false), "a wall turns no door over");
    }
}

#[test]
fn the_inner_sides_of_the_l_and_the_t_and_every_room_of_the_three_stencils_take_a_door() {
    let l_places = [(0.48, 0.72), (0.73, 0.475), (0.25, 0.025), (0.02, 0.5)];
    let t_places = [(0.35, 0.3), (0.65, 0.3), (0.165, 0.62), (0.5, 0.025), (0.5, 0.975)];
    let rooms: [(&str, &str, &[P]); 9] = [
        ("walls-shell-structure.room", "walls-shell-structure.door", &MIDDLES),
        ("walls-shell-structure.l-room", "walls-shell-structure.window", &l_places),
        ("walls-shell-structure.t-room", "walls-shell-structure.opening", &t_places),
        ("walls-doors-windows.room", "walls-doors-windows.door", &MIDDLES),
        ("walls-doors-windows.l-room", "walls-doors-windows.opening", &l_places),
        ("walls-doors-windows.t-room", "walls-doors-windows.window", &t_places),
        ("crime-scene-indoor.room", "crime-scene-indoor.door", &MIDDLES),
        ("crime-scene-indoor.l-shaped-room", "crime-scene-indoor.window", &l_places),
        ("crime-scene-indoor.t-shaped-room", "crime-scene-indoor.door", &t_places),
    ];
    let mut wrong = Vec::new();
    for (room_master, opening, places) in rooms {
        for (n, place) in places.iter().enumerate() {
            let mut plan = Plan::new(100.0);
            let room = plan.drop(room_master, (8000.0, 8000.0));
            let door = plan.drop(opening, plan.at(room, *place));
            // Of a size that fits on each side.
            let width = plan.paper(600.0);
            plan.run("shape.size", json!({"ids": [door], "width": width, "page": 1}));
            let fault = if plan.held(door, room) { plan.fault_of_gap(room, door, [false, false]) } else { Some("not held".to_owned()) };
            wrong.extend(fault.map(|fault| format!("{opening} at place {n} of {room_master}: {fault}")));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_door_slides_along_its_side_goes_to_another_lets_go_off_the_room_and_is_taken_again() {
    let mut plan = Plan::new(100.0);
    let room = plan.drop(ROOM, (8000.0, 8000.0));
    let bare = plan.own_geometry(room);
    let door = plan.drop(DOOR, plan.at(room, MIDDLES[0]));
    let was = plan.frame(door).pin;
    plan.shift(&[door], (400.0, 30.0));
    assert!(plan.held(door, room), "slid along the side");
    assert!(near(plan.frame(door).pin, (was.0 + 400.0, was.1)), "{:?} from {was:?}", plan.frame(door).pin);
    assert_eq!(plan.fault_of_gap(room, door, [false, false]), None, "the gap goes along");
    // To the side on the right, by a placement.
    let to = plan.at(room, MIDDLES[1]);
    let (x, y) = (plan.paper(to.0), plan.paper(to.1));
    plan.run("shape.place", json!({"ids": [door], "x": x, "y": y, "page": 1}));
    assert!(plan.held(door, room), "taken by the next side");
    assert!((plan.number(door, "Angle") + std::f64::consts::FRAC_PI_2).abs() < NEAR_ANGLE, "turned to it: {}", plan.number(door, "Angle"));
    assert_eq!(plan.fault_of_gap(room, door, [false, false]), None);
    // Off the room: the door keeps what it is, and the room draws its master's figure and holds what it held before.
    let kept = plan.frame(door);
    plan.shift(&[door], (2000.0, 0.0));
    assert!(!plan.held(door, room), "let go: {:?}", plan.formula(door, "PinX"));
    assert!((plan.frame(door).angle - kept.angle).abs() < NEAR_ANGLE && (plan.frame(door).size.1 - kept.size.1).abs() < NEAR_MM);
    assert_eq!(plan.own_geometry(room), bare, "the room holds no drawing of its own");
    plan.shift(&[door], (-2000.0, 0.0));
    assert!(plan.held(door, room), "taken again");
    assert_eq!(plan.fault_of_gap(room, door, [false, false]), None);
}

/// Whichever command takes the room, with its door or without, the picture of the two is the same picture moved, turned or mirrored, and one undo takes it back.
#[test]
fn a_room_moved_turned_mirrored_or_copied_takes_its_door_and_its_switch_along() {
    let edits = [
        ("shape.move", json!({"dx": 0.5, "dy": 0.25})),
        ("shape.rotate", json!({"by": 30})),
        ("shape.flip", json!({"axis": "horizontal"})),
        ("shape.flip", json!({"axis": "vertical"})),
        ("shape.duplicate", json!({})),
        ("shape.group", json!({})),
    ];
    let mut wrong = Vec::new();
    for (command, params) in edits {
        for alone in [false, true] {
            if alone && matches!(command, "shape.duplicate" | "shape.group") {
                continue;
            }
            let (mut plan, mut room, mut door) = room_with_a_door();
            let mut switch = plan.drop("electrical-telecom.switches", plan.at(room, (0.7, 0.97)));
            let mut second = plan.drop(DOOR, plan.at(room, MIDDLES[1]));
            assert!(plan.held(switch, room) && plan.held(second, room), "the room holds the switch and the second door");
            let start = plan.doc().clone();
            let was = [door, switch, second].map(|id| plan.picture_in(room, id));
            let mut params = params.clone();
            params["ids"] = if alone { json!([room]) } else { json!([room, door, switch, second]) };
            params["page"] = json!(1);
            let answer = plan.run(command, params);
            let mut steps = 1;
            if command == "shape.duplicate" {
                [room, door, switch, second] = serde_json::from_value(answer["ids"].clone()).unwrap();
            } else if command == "shape.group" {
                plan.run("shape.rotate", json!({"ids": [answer["id"]], "by": 40, "page": 1}));
                plan.run("shape.flip", json!({"ids": [answer["id"]], "axis": "horizontal", "page": 1}));
                plan.run("shape.ungroup", json!({"ids": [answer["id"]], "page": 1}));
                steps = 4;
            }
            let case = format!("{command} of {}", if alone { "the room alone" } else { "the room and what it holds" });
            for (id, was, what) in [(door, was[0], "the door"), (switch, was[1], "the switch"), (second, was[2], "the second door")] {
                let now = plan.picture_in(room, id);
                if !plan.held(id, room) || !was.iter().zip(&now).all(|(a, b)| near(*a, *b)) {
                    wrong.push(format!("{case}: {what} is at {now:?} of the room and was at {was:?}, held {}", plan.held(id, room)));
                }
            }
            wrong.extend(plan.fault_of_gap(room, door, [false, false]).map(|fault| format!("{case}: {fault}")));
            for _ in 0..steps {
                plan.run("edit.undo", json!({}));
            }
            assert_eq!(*plan.doc(), start, "{case} is taken back whole");
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// The items of a door's menu turn it over after its room was mirrored too.
#[test]
fn a_door_of_a_mirrored_room_is_still_reversed_by_its_menu() {
    let (mut plan, room, door) = room_with_a_door();
    plan.run("shape.flip", json!({"ids": [room], "axis": "horizontal", "page": 1}));
    assert_eq!(plan.frame(door).flip, (false, true), "mirrored with the room");
    plan.run("shape.run_action", json!({"id": door, "page": 1, "row": "ReverseLeftRightOpening"}));
    assert_eq!(plan.frame(door).flip, (true, true), "reversed by the item");
}

/// How far the middle of the door on side `side` is from the outside corner its wall begins at, along the wall: the walls run clockwise, so the lower one begins at its right end.
fn from_the_begin(plan: &Plan, room: u32, door: u32, side: usize) -> f64 {
    let (size, middle) = (plan.frame(room).size, plan.frame(room).down(plan.frame(door).pin));
    [size.0 - middle.0, size.1 - middle.1, middle.0, middle.1][side]
}

/// A room made wider by its right side and then higher by its upper one: each door keeps its distance from the begin of its wall, in one step each.
#[test]
fn a_door_keeps_its_distance_from_the_begin_of_its_wall_when_the_room_is_resized() {
    let (mut plan, room, doors) = wide_room_with_four_doors();
    let (left, low) = plan.at(room, (0.0, 0.0));
    let start = plan.doc().clone();
    let resized = |plan: &mut Plan, width: f64, height: f64| {
        let was = doors.map(|door| plan.frame(door).pin);
        let (x, y, width, height) = (plan.paper(left), plan.paper(low), plan.paper(width), plan.paper(height));
        plan.run("shape.resize", json!({"id": room, "x": x, "y": y, "width": width, "height": height, "page": 1}));
        let now = doors.map(|door| plan.frame(door).pin);
        [0, 1, 2, 3].map(|n| (now[n].0 - was[n].0, now[n].1 - was[n].1))
    };
    let by = resized(&mut plan, 5900.0, 4000.0);
    // The walls on the right and the left are 4% of the width thick, and a door is in the middle of its wall.
    let wider = [(900.0, 0.0), (0.98 * 900.0, 0.0), (0.0, 0.0), (0.02 * 900.0, 0.0)];
    assert!(by.iter().zip(wider).all(|(a, b)| near(*a, b)), "wider by 900: {by:?} and not {wider:?}");
    let by = resized(&mut plan, 5900.0, 4900.0);
    let higher = [(0.0, 0.025 * 900.0), (0.0, 900.0), (0.0, 0.975 * 900.0), (0.0, 0.0)];
    assert!(by.iter().zip(higher).all(|(a, b)| near(*a, b)), "higher by 900: {by:?} and not {higher:?}");
    for (n, door) in doors.into_iter().enumerate() {
        assert!(plan.held(door, room), "side {n}");
        let thickness = if n % 2 == 0 { 0.05 * 4900.0 } else { 0.04 * 5900.0 };
        assert!((plan.frame(door).size.1 - thickness).abs() < NEAR_MM, "side {n}: as thick as the wall is");
        assert_eq!(plan.fault_of_gap(room, door, [false, false]), None, "side {n}");
    }
    plan.run("edit.undo", json!({}));
    plan.run("edit.undo", json!({}));
    assert_eq!(*plan.doc(), start);
}

/// A room too short for the distance keeps the door at the end of the side, and gives it its distance again when it is as long as it was.
#[test]
fn a_door_stays_on_the_side_of_a_room_made_smaller() {
    for (side, middle) in MIDDLES.into_iter().enumerate() {
        let mut plan = Plan::new(100.0);
        let room = plan.drop(ROOM, (8000.0, 8000.0));
        let door = plan.drop(DOOR, plan.at(room, middle));
        let was = from_the_begin(&plan, room, door, side);
        let size = |plan: &mut Plan, width: f64, height: f64| {
            let (width, height) = (plan.paper(width), plan.paper(height));
            plan.run("shape.size", json!({"ids": [room], "width": width, "height": height, "page": 1}));
        };
        size(&mut plan, 1500.0, 1400.0);
        let last = if side % 2 == 0 { 0.96 * 1500.0 } else { 0.95 * 1400.0 } - 450.0;
        let now = from_the_begin(&plan, room, door, side);
        assert!((now - was.min(last)).abs() < NEAR_MM, "side {side}: {now} from the begin, and the last place is {last}");
        assert_eq!(plan.fault_of_gap(room, door, [false, false]), None, "side {side} of the small room");
        size(&mut plan, 3000.0, 2500.0);
        assert!((from_the_begin(&plan, room, door, side) - was).abs() < NEAR_MM, "side {side} as it was");
    }
}

/// Reposition Wall moves the wall the handle belongs to and the door in it, in one step, and what sits in the wall beside it at the inner corner stays.
#[test]
fn a_door_goes_with_the_wall_a_handle_repositions() {
    let mut plan = Plan::new(100.0);
    let room = plan.drop(L_ROOM, (8000.0, 8000.0));
    let upright = plan.drop(DOOR, plan.at(room, (0.48, 0.73)));
    let level = plan.drop(DOOR, plan.at(room, (0.74, 0.475)));
    assert!(plan.held(upright, room) && plan.held(level, room));
    assert_eq!(
        ((degrees(&plan, upright), plan.frame(upright).flip), (degrees(&plan, level), plan.frame(level).flip)),
        ((-90.0, (true, true)), (0.0, (false, false)))
    );
    let start = plan.doc().clone();
    let was = [upright, level].map(|door| plan.frame(door).pin);
    let by = plan.paper(-300.0);
    let answer = plan.run("shape.move_control", json!({"id": room, "row": "Row_2", "dx": by, "dy": 0.0, "page": 1}));
    assert_eq!(answer["law"], L_ROOM, "{answer}");
    let now = [upright, level].map(|door| plan.frame(door).pin);
    assert!(near(now[0], (was[0].0 - 300.0, was[0].1)), "the upright wall's door is at {:?} and was at {:?}", now[0], was[0]);
    assert!(near(now[1], was[1]), "the level wall's door is at {:?} and was at {:?}", now[1], was[1]);
    for door in [upright, level] {
        assert!(plan.held(door, room));
        assert_eq!(plan.fault_of_gap(room, door, [false, false]), None);
    }
    plan.run("edit.undo", json!({}));
    assert_eq!(*plan.doc(), start, "one step");
}

#[test]
fn the_door_at_the_foot_of_a_t_keeps_its_distance_from_the_begin_of_its_wall_when_a_handle_shortens_it() {
    let mut plan = Plan::new(50.0);
    let room = plan.drop(T_ROOM, (8000.0, 8000.0));
    let (width, height) = (plan.paper(5000.0), plan.paper(4000.0));
    plan.run("shape.size", json!({"ids": [room], "width": width, "height": height, "page": 1}));
    let door = plan.drop(DOOR, plan.at(room, (0.5, 0.025)));
    assert_eq!((degrees(&plan, door), plan.frame(door).flip), (180.0, (true, true)));
    let was = plan.frame(door).pin;
    let by = plan.paper(-25.0);
    plan.run("shape.move_control", json!({"id": room, "row": "Row_1", "dx": by, "dy": 0.0, "page": 1}));
    assert!(near(plan.frame(door).pin, (was.0 - 25.0, was.1)), "{:?} was {was:?}", plan.frame(door).pin);
    assert_eq!(plan.fault_of_gap(room, door, [false, false]), None);
}

#[test]
fn a_door_whose_room_is_deleted_stays_where_it_is_and_is_held_by_nothing() {
    let (mut plan, room, door) = room_with_a_door();
    let was = plan.frame(door);
    plan.run("shape.delete", json!({"ids": [room], "page": 1}));
    let now = plan.frame(door);
    assert!(near(now.pin, was.pin) && near(now.size, was.size) && (now.angle - was.angle).abs() < NEAR_ANGLE, "{now:?} was {was:?}");
    for cell in ["PinX", "PinY", "Angle", "Height"] {
        assert_eq!(plan.formula(door, cell).filter(|text| text.contains("Sheet.")), None, "{cell} names the room that went");
    }
    assert_eq!(now.flip, was.flip);
    plan.run("edit.undo", json!({}));
    assert!(plan.held(door, room), "and an undo brings the room and its hold back");
}

#[test]
fn two_doors_side_by_side_leave_one_gap() {
    let (mut plan, room, first) = room_with_a_door();
    let pin = plan.frame(first).pin;
    plan.shift(&[first], (-450.0, 0.0));
    let second = plan.drop(DOOR, (pin.0 + 450.0, pin.1));
    assert!(plan.held(first, room) && plan.held(second, room));
    assert_eq!(plan.fault_of_gap(room, first, [false, true]), None, "the first door");
    assert_eq!(plan.fault_of_gap(room, second, [true, false]), None, "the second door");
}

#[test]
fn a_door_let_go_over_a_corner_is_put_beside_it() {
    for (corner, inner) in [((0.01, 0.02), (0.04, 0.05)), ((0.99, 0.02), (0.96, 0.05)), ((0.99, 0.98), (0.96, 0.95)), ((0.01, 0.98), (0.04, 0.95))] {
        let mut plan = Plan::new(100.0);
        let room = plan.drop(ROOM, (8000.0, 8000.0));
        let door = plan.drop(DOOR, plan.at(room, corner));
        assert!(plan.held(door, room), "over the corner {corner:?}");
        let (room_frame, frame) = (plan.frame(room), plan.frame(door));
        let ends = [(0.0, 0.0), (frame.size.0, 0.0)].map(|p| room_frame.down(frame.up(p)));
        // One end stands at the inside corner, and none is past it.
        let (low, high) = ((0.04 * 3000.0, 0.05 * 2500.0), (0.96 * 3000.0, 0.95 * 2500.0));
        let runs_across = (ends[0].0 - ends[1].0).abs() > 1.0;
        let on = |p: P| if runs_across { (p.0, low.0, high.0, inner.0 * 3000.0) } else { (p.1, low.1, high.1, inner.1 * 2500.0) };
        assert!(ends.iter().all(|p| on(*p).0 > on(*p).1 - NEAR_MM && on(*p).0 < on(*p).2 + NEAR_MM), "{corner:?}: {ends:?}");
        assert!(ends.iter().any(|p| (on(*p).0 - on(*p).3).abs() < NEAR_MM), "{corner:?}: beside the corner, {ends:?}");
        assert_eq!(plan.fault_of_gap(room, door, [false, false]), None, "{corner:?}");
    }
}

#[test]
fn a_room_takes_a_door_on_a_page_at_one_to_fifty_and_on_one_at_one_to_one() {
    for scale in [50.0, 1.0] {
        let mut plan = Plan::new(scale);
        let room = plan.drop(ROOM, (80.0 * scale, 80.0 * scale));
        let door = plan.drop(DOOR, plan.at(room, MIDDLES[1]));
        assert!(plan.held(door, room), "at 1:{scale}");
        let thickness = 0.04 * plan.frame(room).size.0;
        assert!((plan.frame(door).size.1 - thickness).abs() < NEAR_MM, "at 1:{scale}");
        assert_eq!(plan.fault_of_gap(room, door, [false, false]), None, "at 1:{scale}");
    }
}

#[test]
fn a_door_dropped_on_a_room_of_the_floor_plan_template_sits_in_it() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "floor_plan", "units": "metric"}));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    assert_eq!(page, 1);
    let mut plan = Plan { s, scale: 50.0 };
    let room = plan.drop(ROOM, (8000.0, 8000.0));
    let door = plan.drop(DOOR, plan.at(room, MIDDLES[3]));
    assert!(near(plan.frame(room).size, (3000.0, 2500.0)), "the room at the template's scale: {:?}", plan.frame(room).size);
    assert!(plan.held(door, room));
    assert_eq!(plan.fault_of_gap(room, door, [false, false]), None);
}

#[test]
fn a_room_with_a_door_is_saved_and_read_back_and_the_door_still_follows_it() {
    let dir = Dir::new();
    for format in ["diacraft", "vsdx", "odg"] {
        let mut plan = Plan::new(100.0);
        let room = plan.drop(L_ROOM, (8000.0, 8000.0));
        plan.run("shape.rotate", json!({"ids": [room], "by": 30, "page": 1}));
        let door = plan.drop(DOOR, plan.at(room, (0.73, 0.475)));
        let was = (plan.frame(room), plan.frame(door), plan.picture_in(room, door));
        let path = dir.path(&format!("room.{format}"));
        plan.run("file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let mut back = Plan { s, scale: 100.0 };
        let named = |plan: &Plan, id: u32| plan.doc().find_shape(Owner::Page(1), id).is_some();
        assert!(named(&back, room) && named(&back, door), "{format}: the shapes keep their numbers");
        assert!(near(back.frame(door).pin, was.1.pin) && near(back.frame(room).pin, was.0.pin), "{format}: {:?}", back.frame(door));
        assert_eq!(back.fault_of_gap(room, door, [false, false]), None, "{format}: the gap is there");
        back.shift(&[room], (700.0, -300.0));
        let now = back.picture_in(room, door);
        assert!(was.2.iter().zip(&now).all(|(a, b)| near(*a, *b)), "{format}: the door follows the room: {now:?} was {:?}", was.2);
        assert_eq!(back.fault_of_gap(room, door, [false, false]), None, "{format}: and its gap");
    }
}

/// A wall fixture sits against the side it was let go on, its back to it, inside the room and outside.
#[test]
fn a_switch_let_go_by_a_side_of_a_room_sits_against_it_inside_or_outside() {
    for (place, inside) in [((0.5, 0.07), true), ((0.5, -0.02), false), ((0.94, 0.5), true), ((1.02, 0.5), false)] {
        let mut plan = Plan::new(100.0);
        let room = plan.drop(ROOM, (8000.0, 8000.0));
        let switch = plan.drop("electrical-telecom.switches", plan.at(room, place));
        assert!(plan.held(switch, room), "by {place:?}");
        let (room_frame, frame) = (plan.frame(room), plan.frame(switch));
        let [back, front] = [0.0, frame.size.1].map(|y| room_frame.down(frame.up((0.5 * frame.size.0, y))));
        let line = match (place.0 == 0.5, inside) {
            (true, true) => (back.0, 0.05 * 2500.0),
            (true, false) => (back.0, 0.0),
            (false, true) => (0.96 * 3000.0, back.1),
            (false, false) => (3000.0, back.1),
        };
        assert!(near(back, line), "by {place:?}: its back is at {back:?} and not on the line at {line:?}");
        let middle = (1500.0, 1250.0);
        let far = |p: P| (p.0 - middle.0).hypot(p.1 - middle.1);
        assert_eq!(far(front) < far(back), inside, "by {place:?}: it faces the way it was let go");
        assert_eq!(
            plan.own_geometry(room).len(),
            plan.own_geometry(room).iter().filter(|s| s.ix.is_some_and(|ix| ix < 2)).count(),
            "a fixture opens nothing"
        );
    }
}

/// Two rooms side by side whose walls lie on each other: the door is the room's of the lower number, and it opens both.
#[test]
fn a_door_on_the_wall_two_rooms_share_is_held_by_the_lower_one_and_opens_both() {
    let mut plan = Plan::new(100.0);
    let left = plan.drop(ROOM, (8000.0, 8000.0));
    let right = plan.drop(ROOM, (8000.0 + 0.96 * 3000.0, 8000.0));
    // The lower number and not the lower place in the drawing order.
    plan.run("shape.order", json!({"ids": [left], "to": "front", "page": 1}));
    let door = plan.drop(DOOR, plan.at(left, MIDDLES[1]));
    assert!(plan.held(door, left) && !plan.held(door, right), "{:?}", plan.formula(door, "PinX"));
    assert_eq!(plan.fault_of_gap(left, door, [false, false]), None);
    assert_eq!(plan.fault_of_gap(right, door, [false, false]), None);
}

/// Auto Size takes the inside of the room round the space.
#[test]
fn a_space_in_a_room_takes_its_inside_by_auto_size() {
    let mut plan = Plan::new(100.0);
    plan.drop(ROOM, (8000.0, 8000.0));
    let space = plan.drop("walls-shell-structure.space", (8100.0, 8050.0));
    let answer = plan.run("shape.run_action", json!({"id": space, "page": 1, "row": "AutoSize"}));
    assert_eq!(answer["changed"], true, "{answer}");
    let frame = plan.frame(space);
    assert!(near(frame.size, (0.92 * 3000.0, 0.9 * 2500.0)), "{:?}", frame.size);
    assert!(near(frame.pin, (8000.0, 8000.0)), "{:?}", frame.pin);
}

/// A room whose corners were moved out of square holds what it held and takes nothing more, and nothing of it is written over.
#[test]
fn a_room_whose_corner_was_moved_out_of_square_takes_no_door() {
    let mut plan = Plan::new(100.0);
    let room = plan.drop(T_ROOM, (8000.0, 8000.0));
    plan.run("sheet.set_cell", json!({"id": room, "cell": "Geometry1.X2", "formula": "Width*0.4", "page": 1}));
    let was = plan.own_geometry(room);
    let door = plan.drop(DOOR, plan.at(room, (0.5, 0.025)));
    assert!(!plan.held(door, room));
    assert_eq!(plan.own_geometry(room), was);
    let x = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X");
    assert!((plan.cell(room, &x) * 25.4 - 1200.0).abs() < NEAR_MM);
}

/// A room somebody added a figure to keeps it, with a door on its side and after the door went.
#[test]
fn a_figure_added_to_a_room_is_not_written_over() {
    let mut plan = Plan::new(100.0);
    let room = plan.drop(ROOM, (8000.0, 8000.0));
    let at = plan.doc().find_shape(Owner::Page(1), room).unwrap();
    plan.s
        .edit("test: a figure of somebody's own", |doc| {
            let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let shape = std::sync::Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
            std::sync::Arc::make_mut(&mut shape.sheet).push_section(std::sync::Arc::new(Section::new("Geometry", Some(2))));
            Ok(())
        })
        .unwrap();
    let was = plan.own_geometry(room);
    let door = plan.drop(DOOR, plan.at(room, MIDDLES[0]));
    assert!(plan.held(door, room));
    assert_eq!(plan.own_geometry(room), was, "with a door");
    plan.shift(&[door], (0.0, -3000.0));
    assert_eq!(plan.own_geometry(room), was, "with no door");
}
