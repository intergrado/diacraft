//! A line that is no connector is never routed: when a box it is glued to moves, its cells follow and it draws what the formulas of its own path give. A connector
//! with the same path is routed again, and the lines that the readers of other formats make for their connectors are connectors.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::connect::connectors::connect_whole::reopened;
use crate::run;
use crate::support::native_common::Dir;

/// The frame of a line as wide as its ends are apart along x and as high as along y.
const LEVEL: &str = r#"<Cell N="PinX" V="3.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="4.8" F="(BeginY+EndY)/2"/><Cell N="Width" V="2" F="EndX-BeginX"/><Cell N="Height" V="-0.4" F="EndY-BeginY"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="-0.2" F="Height*0.5"/><Cell N="Angle" V="0"/>"#;

/// The frame of a line as long as its ends are apart, turned from the one to the other.
const TURNED: &str = r#"<Cell N="PinX" V="3.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="4.8" F="(BeginY+EndY)/2"/><Cell N="Width" V="2.039607805437114" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="1.019803902718557" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="-0.1973955598498808" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#;

const DRAWIO: &str = r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="a" value="A" vertex="1" parent="1"><mxGeometry x="40" y="40" width="80" height="40" as="geometry"/></mxCell><mxCell id="b" value="B" vertex="1" parent="1"><mxGeometry x="240" y="120" width="80" height="40" as="geometry"/></mxCell><mxCell id="e" edge="1" parent="1" source="a" target="b"><mxGeometry relative="1" as="geometry"/></mxCell></root></mxGraphModel>"#;

const BPMN: &str = r#"<?xml version="1.0" encoding="UTF-8"?><definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d" targetNamespace="urn:example"><process id="p"><startEvent id="a"/><task id="b" name="B"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process></definitions>"#;

const FODG: &str = r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:body><office:drawing><draw:page draw:name="p"><draw:rect draw:id="a" svg:x="1in" svg:y="1in" svg:width="1in" svg:height="1in"/><draw:rect draw:id="b" svg:x="4in" svg:y="2in" svg:width="1in" svg:height="1in"/><draw:connector draw:start-shape="a" draw:end-shape="b" svg:x1="2in" svg:y1="1.5in" svg:x2="4in" svg:y2="2.5in"/></draw:page></office:drawing></office:body></office:document>"#;

type Point = (f64, f64);

/// A box of 1 by 0.6 inches with its pin at (`x`, `y`) and one connection point, in the middle of the side `side` of its width.
fn side_box(x: f64, y: f64, side: f64) -> String {
    format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="1"/><Cell N="Height" V="0.6"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.3" F="Height*0.5"/><Section N="Connection"><Row IX="0"><Cell N="X" V="{side}" F="Width*{side}"/><Cell N="Y" V="0.3" F="Height*0.5"/></Row></Section>"#
    )
}

/// The end cells of a line from the point of box 1 at (2.5, 5) to that of box 2 at (4.5, 4.6).
fn glued_ends() -> String {
    let cell = |name: &str, value: f64, to: u32| {
        format!(r#"<Cell N="{name}" V="{value}" F="PAR(PNT(Sheet.{to}!Connections.X1,Sheet.{to}!Connections.Y1))"/>"#)
    };
    [cell("BeginX", 2.5, 1), cell("BeginY", 5.0, 1), cell("EndX", 4.5, 2), cell("EndY", 4.6, 2)].concat()
}

/// A `Geometry` section through `points`, each coordinate its formula where it has one, else its number. A formula is a share of the line's `Width` or `Height` as the drawing
/// opens, 2 and -0.4, and is saved with what it gives there.
fn path(points: &[(&str, &str)]) -> String {
    let cell = |name: &str, text: &str| match text.split_once('*') {
        Some((of, share)) => {
            let value = if of == "Width" { 2.0 } else { -0.4 } * share.parse::<f64>().unwrap();
            format!(r#"<Cell N="{name}" V="{value}" F="{text}"/>"#)
        }
        None => format!(r#"<Cell N="{name}" V="{text}"/>"#),
    };
    let rows: String = points
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            format!(r#"<Row T="{kind}" IX="{}">{}{}</Row>"#, i + 1, cell("X", x), cell("Y", y))
        })
        .collect();
    format!(r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>{rows}</Section>"#)
}

/// The five paths: straight to the end, a corner at the half, level legs of plain numbers, slanted pieces of plain numbers, and the last on the turned frame.
fn lines(more: &str) -> String {
    let straight = path(&[("0", "0"), ("Width*1", "Height*1")]);
    let shares = path(&[("0", "0"), ("Width*0.5", "0"), ("Width*0.5", "Height*1"), ("Width*1", "Height*1")]);
    let legs = path(&[("0", "0"), ("1", "0"), ("1", "-0.4"), ("2", "-0.4")]);
    let slanted = path(&[("0", "0"), ("0.6", "0.3"), ("1.2", "-0.7"), ("2", "-0.4")]);
    let turned = path(&[("0", "0"), ("0.612", "0.25"), ("1.428", "0.25"), ("2.04", "0")]);
    let frames = [(LEVEL, straight), (LEVEL, shares), (LEVEL, legs), (LEVEL, slanted), (TURNED, turned)];
    (3..).zip(frames).map(|(id, (frame, path))| shape(id, &format!("{}{frame}{more}{path}", glued_ends()))).collect()
}

/// The rows of the list that glue the ends of line `id` to boxes 1 and 2.
fn rows_of_line(id: u32) -> String {
    format!(
        r#"<Connect FromSheet="{id}" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/><Connect FromSheet="{id}" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="Connections.X1" ToPart="100"/>"#
    )
}

/// Boxes 1 and 2 and the shapes `more`, whose ids from 3 to `last` the list glues to both.
fn drawing(more: &str, last: u32) -> Vec<u8> {
    let shapes = [shape(1, &side_box(2.0, 5.0, 1.0)), shape(2, &side_box(5.0, 4.6, 0.0)), more.to_owned()].concat();
    let rows: String = (3..=last).map(rows_of_line).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes).connects(&rows)).build()
}

fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let path = dir.path("lines.vsdx");
    std::fs::write(&path, bytes).unwrap();
    reopened(&path)
}

fn document(s: &Session) -> &Document {
    s.document().unwrap()
}

fn sheet_of(d: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap())
}

/// What the cell `name` of shape `id` holds.
fn number(d: &Document, id: u32, name: &str) -> f64 {
    let found = Resolver::new(d).resolve(&sheet_of(d, id), &CellAddr::direct(name));
    found.and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

/// The points of the rows of shape `id`, in its frame.
fn points(d: &Document, id: u32) -> Vec<Point> {
    let res = Resolver::new(d);
    let rows = res.effective_rows(&sheet_of(d, id), &SectionKey::new("Geometry", Some(0))).unwrap_or_default();
    let at = |row: &diacraft_doc::EffectiveRow<'_>, name: &str| {
        row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
    };
    rows.iter().filter(|row| matches!(row.key, RowKey::Ix(_))).map(|row| (at(row, "X"), at(row, "Y"))).collect()
}

#[track_caller]
fn assert_points(got: &[Point], want: &[Point], what: &str) {
    let near = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6);
    assert!(near, "{what}: {got:?}, not {want:?}");
}

fn move_shape(s: &mut Session, id: u32, dx: f64, dy: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

/// The rows that the five lines have when their ends are `width` apart along x and `height` along y.
fn expected(width: f64, height: f64) -> [Vec<Point>; 5] {
    [
        vec![(0.0, 0.0), (width, height)],
        vec![(0.0, 0.0), (width / 2.0, 0.0), (width / 2.0, height), (width, height)],
        vec![(0.0, 0.0), (1.0, 0.0), (1.0, -0.4), (2.0, -0.4)],
        vec![(0.0, 0.0), (0.6, 0.3), (1.2, -0.7), (2.0, -0.4)],
        vec![(0.0, 0.0), (0.612, 0.25), (1.428, 0.25), (2.04, 0.0)],
    ]
}

#[track_caller]
fn assert_lines(d: &Document, width: f64, height: f64) {
    for (id, want) in (3..).zip(expected(width, height)) {
        assert_points(&points(d, id), &want, &format!("line {id}"));
    }
    assert!((number(d, 3, "Width") - width).abs() < 1.0e-6 && (number(d, 3, "Height") - height).abs() < 1.0e-6);
    assert!((number(d, 7, "Width") - width.hypot(height)).abs() < 1.0e-6, "the turned line is as long as its ends are apart");
    assert!((number(d, 7, "Angle") - height.atan2(width)).abs() < 1.0e-6, "and turned from the one to the other");
}

#[test]
fn a_plain_line_draws_what_its_formulas_give_when_its_boxes_move() {
    let dir = Dir::new();
    let mut s = opened(&dir, &drawing(&lines(""), 7));
    move_shape(&mut s, 2, 1.0, 0.0);
    assert_lines(document(&s), 3.0, -0.4);
    move_shape(&mut s, 1, 0.0, 1.0);
    assert_lines(document(&s), 3.0, -1.4);
    let saved = dir.path("moved.vsdx");
    run(&mut s, "file.save_as", json!({ "path": saved }));
    assert_lines(document(&reopened(&saved)), 3.0, -1.4);
}

#[test]
fn a_connector_with_the_same_path_is_routed_again() {
    let dir = Dir::new();
    let mut s = opened(&dir, &drawing(&lines(r#"<Cell N="ObjType" V="2"/>"#), 7));
    move_shape(&mut s, 2, 1.0, 0.0);
    for id in 3..7 {
        let way = points(document(&s), id);
        assert!(way.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-6 || (leg[0].1 - leg[1].1).abs() < 1.0e-6), "{id}: {way:?}");
        let end = *way.last().unwrap();
        assert!((end.0 - 3.0).abs() < 1.0e-6 && (end.1 + 0.4).abs() < 1.0e-6, "{id} ends on the box: {way:?}");
    }
}

#[test]
fn a_plain_line_with_no_path_follows_its_boxes() {
    let dir = Dir::new();
    let mut s = opened(&dir, &drawing(&shape(3, &format!("{}{LEVEL}", glued_ends())), 3));
    move_shape(&mut s, 2, 1.0, 0.0);
    let d = document(&s);
    assert!((number(d, 3, "EndX") - 5.5).abs() < 1.0e-6 && (number(d, 3, "Width") - 3.0).abs() < 1.0e-6);
    assert_points(&points(d, 3), &[], "no path is written");
}

#[test]
fn two_thousand_plain_lines_follow_a_box_and_keep_their_rows() {
    let dir = Dir::new();
    let legs = path(&[("0", "0"), ("1", "0"), ("1", "-0.4"), ("2", "-0.4")]);
    let many: String = (3..2003).map(|id| shape(id, &format!("{}{LEVEL}{legs}", glued_ends()))).collect();
    let mut s = opened(&dir, &drawing(&many, 2002));
    move_shape(&mut s, 2, 1.0, 0.0);
    let d = document(&s);
    for id in [3, 1000, 2002] {
        assert!((number(d, id, "EndX") - 5.5).abs() < 1.0e-6, "line {id} followed");
        assert_points(&points(d, id), &expected(3.0, -0.4)[2], "and kept its rows");
    }
}

/// Every line of page 1 that the list glues is a connector: it holds the route marker or `ObjType` 2.
#[track_caller]
fn assert_glued_lines_are_connectors(d: &Document, what: &str) {
    let page = d.pages.get(0).unwrap();
    let res = Resolver::new(d);
    let marker = CellAddr::in_row("User", None, RowKey::name("DiaCraftRoute"), "Value");
    let ends: Vec<u32> = page.connects.iter().filter(|c| c.is_an_end()).map(|c| c.from_sheet).collect();
    assert!(!ends.is_empty(), "{what}: the reader glues its connector");
    for id in ends {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page.id), id).unwrap());
        let routed = res.resolve(&sheet, &marker).is_some_and(|found| found.value.cell.is_some() || found.formula.cell.is_some());
        let kind = res.resolve(&sheet, &CellAddr::direct("ObjType")).and_then(|found| found.value.cell?.value.as_ref()?.number());
        assert!(routed || kind == Some(2.0), "{what}: line {id} is a connector");
    }
}

#[test]
fn the_lines_that_other_formats_give_for_their_connectors_are_connectors() {
    let dir = Dir::new();
    let files = [("a.drawio", DRAWIO), ("a.bpmn", BPMN), ("a.mmd", "flowchart LR\n  A --> B\n"), ("a.fodg", FODG)];
    for (name, text) in files {
        let path = dir.path(name);
        std::fs::write(&path, text).unwrap();
        assert_glued_lines_are_connectors(document(&reopened(&path)), name);
    }
}
