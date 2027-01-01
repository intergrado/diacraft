//! **A connector dropped from a stencil's master follows the page's curved lines, and its route cells come back from every format**: a Network Link and a
//! report line of an organization chart on a curved page, the same values and route in `.diacraft`, `.vsdx` and `.odg`, and a connector of an older drawing keeps its own
//! two route cells when opened and saved again.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{PathStyle, connector_path, connector_style};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::box_master;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// A route of a `.odg` writes centimetres to a few decimals; this is near enough for the same corners.
const NEAR: f64 = 1.0e-3;

/// The connector masters of the saved drawing and the two route values each writes.
const SAVED: [(&str, &str, f64, f64); 5] = [
    ("orgchart-shaded", "orgchart-shaded.dynamic-connector", 3.0, 0.0),
    ("network", "network.link", 1.0, 0.0),
    ("tqm", "tqm.result", 5.0, 0.0),
    ("crows-foot", "crows-foot.relationship", 0.0, 0.0),
    ("uml-class", "uml-class.note-link", 2.0, 0.0),
];

/// The rows of a connector from (3, 2) to (7, 5), in its own upright frame of 4 by 3: a way with a level, an upright and a level leg.
const BENT: &str = r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="3"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="4"/><Cell N="Y" V="3"/></Row>"#;

type P = (f64, f64);

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR
}

/// A drawing with one connector of each of [`SAVED`] between two boxes, and the connectors' ids.
fn saved_wires() -> (Session, Vec<u32>) {
    let mut s = blank_session();
    let wires = SAVED
        .iter()
        .enumerate()
        .map(|(row, (stencil, master, ..))| {
            let y = 1.0 + f64::from(u32::try_from(row).unwrap());
            let a = drop_shape(&mut s, "rectangle", 2.0, y);
            let b = drop_shape(&mut s, "rectangle", 8.0, y);
            id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}, "page": 1, "stencil": stencil, "master": master})))
        })
        .collect();
    (s, wires)
}

/// The first page of `d` and the `ID`s of its connectors, bottom of the order first. A reopened `.odg` numbers its pages from 0 and may give its shapes other `ID`s.
fn connectors_of(d: &Document) -> (u32, Vec<u32>) {
    let page = d.pages.get(0).expect("a page");
    (page.id, page.shapes.iter().map(|shape| shape.id).filter(|id| connector_path(d, page.id, *id).is_some()).collect())
}

/// The number the cell `name` of shape `id` of page `page` reads, through its master too.
fn number(d: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("shape {id} of page {page}")));
    Resolver::new(d).resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number())
}

/// The route corners of connector `id` of page `page`.
fn corners(d: &Document, page: u32, id: u32) -> Vec<P> {
    connector_path(d, page, id).unwrap_or_else(|| panic!("connector {id} has a path")).points
}

#[test]
fn a_network_link_and_a_report_line_are_curved_on_a_page_whose_connectors_are_curved() {
    for look in ["orgchart", "orgchart-shaded"] {
        let mut s = blank_session();
        run(&mut s, "page.set_routing", json!({"appearance": "curved", "page": 1}));
        let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 7.0), drop_shape(&mut s, "rectangle", 8.0, 7.0));
        let link = id_of(&run(
            &mut s,
            "connector.add",
            json!({"from": {"id": a}, "to": {"id": b}, "page": 1, "stencil": "network", "master": "network.link"}),
        ));
        let boss = id_of(&run(&mut s, "shape.drop", json!({"master": format!("{look}.executive"), "stencil": look, "page": 1, "x": 4.0, "y": 5.5})));
        let report = id_of(&run(&mut s, "shape.drop", json!({"master": format!("{look}.manager"), "stencil": look, "page": 1, "x": 4.0, "y": 2.5})));
        let line = id_of(&run(
            &mut s,
            "connector.add",
            json!({"from": {"id": boss}, "to": {"id": report}, "page": 1, "stencil": look, "master": format!("{look}.dynamic-connector")}),
        ));
        let d = doc(&s);
        assert_eq!(connector_style(d, 1, link).unwrap().draws, PathStyle::Curved, "{look}: Network Link on a curved page");
        assert_eq!(connector_style(d, 1, line).unwrap().draws, PathStyle::Curved, "{look}: report line on a curved page");
    }
}

#[test]
fn the_route_values_and_the_way_of_every_saved_connector_come_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, wires) = saved_wires();
        let before: Vec<(PathStyle, Vec<P>)> = {
            let d = doc(&s);
            wires
                .iter()
                .map(|&id| {
                    let path = connector_path(d, 1, id).unwrap_or_else(|| panic!("{ext}: connector {id} has a path"));
                    (path.style, path.points)
                })
                .collect()
        };
        let dir = Dir::new();
        let path = dir.path(&format!("routes.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let d = doc(&back);
        let (page, found) = connectors_of(d);
        assert_eq!(found.len(), SAVED.len(), "{ext}: the connectors of the saved drawing");
        for ((id, &(stencil, master, style, extension)), (drew, points)) in found.into_iter().zip(&SAVED).zip(&before) {
            let cells = (number(d, page, id, "ShapeRouteStyle").unwrap_or(0.0), number(d, page, id, "ConLineRouteExt").unwrap_or(0.0));
            assert_eq!(cells, (style, extension), "{ext} {stencil} {master}: the route cells");
            let now = connector_path(d, page, id).unwrap_or_else(|| panic!("{ext} {master}: a path after opening"));
            assert_eq!(now.style, *drew, "{ext} {master}: what it draws");
            assert!(
                now.points.len() == points.len() && now.points.iter().zip(points).all(|(a, b)| near(*a, *b)),
                "{ext} {master}: got {:?}, want {points:?}",
                now.points
            );
        }
    }
}

/// A drawing an earlier release saved: a connector whose own cells say right angle and the straight-lined appearance, between two boxes.
fn old_drawing() -> (Session, Dir) {
    let boxes = [(1, 2.0, 2.0), (2, 8.0, 5.0)]
        .map(|(id, x, y)| shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#)))
        .concat();
    let end_of = |to: u32, ix: u32| format!("PAR(PNT(Sheet.{to}!Connections.X{ix},Sheet.{to}!Connections.Y{ix}))");
    let (begin, end) = (end_of(1, 1), end_of(2, 2));
    let wire = shape(
        3,
        &format!(
            r#"<Cell N="BeginX" V="3" F="{begin}"/><Cell N="BeginY" V="2" F="{begin}"/><Cell N="EndX" V="7" F="{end}"/><Cell N="EndY" V="5" F="{end}"/>
<Cell N="PinX" V="5" F="GUARD((BeginX+EndX)*0.5)"/><Cell N="PinY" V="3.5" F="GUARD((BeginY+EndY)*0.5)"/><Cell N="Width" V="4" F="GUARD(EndX-BeginX)"/>
<Cell N="Height" V="3" F="GUARD(EndY-BeginY)"/><Cell N="LocPinX" V="2" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="1.5" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0"/>
<Cell N="ObjType" V="2"/><Cell N="ShapeRouteStyle" V="1"/><Cell N="ConLineRouteExt" V="1"/><Cell N="LinePattern" V="1"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>{BENT}</Section>"#
        ),
    );
    let connects = r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>
<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="Connections.X2" ToPart="101"/>"#;
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#)
        .shapes(&format!("{boxes}{wire}"))
        .connects(connects);
    let dir = Dir::new();
    let path = dir.path("old.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    (s, dir)
}

#[test]
fn a_connector_of_an_older_drawing_keeps_its_own_route_cells_when_opened_and_saved_again() {
    let (mut s, dir) = old_drawing();
    let d = doc(&s);
    let was = corners(d, 1, 3);
    assert_eq!(
        (number(d, 1, 3, "ShapeRouteStyle"), number(d, 1, 3, "ConLineRouteExt")),
        (Some(1.0), Some(1.0)),
        "an older drawing's connector keeps its own cells"
    );
    for ext in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("kept.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let d = doc(&back);
        let (page, found) = connectors_of(d);
        assert_eq!(found.len(), 1, "{ext}: the one connector");
        let id = found[0];
        let cells = (number(d, page, id, "ShapeRouteStyle"), number(d, page, id, "ConLineRouteExt"));
        assert_eq!(cells, (Some(1.0), Some(1.0)), "{ext}: the cells it had");
        let now = corners(d, page, id);
        assert!(now.len() == was.len() && now.iter().zip(&was).all(|(a, b)| near(*a, *b)), "{ext}: got {now:?}, want {was:?}");
    }
}
