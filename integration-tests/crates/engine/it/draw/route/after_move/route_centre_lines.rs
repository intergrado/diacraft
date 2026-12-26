//! A file's centre-to-centre connector is a straight line that follows its ends, and a figure drawn along a line keeps its rows. The drawings are built here, as
//! a file of another program holds them: a frame whose width and height are the run and the rise of its ends.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, geometry, num, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master, end_of};
use crate::{check_session, run};

/// The line of a shape, which a file holds on the shape or on its style.
const LINE: &str = r##"<Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/>"##;

/// The number of the box's master.
const BOX: u32 = 7;

/// The number of the connector's master, which holds the style.
const LINK: u32 = 9;

/// The number of a connector's master with a second `Geometry` section, whose second row does not name the first.
const HANDLED: u32 = 8;

/// The number of a connector's master of two paths, whose first is upright by formulas of the width and whose second names the first.
const MESSAGE: u32 = 6;

/// The boxes 2 in by 1 in the lines join, by `ID` and centre.
const A: (u32, P) = (10, (2.0, 2.0));
const B: (u32, P) = (11, (6.0, 5.0));

/// The other program keeps a fixed height or width, of either sign, while the ends stand less than that apart across the line, and writes the rows from the one end to the other inside it.
const NEARLY: [(f64, f64); 4] = [(-0.22, -0.25), (0.22, 0.25), (-0.15, -0.19685039370079), (0.05, 0.19685039370079)];

/// How an end is glued.
#[derive(Clone, Copy)]
enum Glue {
    /// To connection point `IX` of the shape: `PAR(PNT(...))` in both end cells.
    Point(u32, u32),
    /// To the whole of the shape: `_WALKGLUE(...)` in both end cells.
    Whole(u32),
    /// Not glued.
    Free,
}

/// The box of a connector's frame, as a file writes it.
#[derive(Clone, Copy)]
enum Frame {
    /// The height is the rise of the ends and the width their run.
    Sloped,
    /// The line is level or nearly so: the height is a fixed number of this size and sign, guarded, and the path runs from the begin to the end inside it.
    Level(f64),
    /// The line is upright or nearly so: the width is fixed likewise.
    Upright(f64),
}

/// A connector as a file holds it.
struct Wire {
    id: u32,
    begin: P,
    end: P,
    glue: [Glue; 2],
    frame: Frame,
    /// Its own cells after the frame: the style, `ConFixedCode` and whatever else a test sets.
    cells: String,
    /// Its `Geometry` sections; `None` for one section of a `MoveTo` and a `LineTo` from the begin to the end.
    rows: Option<String>,
    /// The attributes of the `Shape` element.
    attrs: String,
}

type P = (f64, f64);

impl Glue {
    fn formula(self) -> Option<String> {
        match self {
            Glue::Point(target, ix) => Some(format!("PAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}))", n = ix + 1)),
            Glue::Whole(_) => Some("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)".to_owned()),
            Glue::Free => None,
        }
    }

    fn connect(self, from: u32, begin: bool) -> Option<String> {
        let (cell, part) = if begin { ("BeginX", 9) } else { ("EndX", 12) };
        let row = |to: u32, to_cell: String, to_part: u32| {
            format!(r#"<Connect FromSheet="{from}" FromCell="{cell}" FromPart="{part}" ToSheet="{to}" ToCell="{to_cell}" ToPart="{to_part}"/>"#)
        };
        match self {
            Glue::Point(target, ix) => Some(row(target, format!("Connections.X{}", ix + 1), 100 + ix)),
            Glue::Whole(target) => Some(row(target, "PinX".to_owned(), 3)),
            Glue::Free => None,
        }
    }
}

impl Wire {
    fn new(id: u32, begin: P, end: P, glue: [Glue; 2]) -> Wire {
        let cells = r#"<Cell N="ShapeRouteStyle" V="16"/>"#.to_owned();
        Wire { id, begin, end, glue, frame: Frame::Sloped, cells, rows: None, attrs: String::new() }
    }

    fn cells(mut self, cells: &str) -> Wire {
        self.cells = cells.to_owned();
        self
    }

    fn rows(mut self, rows: &str) -> Wire {
        self.rows = Some(rows.to_owned());
        self
    }

    fn frame(mut self, frame: Frame) -> Wire {
        self.frame = frame;
        self
    }

    fn run_and_rise(&self) -> P {
        (self.end.0 - self.begin.0, self.end.1 - self.begin.1)
    }

    /// The pin in the middle of the ends and the box round it, by the formulas of a file.
    fn frame_cells(&self) -> String {
        let (run, rise) = self.run_and_rise();
        let fixed = |size: f64| (size, format!("GUARD({size}DL)"));
        let (w, wf) = if let Frame::Upright(size) = self.frame { fixed(size) } else { (run, "GUARD(EndX-BeginX)".to_owned()) };
        let (h, hf) = if let Frame::Level(size) = self.frame { fixed(size) } else { (rise, "GUARD(EndY-BeginY)".to_owned()) };
        format!(
            r#"<Cell N="PinX" V="{px}" F="GUARD((BeginX+EndX)/2)"/><Cell N="PinY" V="{py}" F="GUARD((BeginY+EndY)/2)"/>
<Cell N="Width" V="{w}" F="{wf}"/><Cell N="Height" V="{h}" F="{hf}"/>
<Cell N="LocPinX" V="{lx}" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="{ly}" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0" F="GUARD(0DA)"/>"#,
            px = (self.begin.0 + self.end.0) / 2.0,
            py = (self.begin.1 + self.end.1) / 2.0,
            lx = w / 2.0,
            ly = h / 2.0,
        )
    }

    /// The end cells, and the triggers of an end glued to the whole of a shape.
    fn ends(&self) -> String {
        let cell = |name: &str, value: f64, glue: Glue| match glue.formula() {
            Some(f) => format!(r#"<Cell N="{name}" V="{value}" F="{f}"/>"#),
            None => format!(r#"<Cell N="{name}" V="{value}"/>"#),
        };
        let mut out = cell("BeginX", self.begin.0, self.glue[0]);
        out += &cell("BeginY", self.begin.1, self.glue[0]);
        out += &cell("EndX", self.end.0, self.glue[1]);
        out += &cell("EndY", self.end.1, self.glue[1]);
        for (name, glue) in [("BegTrigger", self.glue[0]), ("EndTrigger", self.glue[1])] {
            if let Glue::Whole(target) = glue {
                out += &format!(r#"<Cell N="{name}" V="2" F="_XFTRIGGER(Sheet.{target}!EventXFMod)"/>"#);
            }
        }
        out
    }

    fn straight_rows(&self) -> String {
        let (run, rise) = self.run_and_rise();
        let (from, to) = match self.frame {
            Frame::Sloped => ((0.0, 0.0), (run, rise)),
            Frame::Level(size) => ((0.0, (size - rise) / 2.0), (run, (size + rise) / 2.0)),
            Frame::Upright(size) => (((size - run) / 2.0, 0.0), ((size + run) / 2.0, rise)),
        };
        format!(
            r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="{}"/><Cell N="Y" V="{}"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="{}"/><Cell N="Y" V="{}"/></Row></Section>"#,
            from.0, from.1, to.0, to.1
        )
    }

    fn xml(&self) -> String {
        let rows = self.rows.clone().unwrap_or_else(|| self.straight_rows());
        let inner = format!(r#"{}{}<Cell N="ObjType" V="2"/>{LINE}{}{rows}"#, self.ends(), self.frame_cells(), self.cells);
        shape_with(self.id, &self.attrs, &inner)
    }
}

/// The connector master: a routable line whose style is centre to centre.
fn link_master() -> String {
    shape(
        4,
        r#"<Cell N="ShapeRouteStyle" V="16"/><Cell N="ObjType" V="2"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row></Section>"#,
    )
}

/// The connector master with a second section: its first row names the first section, its second the box alone.
fn handled_master() -> String {
    shape(
        4,
        r#"<Cell N="ShapeRouteStyle" V="16"/><Cell N="ObjType" V="2"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row></Section>
<Section N="Geometry" IX="1"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="1.25" F="Geometry1.X2+0.25IN"/><Cell N="Y" V="0" F="Geometry1.Y1"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="1" F="Width*1"/><Cell N="Y" V="0" F="Width*0"/></Row></Section>"#,
    )
}

/// The connector master of two paths: the first runs down the middle of its box by formulas, the second is four rows that name the first.
fn message_master() -> String {
    let row =
        |kind: &str, ix: u32, x: &str, y: &str| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="0" F="{x}"/><Cell N="Y" V="0" F="{y}"/></Row>"#);
    let first = [row("MoveTo", 1, "Width*0.5", "Height*0"), row("LineTo", 2, "Width*0.5", "Height*1")].concat();
    let second = [
        row("MoveTo", 1, "Geometry1.X1", "Geometry1.Y1"),
        row("LineTo", 2, "Geometry1.X2+0.25IN", "Geometry1.Y2"),
        row("LineTo", 3, "Geometry1.X2", "Geometry1.Y2"),
        row("LineTo", 4, "Geometry1.X1", "Geometry1.Y1"),
    ]
    .concat();
    let section = |ix: u32, rows: &str| format!(r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="1"/>{rows}</Section>"#);
    shape(4, &format!(r#"<Cell N="ShapeRouteStyle" V="16"/><Cell N="ObjType" V="2"/>{}{}"#, section(0, &first), section(1, &second)))
}

/// The drawing of `boxes`, each with a connection point at the middle of its sides (0 right, 1 left, 2 top, 3 bottom), and the connectors `wires`.
fn drawing(boxes: &[(u32, P)], wires: &[Wire]) -> Vec<u8> {
    let box_shape = |(id, at): &(u32, P)| {
        shape_with(*id, &format!(r#" Master="{BOX}""#), &format!(r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/>{LINE}"#, at.0, at.1))
    };
    let shapes: String = boxes.iter().map(box_shape).chain(wires.iter().map(Wire::xml)).collect();
    let connects: Vec<String> = wires.iter().flat_map(|w| [w.glue[0].connect(w.id, true), w.glue[1].connect(w.id, false)]).flatten().collect();
    VsdxBuilder::new()
        .master(MasterSpec::new(BOX, "Box").shapes(&box_master()))
        .master(MasterSpec::new(LINK, "Link").shapes(&link_master()))
        .master(MasterSpec::new(HANDLED, "Handled").shapes(&handled_master()))
        .master(MasterSpec::new(MESSAGE, "Message").shapes(&message_master()))
        .page(PageSpec::new(1, "Page-1").shapes(&shapes).connects(&connects.join("\n")))
        .build()
}

/// A session that has opened the drawing.
fn opened(dir: &Dir, boxes: &[(u32, P)], wires: &[Wire]) -> Session {
    let path = dir.path("in.vsdx");
    std::fs::write(&path, drawing(boxes, wires)).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// A line from the right of A to the left of B.
fn across(id: u32) -> Wire {
    Wire::new(id, (3.0, 2.0), (5.0, 5.0), [Glue::Point(10, 0), Glue::Point(11, 1)])
}

fn move_by(s: &mut Session, ids: &[u32], (dx, dy): P) {
    run(s, "shape.move", json!({"ids": ids, "dx": dx, "dy": dy}));
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The connector `id` ends at `begin` and `end` and draws one straight stretch from the one to the other.
fn assert_line(d: &Document, id: u32, begin: P, end: P, what: &str) {
    let (b, e) = end_of(d, id);
    assert!(near(b, begin) && near(e, end), "{what}: the ends of {id} are {b:?} and {e:?}, want {begin:?} and {end:?}");
    let points = route(d, id);
    assert!(points.len() == 2 && near(points[0], begin) && near(points[1], end), "{what}: the line of {id} is {points:?}, want {begin:?} to {end:?}");
}

/// The rows of `Geometry` section `ix` of shape `id` as the file writes them: the type, and for `X` and `Y` the formula or else the value's text.
fn rows_of(d: &Document, id: u32, ix: u32) -> Vec<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    let rows = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(ix))).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let said = |name: &str| {
                let found = row.cells.iter().find(|(n, _)| n.as_str() == name).map(|(_, r)| r)?;
                let formula = found.formula.cell.and_then(|c| c.formula.text().map(str::to_owned));
                formula.or_else(|| found.value.cell?.value.as_ref().map(|v| v.text().to_string()))
            };
            format!("{} {:?} {:?}", row.row_type.as_deref().unwrap_or(""), said("X"), said("Y"))
        })
        .collect()
}

/// The numbers of the rows of `Geometry` section `ix` of shape `id`.
fn numbers(d: &Document, id: u32, ix: u32) -> Vec<P> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    let rows = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(ix))).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let at = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number());
            (at("X").unwrap(), at("Y").unwrap())
        })
        .collect()
}

/// The formula of cell `name` of shape `id`.
fn formula_of(d: &Document, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?;
    found.formula.cell.and_then(|c| c.formula.text().map(str::to_owned))
}

#[test]
fn a_straight_line_glued_to_points_follows_its_shape_as_one_stretch() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[A, B], &[across(20)]);
    move_by(&mut s, &[11], (1.0, -0.5));
    assert_line(doc(&s), 20, (3.0, 2.0), (6.0, 4.5), "point glue");
    assert_eq!(geometry(doc(&s), 20), [("MoveTo".to_owned(), 0.0, 0.0), ("LineTo".to_owned(), 3.0, 2.5)]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_straight_line_glued_to_whole_shapes_stands_on_the_line_between_their_centres() {
    let dir = Dir::new();
    // The centres are (2, 2) and (6, 5): the line between them leaves A by its top at (2 + 2/3, 2.5) and enters B by its bottom at (6 - 2/3, 4.5).
    let wire = Wire::new(20, (2.0 + 2.0 / 3.0, 2.5), (6.0 - 2.0 / 3.0, 4.5), [Glue::Whole(10), Glue::Whole(11)]);
    let mut s = opened(&dir, &[A, B], &[wire]);
    move_by(&mut s, &[11], (0.0, 2.0));
    // B at (6, 7): the line between the centres now runs (4, 5) and leaves A by its top a tenth of the way, at (2.4, 2.5).
    assert_line(doc(&s), 20, (2.4, 2.5), (5.6, 6.5), "whole glue");
    // B over A: the two centres are one, and each end is still a number.
    move_by(&mut s, &[11], (-4.0, -5.0));
    let (begin, end) = end_of(doc(&s), 20);
    assert!([begin.0, begin.1, end.0, end.1].iter().all(|v| v.is_finite()), "{begin:?} {end:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_straight_line_with_one_end_free_follows_the_shape_of_the_other() {
    let dir = Dir::new();
    let points = Wire::new(20, (3.0, 2.0), (6.0, 5.0), [Glue::Point(10, 0), Glue::Free]);
    let whole = Wire::new(21, (2.0 + 2.0 / 3.0, 2.5), (6.0, 5.0), [Glue::Whole(10), Glue::Free]);
    let mut s = opened(&dir, &[A], &[points, whole]);
    move_by(&mut s, &[10], (-0.5, 0.0));
    assert_line(doc(&s), 20, (2.5, 2.0), (6.0, 5.0), "a point and a free end");
    // A at (2, 1): toward (6, 5) the line rises one for one and leaves A by its top, half an inch up, at (2.5, 1.5).
    move_by(&mut s, &[10], (0.5, -1.0));
    assert_line(doc(&s), 21, (2.5, 1.5), (6.0, 5.0), "the whole of A and a free end");
    assert_line(doc(&s), 20, (3.0, 1.0), (6.0, 5.0), "a point and a free end again");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_style_a_master_holds_counts_as_the_shape_s_own() {
    let dir = Dir::new();
    let mut wire = across(20).cells("");
    wire.attrs = format!(r#" Master="{LINK}""#);
    let mut s = opened(&dir, &[A, B], &[wire]);
    move_by(&mut s, &[11], (1.0, -0.5));
    assert_line(doc(&s), 20, (3.0, 2.0), (6.0, 4.5), "the style in the master");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_straight_line_follows_its_ends_whatever_the_reroute_setting_says() {
    for code in 1..=6 {
        let dir = Dir::new();
        let cells = format!(r#"<Cell N="ShapeRouteStyle" V="16"/><Cell N="ConFixedCode" V="{code}"/>"#);
        let mut s = opened(&dir, &[A, B], &[across(20).cells(&cells)]);
        move_by(&mut s, &[11], (1.0, -0.5));
        assert_line(doc(&s), 20, (3.0, 2.0), (6.0, 4.5), &format!("ConFixedCode {code}"));
        let rows = [("MoveTo".to_owned(), 0.0, 0.0), ("LineTo".to_owned(), 3.0, 2.5)];
        assert_eq!(geometry(doc(&s), 20), rows, "code {code}: numbers, as the file held them");
        assert_eq!(num(doc(&s), 20, "ConFixedCode"), f64::from(code), "the setting is the file's");
        move_by(&mut s, &[11], (-1.0, 1.0));
        assert_line(doc(&s), 20, (3.0, 2.0), (5.0, 5.5), &format!("ConFixedCode {code}, moved twice"));
    }
}

#[test]
fn a_second_geometry_section_that_names_the_first_follows_it() {
    let dir = Dir::new();
    let rows = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="3"/></Row></Section>
<Section N="Geometry" IX="1"><Cell N="NoFill" V="1"/><Cell N="NoShow" V="1"/>
<Row T="MoveTo" IX="1"><Cell N="X" V="2.25" F="Geometry1.X2+0.25IN"/><Cell N="Y" V="0" F="Geometry1.Y1"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2.5" F="Geometry1.X2+0.5IN"/><Cell N="Y" V="3" F="Geometry1.Y2"/></Row></Section>"#;
    let mut s = opened(&dir, &[A, B], &[across(20).rows(rows)]);
    let handle = rows_of(doc(&s), 20, 1);
    move_by(&mut s, &[11], (1.0, -0.5));
    assert_line(doc(&s), 20, (3.0, 2.0), (6.0, 4.5), "a line with a handle for its words");
    assert_eq!(rows_of(doc(&s), 20, 1), handle, "the handle keeps its formulas");
    assert_eq!(numbers(doc(&s), 20, 1), [(3.25, 0.0), (3.5, 2.5)], "and is worked out from the first section's new numbers");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_level_line_takes_the_height_of_its_ends_when_it_is_no_longer_level() {
    let dir = Dir::new();
    let wire = Wire::new(20, (3.0, 2.0), (5.0, 2.0), [Glue::Point(10, 0), Glue::Point(11, 1)]).frame(Frame::Level(0.25));
    let mut s = opened(&dir, &[A, (11, (6.0, 2.0))], &[wire]);
    move_by(&mut s, &[11], (1.0, 0.0));
    assert_line(doc(&s), 20, (3.0, 2.0), (6.0, 2.0), "still level");
    assert_eq!(formula_of(doc(&s), 20, "Height").as_deref(), Some("GUARD(0.25DL)"), "a level line keeps its box");
    move_by(&mut s, &[11], (-1.0, 1.5));
    assert_line(doc(&s), 20, (3.0, 2.0), (5.0, 3.5), "no longer level");
    assert_eq!(formula_of(doc(&s), 20, "Height").as_deref(), Some("GUARD(EndY-BeginY)"), "the height is the rise of the ends");
    assert_eq!((num(doc(&s), 20, "Height"), num(doc(&s), 20, "LocPinY")), (1.5, 0.75));
    assert_eq!(numbers(doc(&s), 20, 0), [(0.0, 0.0), (2.0, 1.5)], "the path starts at 0, as a file writes a slanted line");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_upright_line_takes_the_width_of_its_ends_when_it_is_no_longer_upright() {
    let dir = Dir::new();
    let wire = Wire::new(20, (2.0, 2.5), (2.0, 4.5), [Glue::Point(10, 2), Glue::Point(11, 3)]).frame(Frame::Upright(0.25));
    let mut s = opened(&dir, &[A, (11, (2.0, 5.0))], &[wire]);
    move_by(&mut s, &[11], (0.0, 1.0));
    assert_line(doc(&s), 20, (2.0, 2.5), (2.0, 5.5), "still upright");
    assert_eq!(formula_of(doc(&s), 20, "Width").as_deref(), Some("GUARD(0.25DL)"));
    move_by(&mut s, &[11], (1.0, -1.0));
    assert_line(doc(&s), 20, (2.0, 2.5), (3.0, 4.5), "no longer upright");
    assert_eq!(formula_of(doc(&s), 20, "Width").as_deref(), Some("GUARD(EndX-BeginX)"));
    assert_eq!(numbers(doc(&s), 20, 0), [(0.0, 0.0), (1.0, 2.0)]);
    assert_eq!(check_session(&s), Ok(()));
}

/// How far the second box moves, from the two ends `apart` across the line: past the fixed size on either side, and to within it on either side.
fn moves_from(apart: f64) -> [f64; 4] {
    [1.5, -1.5, 0.1 - apart, -0.1 - apart]
}

#[test]
fn a_nearly_level_line_in_a_box_of_a_fixed_height_follows_its_ends() {
    for (apart, size) in NEARLY {
        for by in moves_from(apart) {
            let dir = Dir::new();
            let end = (5.0, 2.0 + apart);
            let wire = Wire::new(20, (3.0, 2.0), end, [Glue::Point(10, 0), Glue::Point(11, 1)]).frame(Frame::Level(size));
            let mut s = opened(&dir, &[A, (11, (6.0, 2.0 + apart))], &[wire]);
            move_by(&mut s, &[11], (0.0, by));
            let what = format!("ends {apart} apart in a height of {size}, moved {by}");
            assert_line(doc(&s), 20, (3.0, 2.0), (5.0, end.1 + by), &what);
            assert_eq!(formula_of(doc(&s), 20, "Height").as_deref(), Some("GUARD(EndY-BeginY)"), "{what}");
            assert!((num(doc(&s), 20, "Height") - (apart + by)).abs() < 1.0e-6, "{what}");
        }
    }
}

#[test]
fn a_nearly_upright_line_in_a_box_of_a_fixed_width_follows_its_ends() {
    for (apart, size) in NEARLY {
        for by in moves_from(apart) {
            let dir = Dir::new();
            let end = (2.0 + apart, 4.5);
            let wire = Wire::new(20, (2.0, 2.5), end, [Glue::Point(10, 2), Glue::Point(11, 3)]).frame(Frame::Upright(size));
            let mut s = opened(&dir, &[A, (11, (2.0 + apart, 5.0))], &[wire]);
            move_by(&mut s, &[11], (by, 0.0));
            let what = format!("ends {apart} apart in a width of {size}, moved {by}");
            assert_line(doc(&s), 20, (2.0, 2.5), (end.0 + by, 4.5), &what);
            assert_eq!(formula_of(doc(&s), 20, "Width").as_deref(), Some("GUARD(EndX-BeginX)"), "{what}");
        }
    }
}

#[test]
fn a_line_whose_second_section_is_partly_its_master_s_follows_its_ends() {
    let dir = Dir::new();
    let rows = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0.125"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="0.125"/><Cell N="Y" V="2"/></Row></Section>
<Section N="Geometry" IX="1"><Row IX="1"><Cell N="X" V="0.375" F="Inh"/></Row></Section>"#;
    let mut wire = Wire::new(20, (2.0, 2.5), (2.0, 4.5), [Glue::Point(10, 2), Glue::Point(11, 3)]).frame(Frame::Upright(0.25)).rows(rows).cells("");
    wire.attrs = format!(r#" Master="{HANDLED}""#);
    let mut s = opened(&dir, &[A, (11, (2.0, 5.0))], &[wire]);
    move_by(&mut s, &[11], (1.0, 0.0));
    assert_line(doc(&s), 20, (2.0, 2.5), (3.0, 4.5), "a line with a second figure from its master");
    assert_eq!(numbers(doc(&s), 20, 1), [(1.25, 0.0), (1.0, 0.0)], "the second section follows the first and the box");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_of_two_paths_with_a_free_end_follows_the_shape_at_its_begin() {
    // Upright, in a box of a fixed width: the first path takes its `X` from the master's formulas, or stands level off the middle of the box.
    let row = |ix: u32, x: Option<f64>, y: f64| {
        let x = x.map(|x| format!(r#"<Cell N="X" V="{x}"/>"#)).unwrap_or_default();
        format!(r#"<Row IX="{ix}">{x}<Cell N="Y" V="{y}"/></Row>"#)
    };
    for (what, x) in [("the master's formulas", None), ("a path off the middle", Some(0.15))] {
        let dir = Dir::new();
        let rows = format!(r#"<Section N="Geometry" IX="0">{}{}</Section>"#, row(1, x, 0.0), row(2, x, -2.5));
        let mut wire = Wire::new(20, (2.0, 7.5), (2.0, 5.0), [Glue::Point(10, 3), Glue::Free]).frame(Frame::Upright(0.19685039370079)).rows(&rows);
        wire = wire.cells("");
        wire.attrs = format!(r#" Master="{MESSAGE}""#);
        let mut s = opened(&dir, &[(10, (2.0, 8.0))], &[wire]);
        let handle = rows_of(doc(&s), 20, 1);
        move_by(&mut s, &[10], (0.5, 0.0));
        assert_line(doc(&s), 20, (2.5, 7.5), (2.0, 5.0), what);
        assert_eq!(formula_of(doc(&s), 20, "Width").as_deref(), Some("GUARD(EndX-BeginX)"), "{what}");
        assert_eq!(rows_of(doc(&s), 20, 1), handle, "{what}: the second path keeps its formulas");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A label of a group: its pin by the cells `pin_x` and `pin_y`.
fn label(id: u32, pin_x: &str, pin_y: &str) -> String {
    let cells = format!(r#"<Cell N="PinX" {pin_x}/><Cell N="PinY" {pin_y}/><Cell N="Width" V="0.5"/><Cell N="Height" V="0.25"/>"#);
    shape(id, &cells)
}

#[test]
fn a_line_with_members_and_a_stroke_of_its_own_is_made_again_and_its_members_follow() {
    let dir = Dir::new();
    let members = [
        label(30, r#"V="0.25" F="Sheet.20!Width*0+0.25IN""#, r#"V="0" F="Sheet.20!Height*0""#),
        label(31, r#"V="2" F="Sheet.20!EndX-Sheet.20!BeginX""#, r#"V="3" F="Sheet.20!EndY-Sheet.20!BeginY""#),
        label(32, r#"V="0.5""#, r#"V="0.25""#),
    ]
    .concat();
    let mut group = across(20);
    group.attrs = r#" Type="Group""#.to_owned();
    group.rows = Some(format!("{}<Shapes>{members}</Shapes>", group.straight_rows()));
    let mut s = opened(&dir, &[A, B], &[group]);
    move_by(&mut s, &[11], (1.0, -0.5));
    assert_line(doc(&s), 20, (3.0, 2.0), (6.0, 4.5), "a line with labels");
    let pin = |id: u32| (num(doc(&s), id, "PinX"), num(doc(&s), id, "PinY"));
    assert_eq!([pin(30), pin(31), pin(32)], [(0.25, 0.0), (3.0, 2.5), (0.5, 0.25)], "the labels follow by their formulas, or stay");
    assert_eq!(formula_of(doc(&s), 31, "PinX").as_deref(), Some("Sheet.20!EndX-Sheet.20!BeginX"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_jump_over_another_line_is_made_again_at_the_new_crossing() {
    let dir = Dir::new();
    // C above and D below, joined by an upright straight line at x = 4, which the line from A to B crosses.
    let upright = Wire::new(21, (4.0, 6.5), (4.0, 0.5), [Glue::Point(12, 3), Glue::Point(13, 2)]).cells(r#"<Cell N="ShapeRouteStyle" V="2"/>"#);
    let mut s = opened(&dir, &[A, B, (12, (4.0, 7.0)), (13, (4.0, 0.0))], &[across(20), upright]);
    move_by(&mut s, &[11], (0.0, -1.0));
    let (begin, end) = end_of(doc(&s), 20);
    assert!(near(begin, (3.0, 2.0)) && near(end, (5.0, 4.0)), "{begin:?} {end:?}");
    let rows = geometry(doc(&s), 20);
    let points = route(doc(&s), 20);
    let hop = rows.iter().position(|row| row.0 == "ArcTo").unwrap_or_else(|| panic!("a hop where the lines cross: {rows:?}"));
    assert!((points[hop].0 - 4.0).abs() < 0.1 && (points[hop].1 - 3.0).abs() < 0.1, "at (4, 3), where they cross now: {points:?}");
    assert!(near(points[0], begin) && near(points[points.len() - 1], end), "{points:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_figure_drawn_along_a_line_keeps_its_rows() {
    let style = r#"<Cell N="ShapeRouteStyle" V="16"/>"#;
    let section = |fill: u8, rows: &str| format!(r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="{fill}"/>{rows}</Section>"#);
    let row = |kind: &str, ix: u32, x: &str, y: &str| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" {x}/><Cell N="Y" {y}/></Row>"#);
    let v = |n: f64| format!(r#"V="{n}""#);
    // A block arrow: a closed, filled outline.
    let arrow = section(
        0,
        &[("MoveTo", 0.0, -0.1), ("LineTo", 1.7, -0.1), ("LineTo", 2.0, 0.0), ("LineTo", 1.7, 0.1), ("LineTo", 0.0, 0.1), ("LineTo", 0.0, -0.1)]
            .iter()
            .zip(1..)
            .map(|((kind, x, y), ix)| row(kind, ix, &v(*x), &v(*y)))
            .collect::<String>(),
    );
    // Rows that are formulas of the width and the height.
    let formulas = section(
        1,
        &[
            row("MoveTo", 1, r#"V="0" F="Width*0""#, r#"V="0" F="Height*0""#),
            row("LineTo", 2, r#"V="1" F="Width*0.5""#, r#"V="1.75" F="Height*0.5+0.25IN""#),
            row("LineTo", 3, r#"V="2" F="Width*1""#, r#"V="3" F="Height*1""#),
        ]
        .concat(),
    );
    // Rows that are shares of the box.
    let shares =
        section(1, &[row("RelMoveTo", 1, &v(0.0), &v(0.0)), row("RelLineTo", 2, &v(0.5), &v(1.0)), row("RelLineTo", 3, &v(1.0), &v(1.0))].concat());
    // One number among formulas of the box, as a master of a line has them: the box is its ends', so the line is its master's.
    let level = section(
        1,
        &[row("MoveTo", 1, &v(0.0), r#"V="1.5" F="Height*0.5""#), row("LineTo", 2, r#"V="2" F="Width""#, r#"V="1.5" F="Height*0.5""#)].concat(),
    );
    // A second stroke that does not name the first.
    let two = format!(
        "{}{}",
        section(1, &[row("MoveTo", 1, &v(0.0), &v(0.0)), row("LineTo", 2, &v(2.0), &v(3.0))].concat()),
        r#"<Section N="Geometry" IX="1"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0.1"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="3.1"/></Row></Section>"#
    );
    let figures =
        [("a block arrow", &arrow), ("formulas", &formulas), ("shares of the box", &shares), ("a master's line", &level), ("two strokes", &two)];
    for (what, rows) in figures {
        let dir = Dir::new();
        let mut s = opened(&dir, &[A, B], &[across(20).cells(style).rows(rows)]);
        let was = (rows_of(doc(&s), 20, 0), rows_of(doc(&s), 20, 1));
        move_by(&mut s, &[11], (1.0, -0.5));
        assert_eq!((rows_of(doc(&s), 20, 0), rows_of(doc(&s), 20, 1)), was, "{what} keeps its rows");
    }
    // A thickness of its own: a height that no end makes, round a path that does not run level.
    let dir = Dir::new();
    let dimension = section(
        1,
        &[("MoveTo", 0.0, 0.25), ("LineTo", 0.0, 0.5), ("LineTo", 2.0, 0.5), ("LineTo", 2.0, 0.25)]
            .iter()
            .zip(1..)
            .map(|((kind, x, y), ix)| row(kind, ix, &v(*x), &v(*y)))
            .collect::<String>(),
    );
    let mut own = across(20).rows(&dimension);
    own.end = (5.0, 2.0);
    own.glue = [Glue::Point(10, 0), Glue::Point(11, 1)];
    own.frame = Frame::Level(0.25);
    let mut s = opened(&dir, &[A, (11, (6.0, 2.0))], &[own]);
    let was = rows_of(doc(&s), 20, 0);
    move_by(&mut s, &[11], (0.0, 1.0));
    assert_eq!(rows_of(doc(&s), 20, 0), was, "a figure with a height of its own keeps its rows");
    assert_eq!(formula_of(doc(&s), 20, "Height").as_deref(), Some("GUARD(0.25DL)"), "and its height");
    // Members that draw the line, and no stroke of the group's own.
    let dir = Dir::new();
    let mut group = across(20);
    group.attrs = r#" Type="Group""#.to_owned();
    group.rows = Some(format!("<Shapes>{}</Shapes>", label(30, r#"V="1""#, r#"V="1""#)));
    let mut s = opened(&dir, &[A, B], &[group]);
    move_by(&mut s, &[11], (1.0, -0.5));
    assert!(rows_of(doc(&s), 20, 0).is_empty(), "a figure its members draw is given no path");
    assert_eq!((num(doc(&s), 30, "PinX"), num(doc(&s), 30, "PinY")), (1.0, 1.0));
}

#[test]
fn a_line_nobody_moved_and_a_line_carried_by_both_its_shapes_keep_their_rows() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[A, B, (12, (10.0, 10.0))], &[across(20)]);
    let was = rows_of(doc(&s), 20, 0);
    move_by(&mut s, &[12], (1.0, 1.0));
    assert_eq!(rows_of(doc(&s), 20, 0), was, "another shape moved");
    move_by(&mut s, &[10, 11], (1.0, 1.0));
    assert_eq!(rows_of(doc(&s), 20, 0), was, "both shapes moved as one");
    assert_line(doc(&s), 20, (4.0, 3.0), (6.0, 6.0), "carried");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn undo_redo_and_saving_keep_the_line() {
    let dir = Dir::new();
    let level = Wire::new(21, (3.0, 2.0), (5.0, 2.0), [Glue::Point(10, 0), Glue::Point(13, 1)]).frame(Frame::Level(0.25));
    let mut s = opened(&dir, &[A, B, (13, (6.0, 2.0))], &[across(20), level]);
    let read = doc(&s).clone();
    move_by(&mut s, &[10], (0.5, -1.0));
    let moved = doc(&s).clone();
    assert_line(doc(&s), 20, (3.5, 1.0), (5.0, 5.0), "moved");
    assert_line(doc(&s), 21, (3.5, 1.0), (5.0, 2.0), "the level one too");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &read, "one undo takes the move, the lines and the heights");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &moved);
    run(&mut s, "file.save", json!({}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("in.vsdx")}));
    assert_line(doc(&back), 20, (3.5, 1.0), (5.0, 5.0), "opened again");
    assert_line(doc(&back), 21, (3.5, 1.0), (5.0, 2.0), "the level one opened again");
    assert_eq!(formula_of(doc(&back), 21, "Height").as_deref(), Some("GUARD(EndY-BeginY)"));
    move_by(&mut back, &[10], (-0.5, 1.0));
    assert_line(doc(&back), 20, (3.0, 2.0), (5.0, 5.0), "moved after opening again");
    assert_line(doc(&back), 21, (3.0, 2.0), (5.0, 2.0), "the level one");
    assert_eq!(check_session(&back), Ok(()));
}
