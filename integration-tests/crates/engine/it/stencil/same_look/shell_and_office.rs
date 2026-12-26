//! What the office and building shell shapes that drew like a neighbor show now, each in the state it drops in, and the items and handles that turn or change their drawing.
//!
//! Places are shares of the box from its lower left corner. A door's leaf and a sill reach past the box; their heights are written as a share of the width turned into one of the height.

use diacraft_doc::{Resolver, ShapeRef};
use diacraft_engine::Session;
use diacraft_geom::kurbo::{Affine, BezPath, ParamCurveNearest, PathEl, PathSeg, Point, Rect, Shape as _};
use serde_json::{Value, json};

use super::drop_sizes::{self, Page};
use super::made_by_drop;
use super::reader::Reader;

/// How far a place may lie from where it is said to be, as a share of the box.
const TOLERANCE: f64 = 0.01;

/// A dropped master: the drawing, and what its drop made.
pub(super) struct Dropped {
    pub(super) session: Session,
    pub(super) shapes: Vec<ShapeRef>,
    pub(super) name: String,
}

impl Dropped {
    pub(super) fn new(stencil: &str, master: &str) -> Dropped {
        let id = format!("{stencil}.{master}");
        let mut session = drop_sizes::blank(Page::Metric);
        let shapes = made_by_drop(&mut session, stencil, &id).unwrap_or_else(|why| panic!("{id}: {why}"));
        Dropped { session, shapes, name: id }
    }

    /// The `ID` of the master's own shape.
    fn id(&self) -> u32 {
        let doc = self.session.document().unwrap();
        Resolver::new(doc).shape(&self.shapes[0]).unwrap().id
    }

    pub(super) fn run(&mut self, command: &str, mut params: Value) -> Value {
        params["id"] = json!(self.id());
        self.session.execute(command, &params).unwrap_or_else(|why| panic!("{}: {command}: {why}", self.name))
    }

    /// Whether the cell `name` is held by `GUARD`.
    pub(super) fn holds(&self, name: &str) -> bool {
        let doc = self.session.document().unwrap();
        let sheet = diacraft_doc::SheetRef::Shape(self.shapes[0].clone());
        let found = Resolver::new(doc).resolve(&sheet, &diacraft_doc::CellAddr::direct(name));
        found.and_then(|found| found.value.cell.and_then(|cell| cell.formula.text().map(|text| text.starts_with("GUARD(")))).unwrap_or(false)
    }

    pub(super) fn cell(&self, name: &str) -> f64 {
        let doc = self.session.document().unwrap();
        let reader = Reader::new(doc, &self.shapes);
        reader.number(&diacraft_doc::SheetRef::Shape(self.shapes[0].clone()), &diacraft_doc::CellAddr::direct(name))
    }

    /// The width of the box as a multiple of its height.
    fn aspect(&self) -> f64 {
        self.cell("Width") / self.cell("Height")
    }

    /// Every section that draws a line, as a path of shares of the box.
    pub(super) fn lines(&self) -> Vec<BezPath> {
        let doc = self.session.document().unwrap();
        let drawing = Reader::new(doc, &self.shapes).drawing();
        drawing.strokes().iter().filter(|stroke| stroke.line).map(|stroke| BezPath::from_vec(stroke.path.clone())).collect()
    }

    /// Every point of every section, ends and controls, on the page.
    pub(super) fn on_page(&self) -> Vec<Point> {
        let doc = self.session.document().unwrap();
        let reader = Reader::new(doc, &self.shapes);
        let to_page = reader.shapes[0].to_page * Affine::scale_non_uniform(self.cell("Width"), self.cell("Height"));
        let drawing = reader.drawing();
        let points = drawing.strokes().iter().flat_map(|stroke| &stroke.path).flat_map(|element| match *element {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => vec![p],
            PathEl::QuadTo(a, p) => vec![a, p],
            PathEl::CurveTo(a, b, p) => vec![a, b, p],
            PathEl::ClosePath => Vec::new(),
        });
        points.map(|p| to_page * p).collect()
    }

    /// Whether a drawn line runs through `at`.
    pub(super) fn passes(&self, at: (f64, f64)) -> bool {
        let at = Point::new(at.0, at.1);
        self.lines().iter().flat_map(|path| path.segments()).any(|segment| segment.nearest(at, 1e-9).distance_sq <= TOLERANCE * TOLERANCE)
    }

    /// Whether one straight run goes from `a` to `b`, either way round.
    pub(super) fn has_line(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        let near = |p: Point, (x, y): (f64, f64)| (p.x - x).abs() <= TOLERANCE && (p.y - y).abs() <= TOLERANCE;
        self.lines().iter().flat_map(|path| path.segments()).any(|segment| match segment {
            PathSeg::Line(line) => (near(line.p0, a) && near(line.p1, b)) || (near(line.p0, b) && near(line.p1, a)),
            _ => false,
        })
    }

    /// Whether one run of a section, from a move to the next, fills exactly the box from (`x0`, `y0`) to (`x1`, `y1`).
    pub(super) fn has_box(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
        let wanted = Rect::new(x0, y0, x1, y1);
        let near = |r: Rect| [r.x0 - wanted.x0, r.y0 - wanted.y0, r.x1 - wanted.x1, r.y1 - wanted.y1].iter().all(|d| d.abs() <= TOLERANCE);
        self.lines().iter().flat_map(runs).any(|run| near(run.bounding_box()))
    }

    pub(super) fn line(&self, a: (f64, f64), b: (f64, f64)) {
        assert!(self.has_line(a, b), "{}: no line from {a:?} to {b:?}", self.name);
    }

    pub(super) fn through(&self, at: (f64, f64)) {
        assert!(self.passes(at), "{}: no line runs through {at:?}", self.name);
    }

    pub(super) fn clear(&self, at: (f64, f64)) {
        assert!(!self.passes(at), "{}: a line runs through {at:?}", self.name);
    }

    pub(super) fn block(&self, x0: f64, y0: f64, x1: f64, y1: f64) {
        assert!(self.has_box(x0, y0, x1, y1), "{}: no outline from ({x0}, {y0}) to ({x1}, {y1})", self.name);
    }
}

/// The runs of a path, each from its move.
pub(super) fn runs(path: &BezPath) -> Vec<BezPath> {
    let mut found: Vec<Vec<PathEl>> = Vec::new();
    for element in path.elements() {
        match (element, found.last_mut()) {
            (PathEl::MoveTo(_), _) | (_, None) => found.push(vec![*element]),
            (_, Some(run)) => run.push(*element),
        }
    }
    found.into_iter().map(BezPath::from_vec).collect()
}

/// Asserts that `after` is `before` mirrored about the line `x = pin` (or `y = pin`).
pub(super) fn assert_mirrored(before: &[Point], after: &[Point], pin: f64, across_x: bool, name: &str) {
    assert_eq!(before.len(), after.len(), "{name}");
    for (b, a) in before.iter().zip(after) {
        let want = if across_x { Point::new(2.0 * pin - b.x, b.y) } else { Point::new(b.x, 2.0 * pin - b.y) };
        assert!(want.distance(*a) < 1e-6, "{name}: {b:?} went to {a:?}, not {want:?}");
    }
}

/// The height, as a share of the box, of `share` of the width above the wall of a door.
fn above(door: &Dropped, share: f64) -> f64 {
    1.0 + share * door.aspect()
}

#[test]
fn opposing_swings_its_left_leaf_up_and_its_right_leaf_down() {
    let door = Dropped::new("walls-shell-structure", "opposing");
    door.line((0.0, 1.0), (0.0, above(&door, 0.5)));
    door.line((1.0, 0.0), (1.0, -0.5 * door.aspect()));
    door.through((0.353_553, above(&door, 0.353_553)));
    door.through((0.646_447, -0.353_553 * door.aspect()));
    assert!(!door.has_line((1.0, 1.0), (1.0, above(&door, 0.5))), "the right leaf still swings up");
}

#[test]
fn uneven_has_a_leaf_of_two_thirds_and_one_of_one_third_that_meet() {
    let door = Dropped::new("walls-shell-structure", "uneven");
    door.line((0.0, 1.0), (0.0, above(&door, 0.67)));
    door.line((1.0, 1.0), (1.0, above(&door, 0.33)));
    door.through((0.473_762, above(&door, 0.473_762)));
    door.through((0.766_655, above(&door, 0.233_345)));
    // Each arc comes down to the meeting place: a point ten degrees above it on either circle.
    door.through((0.659_821, above(&door, 0.116_344)));
    door.through((0.675_013, above(&door, 0.057_304)));
}

#[test]
fn sliding_glass_is_two_single_panes_and_an_arrow_over_the_wall() {
    let door = Dropped::new("walls-shell-structure", "sliding-glass");
    door.line((0.0, 0.6), (0.55, 0.6));
    door.line((0.45, 0.4), (1.0, 0.4));
    door.line((0.15, above(&door, 0.1)), (0.4, above(&door, 0.1)));
    door.line((0.34, above(&door, 0.135)), (0.4, above(&door, 0.1)));
}

#[test]
fn glider_window_has_jamb_blocks_two_sashes_and_a_sill() {
    let window = Dropped::new("walls-shell-structure", "glider-window");
    window.block(0.0, 0.0, 0.04, 1.0);
    window.block(0.96, 0.0, 1.0, 1.0);
    window.line((0.04, 0.65), (0.55, 0.65));
    window.line((0.45, 0.35), (0.96, 0.35));
    window.line((0.05, -0.4), (0.95, -0.4));
}

#[test]
fn reverse_in_out_opening_turns_opposing_and_uneven_as_it_turns_the_double_door() {
    for master in ["double", "opposing", "uneven"] {
        let mut door = Dropped::new("walls-shell-structure", master);
        let (before, pin) = (door.on_page(), door.cell("PinY"));
        door.run("shape.run_action", json!({"row": "ReverseInOutOpening"}));
        assert_eq!(door.cell("FlipY"), 1.0, "{master}");
        assert_mirrored(&before, &door.on_page(), pin, false, &door.name);
    }
    let mut opposing = Dropped::new("walls-shell-structure", "opposing");
    let pin = opposing.cell("PinY");
    opposing.run("shape.run_action", json!({"row": "ReverseInOutOpening"}));
    let (lowest, highest) = opposing.on_page().iter().fold((pin, pin), |(low, high), p| (low.min(p.y), high.max(p.y)));
    assert!(highest - pin > 0.5 * opposing.cell("Width") * 0.9 && pin - lowest > 0.5 * opposing.cell("Width") * 0.9, "one leaf on each side");
}

#[test]
fn reverse_left_right_opening_turns_opposing_and_uneven_over() {
    for master in ["opposing", "uneven"] {
        let mut door = Dropped::new("walls-shell-structure", master);
        let (before, pin) = (door.on_page(), door.cell("PinX"));
        door.run("shape.run_action", json!({"row": "ReverseLeftRightOpening"}));
        assert_eq!(door.cell("FlipX"), 1.0, "{master}");
        assert_mirrored(&before, &door.on_page(), pin, true, &door.name);
    }
    // The wide leaf of Uneven then hangs at the right jamb.
    let mut uneven = Dropped::new("walls-shell-structure", "uneven");
    let pin = uneven.cell("PinX");
    uneven.run("shape.run_action", json!({"row": "ReverseLeftRightOpening"}));
    let half = uneven.cell("Width") / 2.0;
    let points = uneven.on_page();
    let top = points.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    let reaches = |jamb: f64| points.iter().any(|p| (p.x - jamb).abs() < 1e-6 && (p.y - top).abs() < 1e-6);
    assert!(reaches(pin + half), "the wide leaf is at the right jamb");
    assert!(!reaches(pin - half), "the narrow leaf at the left jamb is lower");
}

#[test]
fn freight_elevator_opens_its_front_wall_with_a_leaf_at_each_side() {
    for stencil in ["building-core", "building-core-classic"] {
        let lift = Dropped::new(stencil, "freight-elevator");
        lift.line((0.12, 0.0), (0.0, 0.0));
        lift.line((1.0, 0.0), (0.88, 0.0));
        lift.clear((0.5, 0.0));
        lift.clear((0.2, 0.0));
        lift.line((0.12, 0.05), (0.3, 0.05));
        lift.line((0.7, 0.05), (0.88, 0.05));
    }
}

#[test]
fn freight_elevator_shows_a_rear_door_as_wide_as_the_front_gap_on_and_off() {
    for stencil in ["building-core", "building-core-classic"] {
        let mut lift = Dropped::new(stencil, "freight-elevator");
        assert!(!lift.has_box(0.12, 0.92, 0.88, 1.0), "{stencil}: no rear door on a drop");
        lift.run("shape.run_action", json!({"row": "ShowRearDoor"}));
        lift.block(0.12, 0.92, 0.88, 1.0);
        lift.run("shape.run_action", json!({"row": "ShowRearDoor"}));
        assert!(!lift.has_box(0.12, 0.92, 0.88, 1.0), "{stencil}: the rear door goes again");
    }
}

#[test]
fn washroom_counter_2_is_an_l_with_a_back_line_on_both_outer_sides() {
    for stencil in ["building-core", "building-core-classic"] {
        let counter = Dropped::new(stencil, "washroom-counter-2");
        counter.line((1.0, 0.0), (1.0, 0.3));
        counter.line((1.0, 0.3), (0.3, 0.3));
        counter.line((0.3, 0.3), (0.3, 1.0));
        counter.line((1.0, 0.07), (0.07, 0.07));
        counter.line((0.07, 0.07), (0.07, 1.0));
        counter.clear((1.0, 0.65));
        counter.clear((0.65, 1.0));
    }
}

#[test]
fn washroom_counter_2_keeps_its_l_when_its_handle_is_moved() {
    let mut counter = Dropped::new("building-core", "washroom-counter-2");
    let drawn = counter.on_page();
    let moved = counter.run("shape.move_control", json!({"row": 0, "dx": -0.1, "dy": 0.0}));
    assert_eq!(moved["changed"], json!(true), "the handle moves");
    assert_eq!(counter.on_page(), drawn, "a handle moves nothing of the drawing");
    counter.line((0.3, 0.3), (0.3, 1.0));
}

#[test]
fn every_round_corner_is_a_quarter_disc() {
    for stencil in ["office-furniture", "office-furniture-classic", "cubicles", "cubicles-classic"] {
        let corner = Dropped::new(stencil, "round-corner");
        corner.line((0.0, 1.0), (1.0, 1.0));
        corner.line((1.0, 1.0), (1.0, 0.0));
        corner.through((0.292_893, 0.292_893));
        corner.clear((0.5, 0.0));
        corner.clear((0.0, 0.5));
    }
}

#[test]
fn the_three_meeting_tables_have_their_own_tops_and_eight_chairs() {
    for stencil in ["office-furniture", "office-furniture-classic"] {
        let boat = Dropped::new(stencil, "multi-chair-boat-shape");
        boat.through((0.2, 0.5));
        boat.through((0.8, 0.5));
        boat.line((0.32, 0.12), (0.68, 0.12));
        boat.line((0.32, 0.88), (0.68, 0.88));
        let racetrack = Dropped::new(stencil, "multi-chair-racetrack");
        racetrack.line((0.2, 0.27), (0.2, 0.73));
        racetrack.line((0.8, 0.73), (0.8, 0.27));
        racetrack.through((0.5, 0.12));
        racetrack.through((0.5, 0.88));
        let rectangle = Dropped::new(stencil, "multi-chair-rectangle");
        rectangle.block(0.2, 0.12, 0.8, 0.88);
        for table in [&boat, &racetrack, &rectangle] {
            for y in [(0.18, 0.32), (0.43, 0.57), (0.68, 0.82)] {
                table.block(0.0, y.0, 0.18, y.1);
                table.block(0.82, y.0, 1.0, y.1);
            }
            table.block(0.38, 0.0, 0.62, 0.09);
            table.block(0.38, 0.91, 0.62, 1.0);
        }
    }
}

/// Sets `User.HideArms` of a chair, which its drawing reads.
pub(super) fn hide_arms(chair: &mut Dropped) {
    chair.run("sheet.set_cell", json!({"cell": "User.HideArms", "formula": "TRUE"}));
}

#[test]
fn each_office_chair_has_its_own_back_and_arms() {
    let mut executive = Dropped::new("office-furniture", "executive-chair");
    executive.line((0.2, 0.86), (0.8, 0.86));
    executive.block(0.2, 0.0, 0.8, 0.7);
    executive.block(0.0, 0.08, 0.2, 0.66);
    executive.block(0.8, 0.08, 1.0, 0.66);
    hide_arms(&mut executive);
    assert!(!executive.has_box(0.0, 0.08, 0.2, 0.66), "the arms go");

    let mut guest = Dropped::new("office-furniture", "guest-chair");
    guest.block(0.0, 0.0, 1.0, 1.0);
    guest.line((0.0, 0.8), (1.0, 0.8));
    guest.line((0.07, 0.0), (0.07, 0.8));
    guest.line((0.93, 0.0), (0.93, 0.8));
    hide_arms(&mut guest);
    guest.clear((0.07, 0.4));

    let mut lounge = Dropped::new("office-furniture", "lounge-chair");
    lounge.line((0.24, 0.0), (0.24, 0.76));
    lounge.line((0.76, 0.76), (0.76, 0.0));
    lounge.through((0.5, 0.02));
    hide_arms(&mut lounge);
    lounge.clear((1.0, 0.4));
    lounge.line((0.0, 0.76), (1.0, 0.76));

    let mut private = Dropped::new("office-furniture", "private-office-chair");
    private.through((0.5, 1.0));
    private.through((0.5, 0.8));
    private.block(0.0, 0.1, 0.13, 0.4);
    private.block(0.87, 0.1, 1.0, 0.4);
    hide_arms(&mut private);
    assert!(!private.has_box(0.0, 0.1, 0.13, 0.4), "the arms go");
}

#[test]
fn credenza_is_a_long_box_with_its_front_line_and_a_line_between_the_doors() {
    let credenza = Dropped::new("office-furniture", "credenza");
    credenza.line((0.2, 0.0), (0.2, 1.0));
    credenza.line((0.0, 0.5), (1.0, 0.5));
}

#[test]
fn lsx_is_a_cabinet_of_modules() {
    let lsx = Dropped::new("office-equipment", "lsx");
    for k in 1..6 {
        let x = f64::from(k) / 6.0;
        lsx.line((x, 0.0), (x, 0.7));
    }
    lsx.clear((0.5 + 1.0 / 12.0, 0.4));
}

#[test]
fn hub_has_a_row_of_five_squares_along_its_front() {
    for stencil in ["office-equipment", "office-equipment-classic"] {
        let hub = Dropped::new(stencil, "hub");
        let top = 0.1 + 0.12 * hub.aspect();
        for x in [0.14, 0.32, 0.5, 0.68, 0.86] {
            hub.block(x - 0.06, 0.1, x + 0.06, top);
        }
    }
}

#[test]
fn telephone_has_a_handset_across_its_top_and_one_square_of_keys() {
    for stencil in ["office-equipment", "office-equipment-classic"] {
        let phone = Dropped::new(stencil, "telephone");
        let across = phone.aspect();
        // A point of each round end of the handset, below the bar and off the box's own edges: the end's centre is 0.14 of the width in and down,
        // its radius as much, and the point is half way between its side and its bottom.
        let low = 1.0 - 0.238_995 * across;
        phone.through((0.041_005, low));
        phone.through((0.958_995, low));
        phone.line((0.2, 0.0), (0.8, 0.0));
        phone.block(0.35, 0.12, 0.65, 0.12 + 0.3 * across);
    }
}

#[test]
fn document_shredder_has_a_closed_slot_and_no_paper_line() {
    for stencil in ["office-equipment", "office-equipment-classic"] {
        let shredder = Dropped::new(stencil, "document-shredder");
        shredder.block(0.15, 0.46, 0.85, 0.54);
        shredder.clear((0.5, 0.8));
    }
}

#[test]
fn printer_puts_its_tray_in_front_and_nothing_at_the_top() {
    for stencil in ["office-equipment", "office-equipment-classic"] {
        let printer = Dropped::new(stencil, "printer");
        printer.line((0.2, 0.3), (0.8, 0.3));
        printer.line((0.2, 0.0), (0.2, 0.3));
        printer.line((0.3, 0.15), (0.7, 0.15));
        printer.clear((0.5, 1.1));
        printer.clear((0.5, 0.85));
    }
}

#[test]
fn a_figure_at_work_reaches_forward_with_both_arms_and_one_that_waits_does_not() {
    for master in ["man-working", "woman-working"] {
        let figure = Dropped::new("office-accessories", master);
        figure.block(0.3, 0.0, 0.42, 0.35);
        figure.block(0.58, 0.0, 0.7, 0.35);
        figure.clear((0.2, 0.95));
    }
    // Who waits folds the arms before the chest and stands with the feet apart.
    for master in ["man-waiting", "woman-waiting"] {
        let figure = Dropped::new("office-accessories", master);
        figure.line((0.25, 0.64), (0.54, 0.6));
        figure.line((0.56, 0.56), (0.49, 0.61));
        figure.line((0.55, 0.13), (0.5, 0.42));
        figure.line((0.5, 0.42), (0.44, 0.13));
    }
}
