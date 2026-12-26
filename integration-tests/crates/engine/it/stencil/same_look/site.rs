//! What the garden, road, metro, irrigation, vehicle, site and public-information shapes that drew like a neighbor show now, each in the state it drops in.
//!
//! Places are shares of the box from its lower left corner; a shape with no height takes the shares of its length for both. Lengths are millimetres on the page.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use diacraft_doc::{CellAddr, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_geom::kurbo::{Affine, BezPath, ParamCurveNearest, PathEl, PathSeg, Point, Rect, Shape as _, Vec2};
use serde_json::{Value, json};

use super::drop_sizes::{self, Page};
use super::made_by_drop;
use super::reader::Reader;

/// How far a place may lie from where it is said to be, as a share of the box.
const TOLERANCE: f64 = 0.01;

/// Millimetres in an inch.
const MM: f64 = 25.4;

/// A shown section: whether it fills and draws a line, and its runs, each from its move, in shares of the box.
struct Section {
    fill: bool,
    line: bool,
    runs: Vec<BezPath>,
}

/// A dropped master: the drawing, and what its drop made.
struct Dropped {
    session: Session,
    shapes: Vec<ShapeRef>,
    name: String,
}

impl Dropped {
    fn new(stencil: &str, master: &str) -> Dropped {
        Dropped::new_in(drop_sizes::blank(Page::Metric), stencil, master)
    }

    /// Drops `master` of `stencil` into `session`, which the result holds.
    fn new_in(mut session: Session, stencil: &str, master: &str) -> Dropped {
        let name = format!("{stencil}.{master}");
        let shapes = made_by_drop(&mut session, stencil, &name).unwrap_or_else(|why| panic!("{name}: {why}"));
        Dropped { session, shapes, name }
    }

    /// The `ID` of the master's own shape.
    fn id(&self) -> u32 {
        let doc = self.session.document().unwrap();
        diacraft_doc::Resolver::new(doc).shape(&self.shapes[0]).unwrap().id
    }

    fn run(&mut self, command: &str, mut params: Value) -> Value {
        params["id"] = json!(self.id());
        self.session.execute(command, &params).unwrap_or_else(|why| panic!("{}: {command}: {why}", self.name))
    }

    /// Sets a cell of the page, as a person's typing into the page's own Shape Data does.
    fn set_page_cell(&mut self, cell: &str, formula: &str) {
        let page = self.session.document().and_then(|d| d.pages.iter().next().map(|p| p.id)).unwrap();
        let params = json!({"page": page, "cell": cell, "formula": formula});
        self.session.execute("sheet.set_cell", &params).unwrap_or_else(|why| panic!("{}: sheet.set_cell: {why}", self.name));
    }

    fn number(&self, name: &str) -> f64 {
        let doc = self.session.document().unwrap();
        Reader::new(doc, &self.shapes).number(&SheetRef::Shape(self.shapes[0].clone()), &CellAddr::direct(name))
    }

    /// Every shown section, its path cut into runs.
    fn sections(&self) -> Vec<Section> {
        let doc = self.session.document().unwrap();
        let drawing = Reader::new(doc, &self.shapes).drawing();
        drawing.strokes().iter().map(|stroke| Section { fill: stroke.fill, line: stroke.line, runs: runs(&stroke.path) }).collect()
    }

    /// The runs of the filled sections, in the order the shape draws them.
    fn filled(&self) -> Vec<BezPath> {
        self.sections().into_iter().filter(|section| section.fill).flat_map(|section| section.runs).collect()
    }

    /// The runs of the sections that fill nothing.
    fn open(&self) -> Vec<BezPath> {
        self.sections().into_iter().filter(|section| !section.fill).flat_map(|section| section.runs).collect()
    }

    /// The way from shares of the box to page inches.
    fn to_page(&self) -> Affine {
        let doc = self.session.document().unwrap();
        let (width, height) = (self.number("Width"), self.number("Height"));
        let up = if height.abs() > 1e-9 { height } else { width };
        Reader::new(doc, &self.shapes).shapes[0].to_page * Affine::scale_non_uniform(width, up)
    }

    /// The box of `run` on the page, in millimetres.
    fn page_box(&self, run: &BezPath) -> Rect {
        let on_page = self.to_page() * run.clone();
        let inches = on_page.bounding_box();
        Rect::new(inches.x0 * MM, inches.y0 * MM, inches.x1 * MM, inches.y1 * MM)
    }

    /// Whether a drawn line of any section runs through `at`.
    fn passes(&self, at: (f64, f64)) -> bool {
        let at = Point::new(at.0, at.1);
        let lines = self.sections().into_iter().filter(|section| section.line).flat_map(|section| section.runs);
        lines.flat_map(|run| run.segments().collect::<Vec<_>>()).any(|segment| segment.nearest(at, 1e-9).distance_sq <= TOLERANCE * TOLERANCE)
    }

    fn through(&self, at: (f64, f64)) {
        assert!(self.passes(at), "{}: no line runs through {at:?}", self.name);
    }

    fn clear(&self, at: (f64, f64)) {
        assert!(!self.passes(at), "{}: a line runs through {at:?}", self.name);
    }
}

/// The runs of a path, each from its move.
fn runs(path: &[PathEl]) -> Vec<BezPath> {
    let mut found: Vec<Vec<PathEl>> = Vec::new();
    for element in path {
        match (element, found.last_mut()) {
            (PathEl::MoveTo(_), _) | (_, None) => found.push(vec![*element]),
            (_, Some(run)) => run.push(*element),
        }
    }
    found.into_iter().map(BezPath::from_vec).collect()
}

/// That `found` is the box from (`x0`, `y0`) to (`x1`, `y1`).
fn assert_box(found: Rect, (x0, y0, x1, y1): (f64, f64, f64, f64), name: &str) {
    let off = [found.x0 - x0, found.y0 - y0, found.x1 - x1, found.y1 - y1];
    assert!(off.iter().all(|d| d.abs() <= TOLERANCE), "{name}: the box is {found:?}, not ({x0}, {y0}) to ({x1}, {y1})");
}

/// A band of the shape's width with a half circle past each end, and a thin edge line.
fn assert_band(shape: &Dropped, width_mm: f64) {
    let (length, width) = (shape.number("Width"), shape.number("Height"));
    assert!((width * MM - width_mm).abs() < 1e-3, "{}: {} mm wide, not {width_mm} mm", shape.name, width * MM);
    let filled = shape.filled();
    assert_eq!(filled.len(), 1, "{}: one filled band", shape.name);
    let half = 0.5 * width / length;
    assert_box(filled[0].bounding_box(), (-half, 0.0, 1.0 + half, 1.0), &shape.name);
    let bend = half * FRAC_1_SQRT_2;
    let rise = 0.5 * FRAC_1_SQRT_2;
    for (x, side) in [(1.0 + half, 1.0 + bend), (-half, -bend)] {
        shape.through((x, 0.5));
        shape.through((side, 0.5 + rise));
        shape.through((side, 0.5 - rise));
    }
    shape.through((0.5, 0.0));
    shape.through((0.5, 1.0));
    let weight = shape.number("LineWeight") * MM;
    assert!(weight < 0.5, "{}: the edge line is {weight} mm, so the band is wider than the road", shape.name);
    assert_eq!(shape.number("FillPattern"), 1.0, "{}: the band is filled", shape.name);
}

#[test]
fn a_road_round_and_a_rounded_metro_are_bands_whose_half_circles_reach_past_the_ends() {
    assert_band(&Dropped::new("road-shapes", "road-round"), 3.175);
    assert_band(&Dropped::new("metro-shapes", "rounded-metro"), 3.0);
}

#[test]
fn two_road_rounds_that_meet_at_a_right_angle_leave_no_notch() {
    let meeting = Point::new(4.0, 4.0);
    let mut session = drop_sizes::blank(Page::Metric);
    let mut covered: Vec<BezPath> = Vec::new();
    let mut width = 0.0;
    for (begin, end) in [(Point::new(2.0, 4.0), meeting), (meeting, Point::new(4.0, 6.0))] {
        let mut road = Dropped::new_in(session, "road-shapes", "road-round");
        road.run("shape.set_end", json!({"end": "begin", "x": begin.x, "y": begin.y}));
        road.run("shape.set_end", json!({"end": "end", "x": end.x, "y": end.y}));
        width = road.number("Height");
        covered.extend(road.filled().into_iter().map(|run| road.to_page() * run));
        session = road.session;
    }
    // A disc of the road's width round the meeting point, but for its rim, which the two filled bands hold together.
    for step in 0..36 {
        let (sin, cos) = (TAU * f64::from(step) / 36.0).sin_cos();
        let at = meeting + Vec2::new(cos, sin) * (0.49 * width);
        assert!(covered.iter().any(|road| road.winding(at) != 0), "a notch at {at:?}");
    }
    assert!(covered.iter().any(|road| road.winding(meeting) != 0), "the meeting point");
}

#[test]
fn a_change_of_the_pages_base_width_reaches_the_round_bands_and_the_width_handle_still_works() {
    for (stencil, master, row) in [("road-shapes", "road-round", "Prop.RoadThickness"), ("metro-shapes", "rounded-metro", "Prop.MetroThickness")] {
        let mut shape = Dropped::new(stencil, master);
        shape.set_page_cell(row, "2 mm");
        assert_band(&shape, 4.0);
        if stencil == "road-shapes" {
            // The page's base width is that of the thin, the standard and the thick road. A custom road has the width its handle was dragged to, 3.175 mm until then.
            shape.run("shape.run_action", json!({"row": "Custom"}));
            assert_band(&shape, 3.175);
            shape.run("shape.move_control", json!({"row": "Row_1", "dx": 0.0, "dy": 1.0 / MM}));
            // The handle stood on the upper edge, 1.5875 mm from the middle; 1 mm further out it stands for 5.175 mm.
            assert_band(&shape, 5.175);
        }
    }
}

/// The dashes of a drip line, and the dots between them: each dot lies between two dashes, clear of both, round and 2.4 mm across on paper.
fn assert_drip(shape: &Dropped, length_mm: f64) {
    let length = shape.number("Width") * MM;
    assert!((length - length_mm).abs() < 0.01, "{}: {length} mm long, not {length_mm}", shape.name);
    let mut dashes: Vec<Rect> = shape.open().iter().map(|run| run.bounding_box()).collect();
    let mut dots: Vec<Rect> = shape.filled().iter().map(|run| run.bounding_box()).collect();
    dashes.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    dots.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    assert_eq!((dashes.len(), dots.len()), (4, 3), "{}: dashes and dots", shape.name);
    assert!(dashes[0].x0.abs() <= TOLERANCE && (dashes[3].x1 - 1.0).abs() <= TOLERANCE, "{}: the line runs from end to end", shape.name);
    for (i, dot) in dots.iter().enumerate() {
        assert!(dot.x0 > dashes[i].x1 && dot.x1 < dashes[i + 1].x0, "{}: dot {i} is clear of its dashes", shape.name);
        for across in [dot.width() * length, dot.height() * length] {
            assert!((across - 2.4).abs() < 0.02, "{}: a dot is {across} mm across", shape.name);
        }
    }
}

#[test]
fn a_drip_line_is_dashes_with_a_filled_dot_between_each_two_and_the_dots_keep_their_size() {
    let mut line = Dropped::new("irrigation", "drip-line");
    assert_eq!(line.number("FillForegnd"), line.number("LineColor"), "the dots are filled with the line's colour");
    assert_drip(&line, 30.0);
    let (begin, end) = (line.number("BeginX"), line.number("EndX"));
    line.run("shape.set_end", json!({"end": "end", "x": begin + 3.0 * (end - begin)}));
    assert_drip(&line, 90.0);
}

#[test]
fn a_metal_post_is_a_dark_square_with_a_round_cap_in_it() {
    for stencil in ["garden-accessories", "garden-accessories-classic"] {
        let post = Dropped::new(stencil, "metal-post");
        let filled = post.filled();
        assert_eq!(filled.len(), 2, "{}: the square and its cap", post.name);
        assert_box(filled[0].bounding_box(), (0.0, 0.0, 1.0, 1.0), &post.name);
        assert_box(filled[1].bounding_box(), (0.2, 0.2, 0.8, 0.8), &post.name);
        for turn in [0.0, 0.125, 0.25, 0.625] {
            let (sin, cos) = (TAU * turn).sin_cos();
            post.through((0.5 + 0.3 * cos, 0.5 + 0.3 * sin));
        }
        assert_eq!((post.number("FillForegnd"), post.number("FillPattern")), (0.0, 1.0), "{}: the square is filled dark", post.name);
    }
}

#[test]
fn cobblestone_pathway_3_has_three_rows_of_uneven_stones() {
    let path = Dropped::new("garden-accessories", "cobblestone-pathway-3");
    let boxes: Vec<Rect> = path.sections().iter().flat_map(|section| &section.runs).map(|run| run.bounding_box()).collect();
    let (frame, stones): (Vec<Rect>, Vec<Rect>) = boxes.into_iter().partition(|r| r.width() > 0.9);
    assert_eq!((frame.len(), stones.len()), (1, 13), "{}: the pathway and its stones", path.name);
    // Three rows with uneven stones, the joints of one row beside those of the next.
    let row = |from: f64, to: f64| stones.iter().filter(|s| (from..to).contains(&s.center().y)).copied().collect::<Vec<Rect>>();
    let rows = [row(0.0, 0.335), row(0.335, 0.66), row(0.66, 1.0)];
    assert_eq!(rows.each_ref().map(Vec::len), [4, 5, 4], "{}: {stones:?}", path.name);
    for row in &rows {
        let widths = row.iter().map(Rect::width);
        let (narrow, wide) = (widths.clone().fold(f64::MAX, f64::min), widths.fold(f64::MIN, f64::max));
        assert!(wide > 1.5 * narrow, "{}: stones of unlike width: {row:?}", path.name);
    }
}

#[test]
fn cobblestone_pathway_4_has_square_stones_turned_by_45_degrees() {
    let path = Dropped::new("garden-accessories", "cobblestone-pathway-4");
    let on_page: Vec<BezPath> = path.open().into_iter().map(|run| path.to_page() * run).collect();
    assert_eq!(on_page.len(), 7, "{}: seven stones", path.name);
    for stone in &on_page {
        let sides: Vec<(f64, f64)> = stone
            .segments()
            .filter_map(|segment| match segment {
                PathSeg::Line(line) => Some(((line.p1.x - line.p0.x).abs(), (line.p1.y - line.p0.y).abs())),
                _ => None,
            })
            .filter(|(dx, dy)| dx + dy > 1e-6)
            .collect();
        assert_eq!(sides.len(), 4, "{}: four straight sides", path.name);
        for (dx, dy) in &sides {
            assert!((dx - dy).abs() < 0.001 && (dx - sides[0].0).abs() < 0.001, "{}: equal sides at 45 degrees: {sides:?}", path.name);
        }
    }
}

#[test]
fn a_box_van_is_a_cab_and_a_wider_box_body_behind_it_with_a_line_for_the_gap() {
    let van = Dropped::new("vehicles-classic", "box-van");
    let filled = van.filled();
    assert_eq!(filled.len(), 2, "{}: the cab and the body", van.name);
    assert_box(filled[0].bounding_box(), (0.0, 0.14, 0.27, 0.86), &van.name);
    assert_box(filled[1].bounding_box(), (0.37, 0.0, 1.0, 1.0), &van.name);
    van.through((0.32, 0.5));
    van.clear((0.32, 0.14));
}

/// Three posts, each as wide as the box is high and as high.
fn assert_posts(line: &Dropped) {
    let height = line.number("Height");
    let posts = line.filled();
    assert_eq!(posts.len(), 3, "{}: three posts", line.name);
    for post in &posts {
        let found = line.page_box(post);
        for across in [found.width(), found.height()] {
            assert!((across - height * MM).abs() < 0.02, "{}: a post is {across} mm across, not {}", line.name, height * MM);
        }
    }
    let middles: Vec<f64> = posts.iter().map(|post| post.bounding_box().center().x).collect();
    let half = 0.5 * height / line.number("Width");
    for (found, want) in middles.iter().zip([half, 0.5, 1.0 - half]) {
        assert!((found - want).abs() <= TOLERANCE, "{}: posts at {middles:?}", line.name);
    }
}

#[test]
fn a_bollard_line_is_three_round_posts_that_stay_round_when_it_is_resized() {
    let mut line = Dropped::new("site-accessories-classic", "bollard-line");
    assert_posts(&line);
    line.run("sheet.set_cell", json!({"cell": "Width", "formula": "20 mm"}));
    assert_posts(&line);
}

#[test]
fn a_fire_alarm_pull_is_a_wall_box_with_a_pull_bar_and_keeps_its_frame_and_hide_border() {
    let mut pull = Dropped::new("points-of-interest-classic", "fire-alarm-pull");
    let frame = |pull: &Dropped| -> (bool, bool) {
        let first = pull.sections().into_iter().next().unwrap();
        assert_box(first.runs[0].bounding_box(), (0.02, 0.4, 0.98, 1.0), &pull.name);
        (first.fill, first.line)
    };
    assert_eq!(frame(&pull), (true, true), "the frame");
    // The wall box, the T lying in the frame and the arrow downward; the ring of the fire alarm control is gone.
    for at in [(0.22, 0.45), (0.78, 0.95), (0.3, 0.9), (0.7, 0.9), (0.55, 0.73), (0.45, 0.73), (0.5, 0.6), (0.5, 0.49), (0.4, 0.58), (0.6, 0.58)] {
        pull.through(at);
    }
    pull.clear((0.284, 0.7092));
    assert!(pull.passes((0.5, 0.06)), "{}: the marker, on drop", pull.name);
    pull.run("shape.run_action", json!({"row": "HideBorder"}));
    assert_eq!(frame(&pull), (true, false), "the frame is hidden");
    pull.clear((0.5, 0.06));
    pull.through((0.3, 0.9));
}
