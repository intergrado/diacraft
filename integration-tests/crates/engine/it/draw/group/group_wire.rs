//! **A line that is a group is drawn by its member and takes no path of its own**. The group holds the two ends and the size, a member draws the line by formulas on them, and
//! the group has no `Geometry` section, its own or its master's: the member follows the glued ends. A group or a line with no members and no path that says it is routed (`ObjType` 2) is
//! routed, and the path they are given is open and unfilled.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, geometry, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master};
use crate::run;

/// The page: 12 by 12 inches.
const PAGE: &str = r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#;

/// Line 3 begins on the right point of box 1, at (2, 8), and ends on the top point of box 2, at (5, 5). Box 2 then moves 0.8 in right and 0.6 in up.
const BEGIN: P = (3.0, 8.0);
const END: P = (5.0, 5.5);
const MOVED_END: P = (5.8, 6.1);

const CONNECTS: &str = concat!(
    r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>"#,
    r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="Connections.X3" ToPart="102"/>"#,
);

/// What makes a group say that it is routed.
const ROUTED: &str = r#"<Cell N="ObjType" V="2"/>"#;

type P = (f64, f64);

/// The master of the line: group 5 with the two ends and the size, and member 6 that draws the line to the right and then down.
fn link_master() -> String {
    let member = shape(
        6,
        concat!(
            r#"<Cell N="PinX" V="0" F="GUARD(0)"/><Cell N="PinY" V="0" F="GUARD(0)"/><Cell N="Width" V="3" F="GUARD(Sheet.5!Width)"/><Cell N="Height" V="-3" F="GUARD(Sheet.5!Height)"/>"#,
            r#"<Cell N="LocPinX" V="0" F="GUARD(0)"/><Cell N="LocPinY" V="0" F="GUARD(0)"/><Cell N="LinePattern" V="1"/><Cell N="EndArrow" V="4"/>"#,
            r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Cell N="NoLine" V="0"/><Cell N="NoShow" V="0"/>"#,
            r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0" F="Height*0"/></Row>"#,
            r#"<Row T="LineTo" IX="2"><Cell N="X" V="3" F="Width*1"/><Cell N="Y" V="0" F="Height*0"/></Row>"#,
            r#"<Row T="LineTo" IX="3"><Cell N="X" V="3" F="Width*1"/><Cell N="Y" V="-3" F="Height*1"/></Row></Section>"#,
        ),
    );
    let cells = concat!(
        r#"<Cell N="PinX" V="1.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="1.5" F="(BeginY+EndY)/2"/><Cell N="Width" V="3" F="EndX-BeginX"/><Cell N="Height" V="-3" F="GUARD(EndY-BeginY)"/>"#,
        r#"<Cell N="LocPinX" V="1.5" F="Width*0.5"/><Cell N="LocPinY" V="-1.5" F="Height*0.5"/><Cell N="Angle" V="0"/><Cell N="BeginX" V="0"/><Cell N="BeginY" V="3"/>"#,
        r##"<Cell N="EndX" V="3"/><Cell N="EndY" V="0"/><Cell N="ObjType" V="8"/><Cell N="GlueType" V="2"/><Cell N="FillForegnd" V="#4672c4"/><Cell N="FillPattern" V="1"/>"##,
        r#"<Cell N="LinePattern" V="1"/><Cell N="EndArrow" V="4"/>"#,
    );
    shape_with(5, r#" Type="Group""#, &format!("{cells}<Shapes>{member}</Shapes>"))
}

/// The master of a line with no members and no path: its two ends and its frame.
fn bare_master() -> String {
    shape(
        4,
        concat!(
            r#"<Cell N="PinX" V="0.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="0" F="(BeginY+EndY)/2"/><Cell N="Width" V="1" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/>"#,
            r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#,
            r#"<Cell N="BeginX" V="0"/><Cell N="BeginY" V="0"/><Cell N="EndX" V="1"/><Cell N="EndY" V="0"/><Cell N="LinePattern" V="1"/><Cell N="FillPattern" V="1"/>"#,
        ),
    )
}

/// The end cells of line 3, with the formula of point glue on each.
fn ends() -> String {
    [("BeginX", BEGIN.0, 1, 1), ("BeginY", BEGIN.1, 1, 1), ("EndX", END.0, 2, 3), ("EndY", END.1, 2, 3)]
        .map(|(cell, v, target, n)| {
            format!(r#"<Cell N="{cell}" V="{v}" F="PAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}))"/>"#)
        })
        .concat()
}

/// The cells `(name, value)` as an instance holds what its master's formulas give.
fn inherited(cells: &[(&str, f64)]) -> String {
    cells.iter().map(|(name, v)| format!(r#"<Cell N="{name}" V="{v}" F="Inh"/>"#)).collect()
}

/// Line 3 as an instance of the group, with the cells `more`, and member 4 that stands for member 6.
fn group_line(more: &str) -> String {
    let (w, h) = (END.0 - BEGIN.0, END.1 - BEGIN.1);
    let frame = inherited(&[
        ("PinX", (BEGIN.0 + END.0) / 2.0),
        ("PinY", (BEGIN.1 + END.1) / 2.0),
        ("Width", w),
        ("Height", h),
        ("LocPinX", w / 2.0),
        ("LocPinY", h / 2.0),
    ]);
    let size = inherited(&[("Width", w), ("Height", h)]);
    let across = inherited(&[("X", w)]);
    let corner = inherited(&[("X", w), ("Y", h)]);
    let member = format!(
        r#"<Shape ID="4" MasterShape="6" Type="Shape">{size}<Section N="Geometry" IX="0"><Row T="LineTo" IX="2">{across}</Row><Row T="LineTo" IX="3">{corner}</Row></Section></Shape>"#
    );
    shape_with(3, r#" Type="Group" Master="7""#, &format!("{}{frame}{more}<Shapes>{member}</Shapes>", ends()))
}

/// Line 3 as an instance of the line with no members, a connector.
fn bare_line() -> String {
    let (dx, dy) = (END.0 - BEGIN.0, END.1 - BEGIN.1);
    let long = dx.hypot(dy);
    let frame = inherited(&[
        ("PinX", (BEGIN.0 + END.0) / 2.0),
        ("PinY", (BEGIN.1 + END.1) / 2.0),
        ("Width", long),
        ("LocPinX", long / 2.0),
        ("Angle", dy.atan2(dx)),
    ]);
    shape_with(3, r#" Master="9""#, &format!("{}{frame}{ROUTED}", ends()))
}

/// Boxes 1 and 2 and `line`, glued from 1 to 2, opened from a file.
fn opened(line: &str) -> (Session, Dir) {
    let boxed = |id: u32, x: f64, y: f64| shape_with(id, r#" Master="8""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#));
    let shapes = format!("{}{}{line}", boxed(1, 2.0, 8.0), boxed(2, 5.0, 5.0));
    let package = VsdxBuilder::new()
        .master(MasterSpec::new(7, "Group link").shapes(&link_master()))
        .master(MasterSpec::new(8, "Box").shapes(&box_master()))
        .master(MasterSpec::new(9, "Bare").shapes(&bare_master()))
        .page(PageSpec::new(1, "Page-1").sheet(PAGE).shapes(&shapes).connects(CONNECTS))
        .build();
    let dir = Dir::new();
    let path = dir.path("link.vsdx");
    std::fs::write(&path, package).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    (s, dir)
}

fn move_box(s: &mut Session) {
    run(s, "shape.move", json!({"ids": [2], "dx": MOVED_END.0 - END.0, "dy": MOVED_END.1 - END.1}));
}

fn sheet(d: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap())
}

/// The `Geometry` sections shape `id` has, its own and its master's.
fn paths(d: &Document, id: u32) -> Vec<SectionKey> {
    Resolver::new(d).effective_sections(&sheet(d, id), "Geometry").unwrap()
}

/// What `NoFill` of the `Geometry` section 0 of shape `id` says, `None` where it says nothing.
fn no_fill(d: &Document, id: u32) -> Option<f64> {
    let res = Resolver::new(d);
    let found = res.resolve(&sheet(d, id), &CellAddr::in_section("Geometry", Some(0), "NoFill"))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// The paths that the picture of the page draws.
fn drawn_paths(d: &Document) -> usize {
    let svg = diacraft_svg::export_page(&mut diacraft_render::Renderer::new(), d, 1, &diacraft_svg::SvgOptions::default()).unwrap();
    String::from_utf8(svg.bytes).unwrap().matches("<path").count()
}

#[track_caller]
fn assert_runs_between_the_ends(s: &Session) {
    let points = route(doc(s), 3);
    for (what, got, want) in [("begins", points.first(), BEGIN), ("ends", points.last(), MOVED_END)] {
        let got = got.copied().unwrap();
        assert!((got.0 - want.0).hypot(got.1 - want.1) < 1.0e-6, "the path {what} at {got:?}, not at {want:?}");
    }
}

#[test]
fn a_line_that_a_member_of_its_group_draws_takes_no_path_of_its_own_when_a_box_moves() {
    let (mut s, _dir) = opened(&group_line(""));
    let was = drawn_paths(doc(&s));
    move_box(&mut s);
    assert_eq!(paths(doc(&s), 3), Vec::new());
    let (w, h) = (MOVED_END.0 - BEGIN.0, MOVED_END.1 - BEGIN.1);
    let rows = geometry(doc(&s), 4);
    let want = [(0.0, 0.0), (w, 0.0), (w, h)];
    assert_eq!(rows.len(), want.len(), "{rows:?}");
    assert!(rows.iter().zip(want).all(|((_, x, y), (a, b))| (x - a).abs() < 1.0e-6 && (y - b).abs() < 1.0e-6), "{rows:?}");
    assert_eq!(drawn_paths(doc(&s)), was, "one line, and nothing filled beside it");
}

#[test]
fn a_group_that_says_it_is_routed_is_given_a_path_that_is_open_and_unfilled() {
    let (mut s, _dir) = opened(&group_line(ROUTED));
    move_box(&mut s);
    assert_eq!(no_fill(doc(&s), 3), Some(1.0));
    assert_runs_between_the_ends(&s);
}

#[test]
fn a_connector_with_no_members_and_no_path_is_routed_open_and_unfilled() {
    let (mut s, _dir) = opened(&bare_line());
    move_box(&mut s);
    assert_eq!(no_fill(doc(&s), 3), Some(1.0));
    assert_runs_between_the_ends(&s);
}

#[test]
fn no_command_that_routes_connectors_gives_a_group_that_draws_its_line_a_path() {
    let (mut s, _dir) = opened(&group_line(""));
    for (id, params) in [
        ("page.set_routing", json!({"page": 1, "style": "straight"})),
        ("connector.line_jumps", json!({"page": 1, "show": true, "style": 2})),
        ("page.relayout", json!({"page": 1, "style": "flowchart", "direction": "top_to_bottom"})),
    ] {
        run(&mut s, id, params);
        assert_eq!(paths(doc(&s), 3), Vec::new(), "{id}");
    }
    let refused = s.execute("connector.reset", &json!({"ids": [3]})).expect_err("it is no connector");
    assert!(refused.to_string().contains("not a connector"), "{refused}");
    assert_eq!(paths(doc(&s), 3), Vec::new());
}
