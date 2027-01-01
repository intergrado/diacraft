//! **A connector of a legacy XML drawing that has a start and an end and no path** (`docs/commands/file.md`): the open gives it the path DiaCraft makes for its kind between its ends,
//! and is no edit. The files are written here.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::run;
use crate::support::native_common::Dir;

/// What says that a shape is a connector.
pub(super) const DYNAMIC: &str = "<Misc><ObjType>2</ObjType></Misc>";
/// A path with no row.
pub(super) const EMPTY: &str = "<Geom IX='0'/>";
/// The ends of the connector between the two boxes of [`two_boxes`].
pub(super) const BEGIN: (f64, f64) = (3.0, 5.0);
pub(super) const END: (f64, f64) = (6.0, 2.0);
/// The `Connects` that name both boxes.
const NAMES_BOTH: &str = "<Connects><Connect FromSheet='3' FromCell='BeginX' FromPart='9' ToSheet='1' ToCell='PinX' ToPart='3'/>\
    <Connect FromSheet='3' FromCell='EndX' FromPart='12' ToSheet='2' ToCell='PinX' ToPart='3'/></Connects>";

pub(super) type Point = (f64, f64);

/// A box 2 wide and 1 high about `at`.
pub(super) fn a_box(id: u32, (x, y): Point) -> String {
    format!(
        "<Shape ID='{id}' Type='Shape'><XForm><PinX>{x}</PinX><PinY>{y}</PinY><Width>2</Width><Height>1</Height><LocPinX>1</LocPinX><LocPinY>0.5</LocPinY></XForm>\
         <Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X>2</X><Y>0</Y></LineTo><LineTo IX='3'><X>2</X><Y>1</Y></LineTo>\
         <LineTo IX='4'><X>0</X><Y>1</Y></LineTo><LineTo IX='5'><X>0</X><Y>0</Y></LineTo></Geom></Shape>"
    )
}

/// The boxes 1 and 2.
pub(super) fn two_boxes() -> String {
    a_box(1, (2.0, 5.0)) + &a_box(2, (7.0, 2.0))
}

/// The frame a writer gives a line from `b` to `e`: the box of its ends.
pub(super) fn frame(b: Point, e: Point) -> String {
    let (w, h) = (e.0 - b.0, e.1 - b.1);
    format!(
        "<XForm><PinX>{}</PinX><PinY>{}</PinY><Width>{w}</Width><Height>{h}</Height><LocPinX>{}</LocPinX><LocPinY>{}</LocPinY></XForm>",
        (b.0 + e.0) / 2.0,
        (b.1 + e.1) / 2.0,
        w / 2.0,
        h / 2.0
    )
}

/// The frame a writer turns along the line from `b` to `e`.
fn turned_frame(b: Point, e: Point) -> String {
    let (dx, dy) = (e.0 - b.0, e.1 - b.1);
    let length = dx.hypot(dy);
    format!(
        "<XForm><PinX>{}</PinX><PinY>{}</PinY><Width>{length}</Width><Height>0</Height><LocPinX>{}</LocPinX><LocPinY>0</LocPinY><Angle>{}</Angle></XForm>",
        (b.0 + e.0) / 2.0,
        (b.1 + e.1) / 2.0,
        length / 2.0,
        dy.atan2(dx)
    )
}

pub(super) fn ends_of(b: Point, e: Point) -> String {
    format!("<XForm1D><BeginX>{}</BeginX><BeginY>{}</BeginY><EndX>{}</EndX><EndY>{}</EndY></XForm1D>", b.0, b.1, e.0, e.1)
}

/// The ends with the formulas that glue them to the boxes as a writer of the reference format would.
fn glued_ends() -> String {
    format!(
        "<XForm1D><BeginX F='_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)'>{}</BeginX><BeginY F='_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)'>{}</BeginY>\
         <EndX F='_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)'>{}</EndX><EndY F='_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)'>{}</EndY></XForm1D>\
         <Misc><BegTrigger F='_XFTRIGGER(Sheet.1!EventXFMod)'>2</BegTrigger><EndTrigger F='_XFTRIGGER(Sheet.2!EventXFMod)'>2</EndTrigger></Misc>",
        BEGIN.0, BEGIN.1, END.0, END.1
    )
}

/// A 1-D shape `id` from `b` to `e` with the frame of a box of its ends and `more` after it.
pub(super) fn line(id: u32, b: Point, e: Point, more: &str) -> String {
    format!("<Shape ID='{id}' Type='Shape'>{}{}{more}</Shape>", frame(b, e), ends_of(b, e))
}

/// The connector 3 between the two boxes, with `more` after its ends.
fn connector(more: &str) -> String {
    line(3, BEGIN, END, &format!("{DYNAMIC}{more}"))
}

/// A page of `shapes`, its sheet holding `sheet`, then `after` (its `Connects`).
pub(super) fn page_of(id: u32, sheet: &str, shapes: &str, after: &str) -> String {
    format!(
        "<Page ID='{id}' NameU='P{id}' Name='P{id}'><PageSheet><PageProps><PageWidth>10</PageWidth><PageHeight>7</PageHeight></PageProps>{sheet}</PageSheet>\
         <Shapes>{shapes}</Shapes>{after}</Page>"
    )
}

fn one_page(shapes: &str) -> String {
    document(&format!("<Pages>{}</Pages>", page_of(1, "", shapes, "")))
}

fn with_connector(more: &str) -> String {
    one_page(&(two_boxes() + &connector(more)))
}

pub(super) fn open(dir: &Dir, name: &str, xml: &str) -> (Session, Value) {
    let path = dir.write(name, xml.as_bytes());
    let mut s = Session::isolated();
    let reply = run(&mut s, "file.open", json!({"path": path}));
    (s, reply)
}

pub(super) fn drawing(s: &Session) -> &Document {
    s.document().unwrap()
}

fn shape_on(d: &Document, page: u32, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("page {page} has no shape {id}"))
}

/// What the cell `name` of the sheet holds, 0 for none.
fn cell(d: &Document, sheet: &SheetRef, name: &str) -> f64 {
    let res = Resolver::new(d);
    res.resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

pub(super) fn number(d: &Document, id: u32, name: &str) -> f64 {
    cell(d, &SheetRef::Shape(shape_on(d, 1, id)), name)
}

/// The rows of the first `Geometry` section of shape `id` of page `page`, as the merge of master and styles leaves them: (type, key, X, Y).
fn rows(d: &Document, page: u32, id: u32) -> Vec<(String, u32, f64, f64)> {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(shape_on(d, page, id));
    let found = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap_or_default();
    found
        .iter()
        .map(|row| {
            let at = |name: &str| {
                row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
            };
            let key = match row.key {
                diacraft_doc::RowKey::Ix(ix) => ix,
                diacraft_doc::RowKey::Name(_) => 0,
            };
            (row.row_type.as_deref().unwrap_or_default().to_owned(), key, at("X"), at("Y"))
        })
        .collect()
}

/// The points of the rows on the page, through the frame of the shape and of the groups it is in.
pub(super) fn path(d: &Document, page: u32, id: u32) -> Vec<Point> {
    let at = shape_on(d, page, id);
    let frames: Vec<SheetRef> =
        (1..=at.path.len()).rev().map(|k| SheetRef::Shape(ShapeRef { owner: at.owner, path: at.path[..k].to_vec() })).collect();
    rows(d, page, id)
        .iter()
        .map(|(_, _, x, y)| {
            frames.iter().fold((*x, *y), |p, sheet| {
                let n = |name: &str| cell(d, sheet, name);
                let (mut u, mut v) = (p.0 - n("LocPinX"), p.1 - n("LocPinY"));
                u = if n("FlipX") != 0.0 { -u } else { u };
                v = if n("FlipY") != 0.0 { -v } else { v };
                let (sn, cs) = n("Angle").sin_cos();
                (n("PinX") + u * cs - v * sn, n("PinY") + u * sn + v * cs)
            })
        })
        .collect()
}

#[track_caller]
pub(super) fn assert_near(a: Point, b: Point, what: &str) {
    assert!((a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3, "{what}: {a:?} is not {b:?}");
}

/// The path runs from `begin` to `end`.
#[track_caller]
fn assert_joins(points: &[Point], begin: Point, end: Point, what: &str) {
    assert!(points.len() > 1, "{what}: no path: {points:?}");
    assert_near(points[0], begin, &format!("{what}: the begin of {points:?}"));
    assert_near(points[points.len() - 1], end, &format!("{what}: the end of {points:?}"));
}

/// The path runs from `begin` to `end` and bends at right angles.
#[track_caller]
pub(super) fn assert_bent(points: &[Point], begin: Point, end: Point, what: &str) {
    assert_joins(points, begin, end, what);
    assert!(points.len() > 2, "{what}: straight: {points:?}");
    for leg in points.windows(2) {
        assert!((leg[0].0 - leg[1].0).abs() < 1.0e-6 || (leg[0].1 - leg[1].1).abs() < 1.0e-6, "{what}: a slanted leg in {points:?}");
    }
}

/// Every connector of the kind is drawn: with no row, with no section, with a section of a `MoveTo` alone, with the boxes named, with glue formulas and with an arrowhead.
#[test]
fn a_connector_with_no_path_is_drawn_with_right_angles() {
    let only_a_move = "<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo></Geom>";
    let arrow = format!("{EMPTY}<Line><EndArrow>4</EndArrow></Line>");
    let cases: [(&str, String); 6] = [
        ("an empty Geom", with_connector(EMPTY)),
        ("no Geom", with_connector("")),
        ("a MoveTo alone", with_connector(only_a_move)),
        ("Connects", document(&format!("<Pages>{}</Pages>", page_of(1, "", &(two_boxes() + &connector(EMPTY)), NAMES_BOTH)))),
        (
            "glue formulas",
            one_page(&(two_boxes() + &format!("<Shape ID='3' Type='Shape'>{}{}{DYNAMIC}{EMPTY}</Shape>", frame(BEGIN, END), glued_ends()))),
        ),
        ("an arrowhead", with_connector(&arrow)),
    ];
    for (what, xml) in cases {
        let dir = Dir::new();
        let (s, reply) = open(&dir, "a.vdx", &xml);
        let d = drawing(&s);
        assert_bent(&path(d, 1, 3), BEGIN, END, what);
        let keys: Vec<u32> = rows(d, 1, 3).iter().map(|row| row.1).collect();
        assert_eq!(keys, (1..=u32::try_from(keys.len()).unwrap()).collect::<Vec<_>>(), "{what}: the rows are numbered from 1");
        let ends = [number(d, 3, "BeginX"), number(d, 3, "BeginY"), number(d, 3, "EndX"), number(d, 3, "EndY")];
        assert_eq!(ends, [BEGIN.0, BEGIN.1, END.0, END.1], "{what}: the ends are where the file has them");
        assert_eq!(number(d, 3, "EndArrow"), if what == "an arrowhead" { 4.0 } else { 0.0 }, "{what}");
        assert_eq!(reply["history"], json!({"undo": 0, "redo": 0}), "{what}");
        assert!(!s.is_dirty() && s.source().is_none(), "{what}");
        assert_eq!(reply["imported"]["routed"], json!(0), "{what}");
        // The ends that a list of `Connects` glues are counted as for any connector (`vdx_glue_unset`), and the path adds no word.
        let notes = reply["imported"]["notes"].as_array().unwrap();
        let classes: Vec<&str> = notes.iter().map(|note| note["class"].as_str().unwrap()).collect();
        assert_eq!(classes, if what == "Connects" { vec!["vdx_glue_unset"] } else { Vec::new() }, "{what}");
    }
}

/// What is drawn of the page shows the connector: a path more than without it.
#[test]
fn the_picture_of_the_page_shows_the_connector() {
    let paths = |xml: &str| {
        let dir = Dir::new();
        let (mut s, _) = open(&dir, "a.vdx", xml);
        run(&mut s, "file.export", json!({"path": dir.path("a.svg")}));
        String::from_utf8(dir.read("a.svg")).unwrap().matches("<path").count()
    };
    assert!(paths(&with_connector(EMPTY)) > paths(&one_page(&two_boxes())));
}

/// The kind of the path is the connector's own `ShapeRouteStyle`, else the page's `RouteStyle`, and `ConLineRouteExt` 2 draws it curved.
#[test]
fn the_style_of_the_connector_and_of_the_page_says_the_kind_of_the_path() {
    let straight = "<Layout><ShapeRouteStyle>2</ShapeRouteStyle></Layout>";
    let angled = "<Layout><ShapeRouteStyle>1</ShapeRouteStyle></Layout>";
    let curved = "<Layout><ConLineRouteExt>2</ConLineRouteExt></Layout>";
    let straight_page = "<PageLayout><RouteStyle>2</RouteStyle></PageLayout>";
    let open_one = |sheet: &str, more: &str| {
        let xml = document(&format!("<Pages>{}</Pages>", page_of(1, sheet, &(two_boxes() + &connector(more)), "")));
        let dir = Dir::new();
        let (s, _) = open(&dir, "a.vdx", &xml);
        let d = drawing(&s);
        (path(d, 1, 3), rows(d, 1, 3).into_iter().map(|row| row.0).collect::<Vec<_>>())
    };
    for (what, sheet, more) in [("its own straight", "", straight), ("the page's straight", straight_page, "")] {
        let (points, kinds) = open_one(sheet, more);
        assert_eq!(kinds, ["MoveTo", "LineTo"], "{what}");
        assert_joins(&points, BEGIN, END, what);
    }
    let (points, _) = open_one(straight_page, angled);
    assert_bent(&points, BEGIN, END, "its own right-angled on a straight page");
    let (_, kinds) = open_one("", curved);
    assert!(kinds.iter().any(|kind| kind != "MoveTo" && kind != "LineTo"), "a curve: {kinds:?}");
}

/// A connector that has a path keeps its rows, and a 1-D shape that is no connector, and a connector hidden on purpose, stay without one.
#[test]
fn a_connector_with_a_path_and_what_is_no_connector_stay_as_they_are() {
    let own = "<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X>3</X><Y>-3</Y></LineTo></Geom>";
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &with_connector(own));
    assert_eq!(rows(drawing(&s), 1, 3), [("MoveTo".to_owned(), 1, 0.0, 0.0), ("LineTo".to_owned(), 2, 3.0, -3.0)]);
    let cases = [
        ("a line of ObjType 1", line(3, BEGIN, END, &format!("<Misc><ObjType>1</ObjType></Misc>{EMPTY}"))),
        ("a line of ObjType 4", line(3, BEGIN, END, &format!("<Misc><ObjType>4</ObjType></Misc>{EMPTY}"))),
        ("a line of ObjType 6", line(3, BEGIN, END, &format!("<Misc><ObjType>6</ObjType></Misc>{EMPTY}"))),
        ("a line of no ObjType", line(3, BEGIN, END, EMPTY)),
        ("a line with no Geom", line(3, BEGIN, END, "")),
        ("NoShow", connector("<Geom IX='0'><NoShow>1</NoShow></Geom>")),
        ("NoLine", connector("<Geom IX='0'><NoLine>1</NoLine></Geom>")),
    ];
    for (what, shape) in cases {
        let dir = Dir::new();
        let (s, _) = open(&dir, "a.vdx", &one_page(&(two_boxes() + &shape)));
        assert_eq!(rows(drawing(&s), 1, 3), [], "{what}");
    }
}

/// A connector has the flag 2 in its `ObjType` and not 4: 10 is one as 2 is.
#[test]
fn a_connector_of_a_sum_of_flags_is_drawn() {
    let shape = line(3, BEGIN, END, &format!("<Misc><ObjType>10</ObjType></Misc>{EMPTY}"));
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &one_page(&(two_boxes() + &shape)));
    assert_bent(&path(drawing(&s), 1, 3), BEGIN, END, "ObjType 10");
}

/// A path is a line and no area: a shape with a fill and an arrowhead gets `NoFill` 1, routed or straight, and both are so in a saved `.vsdx`.
#[test]
fn the_path_has_no_fill_also_on_a_shape_with_a_fill() {
    let filled = "<Line><EndArrow>4</EndArrow></Line><Fill><FillPattern>1</FillPattern></Fill>";
    let locked = "<Layer IX='0'><Name>L</Name><Lock>1</Lock></Layer>";
    let on_the_layer = format!("{filled}<LayerMem><LayerMember>0</LayerMember></LayerMem>");
    let cases = [
        ("routed", with_connector(&format!("{EMPTY}{filled}"))),
        ("routed, the file says a fill of the path", with_connector(&format!("<Geom IX='0'><NoFill>0</NoFill></Geom>{filled}"))),
        ("straight", document(&format!("<Pages>{}</Pages>", page_of(1, locked, &(two_boxes() + &connector(&format!("{EMPTY}{on_the_layer}"))), "")))),
    ];
    for (what, xml) in cases {
        let dir = Dir::new();
        let (mut s, _) = open(&dir, "a.vdx", &xml);
        let saved = dir.path("a.vsdx");
        run(&mut s, "file.save_as", json!({"path": saved}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": saved}));
        for (when, d) in [("as opened", drawing(&s)), ("saved and opened again", drawing(&again))] {
            let sheet = SheetRef::Shape(shape_on(d, 1, 3));
            let res = Resolver::new(d);
            let no_fill = res.resolve(&sheet, &CellAddr::in_section("Geometry", Some(0), "NoFill"));
            let no_fill = no_fill.and_then(|found| found.value.cell?.value.as_ref()?.number());
            assert_eq!(no_fill, Some(1.0), "{what}, {when}");
            assert_eq!(number(d, 3, "EndArrow"), 4.0, "{what}, {when}");
        }
    }
}

/// The kind and the path come from the master as from the shape itself.
#[test]
fn a_master_says_the_kind_and_the_path() {
    let master = |geom: &str| {
        format!(
            "<Masters><Master ID='4' NameU='Dyn' Name='Dyn'><Shapes><Shape ID='5' Type='Shape'>{}{}{DYNAMIC}{geom}</Shape></Shapes></Master></Masters>",
            frame(BEGIN, END),
            ends_of(BEGIN, END)
        )
    };
    let instance = format!("<Shape ID='3' Master='4' Type='Shape'>{}{}</Shape>", frame(BEGIN, END), ends_of(BEGIN, END));
    let page = format!("<Pages>{}</Pages>", page_of(1, "", &(two_boxes() + &instance), ""));
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &document(&format!("{}{page}", master(EMPTY))));
    assert_bent(&path(drawing(&s), 1, 3), BEGIN, END, "an instance of a master with no path");
    let own = "<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X>3</X><Y>-3</Y></LineTo></Geom>";
    let (s, _) = open(&dir, "a.vdx", &document(&format!("{}{page}", master(own))));
    assert_eq!(path(drawing(&s), 1, 3), [BEGIN, END], "the master's path is kept");
}

/// Whatever the frame and the ends are, the path runs from the begin to the end on the page.
#[test]
fn the_path_runs_between_the_ends_whatever_the_frame_says() {
    let turned = |b: Point, e: Point| format!("<Shape ID='3' Type='Shape'>{}{}{DYNAMIC}{EMPTY}</Shape>", turned_frame(b, e), ends_of(b, e));
    for (what, b, e, shape) in [
        ("an end left of and above its begin", END, BEGIN, line(3, END, BEGIN, &format!("{DYNAMIC}{EMPTY}"))),
        ("a frame turned as a line's", BEGIN, END, turned(BEGIN, END)),
        ("a frame turned, the other way about", END, BEGIN, turned(END, BEGIN)),
        ("begin and end at one place", (4.0, 4.0), (4.0, 4.0), line(3, (4.0, 4.0), (4.0, 4.0), &format!("{DYNAMIC}{EMPTY}"))),
    ] {
        let dir = Dir::new();
        let (s, _) = open(&dir, "a.vdx", &one_page(&(two_boxes() + &shape)));
        assert_joins(&path(drawing(&s), 1, 3), b, e, what);
    }
}

/// A long level or upright line that is glued to nothing is the straight line the file means, whatever its page says of a new one, and keeps it while another shape moves. A slanted one has its bend, and one
/// that a row names to a shape is routed as glued lines are.
#[test]
fn a_loose_level_or_upright_line_with_no_path_opens_straight() {
    let scheme = "<PageLayout><RouteStyle>1</RouteStyle></PageLayout>";
    let (level, upright, slanted) = ((3.5, 6.5), (9.5, 6.5), (9.5, 4.0));
    let made = |id: u32, b: Point, e: Point| line(id, b, e, &format!("{DYNAMIC}{EMPTY}"));
    let shapes = two_boxes() + &made(3, level, upright) + &made(4, upright, level) + &made(5, upright, slanted) + &made(6, level, slanted);
    for (what, sheet) in [("no style", ""), ("right angles", scheme)] {
        let dir = Dir::new();
        let (mut s, _) = open(&dir, "a.vdx", &document(&format!("<Pages>{}</Pages>", page_of(1, sheet, &shapes, ""))));
        let straight = |s: &Session, when: &str| {
            for (id, b, e) in [(3, level, upright), (4, upright, level), (5, upright, slanted)] {
                let points = path(drawing(s), 1, id);
                assert_eq!(points.len(), 2, "{what}, {when}: line {id} is {points:?}");
                assert_joins(&points, b, e, &format!("{what}, {when}: line {id}"));
            }
        };
        straight(&s, "opened");
        assert_bent(&path(drawing(&s), 1, 6), level, slanted, &format!("{what}: the slanted one"));
        run(&mut s, "shape.move", json!({"page": 1, "ids": [1], "dx": 0.0, "dy": -1.0}));
        straight(&s, "a box moved");
    }
    let named = "<Connects><Connect FromSheet='3' FromCell='BeginX' FromPart='9' ToSheet='1' ToCell='PinX' ToPart='3'/></Connects>";
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &document(&format!("<Pages>{}</Pages>", page_of(1, "", &shapes, named))));
    assert_joins(&path(drawing(&s), 1, 3), level, upright, "a line that a row names to a box");
    assert_eq!(path(drawing(&s), 1, 4).len(), 2, "its neighbor");
}

/// A number that is not finite opens the file, and no row holds one.
#[test]
fn a_number_that_is_not_finite_leaves_no_row_with_one() {
    for bad in ["1e999", "-1e999"] {
        let shape = connector(EMPTY).replace(&format!("<BeginX>{}</BeginX>", BEGIN.0), &format!("<BeginX>{bad}</BeginX>"));
        let dir = Dir::new();
        let (s, _) = open(&dir, "a.vdx", &one_page(&(two_boxes() + &shape)));
        for (_, _, x, y) in rows(drawing(&s), 1, 3) {
            assert!(x.is_finite() && y.is_finite(), "{bad}: {x} {y}");
        }
    }
}

/// The path is part of the drawing: a save to each of DiaCraft's formats and an open give it back.
#[test]
fn the_path_is_saved_and_opened_again() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, "a.vdx", &with_connector(EMPTY));
    let made = path(drawing(&s), 1, 3);
    for extension in ["vsdx", "odg", "diacraft"] {
        let saved = dir.path(&format!("a.{extension}"));
        run(&mut s, "file.save_as", json!({"path": saved}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": saved}));
        let d = drawing(&again);
        let found = path(d, 1, 3);
        assert_bent(&found, BEGIN, END, extension);
        assert_eq!(found.len(), made.len(), "{extension}: {found:?} not {made:?}");
        for (now, was) in found.iter().zip(&made) {
            assert_near(*now, *was, extension);
        }
        let keys: Vec<u32> = rows(d, 1, 3).iter().map(|row| row.1).collect();
        assert_eq!(keys, (1..=u32::try_from(keys.len()).unwrap()).collect::<Vec<_>>(), "{extension}");
        // The next save is of the drawing as opened again.
        s = again;
    }
}

/// A box that is moved takes the connector along as any other does, and Undo gives back the drawing as opened, with the path.
#[test]
fn a_moved_box_takes_the_connector_along_and_undo_gives_the_opened_path_back() {
    let dir = Dir::new();
    let shape = format!("<Shape ID='3' Type='Shape'>{}{}{DYNAMIC}{EMPTY}</Shape>", frame(BEGIN, END), glued_ends());
    let xml = document(&format!("<Pages>{}</Pages>", page_of(1, "", &(two_boxes() + &shape), NAMES_BOTH)));
    let (mut s, _) = open(&dir, "a.vdx", &xml);
    let opened = path(drawing(&s), 1, 3);
    assert_bent(&opened, BEGIN, END, "as opened");
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": -1}));
    let d = drawing(&s);
    let end = (number(d, 3, "EndX"), number(d, 3, "EndY"));
    assert!(end.1 < END.1 - 0.5, "the end followed the box: {end:?}");
    assert_bent(&path(d, 1, 3), (number(d, 3, "BeginX"), number(d, 3, "BeginY")), end, "after the move");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(path(drawing(&s), 1, 3), opened, "the path stays");
    assert!(!s.is_dirty());
}

/// Each page that has such connectors is routed.
#[test]
fn every_page_is_routed() {
    let shapes = two_boxes() + &connector(EMPTY);
    let pages = format!("<Pages>{}{}</Pages>", page_of(1, "", &shapes, ""), page_of(2, "", &shapes, ""));
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &document(&pages));
    let numbers: Vec<u32> = drawing(&s).pages.iter().map(|page| page.id).collect();
    assert_eq!(numbers.len(), 2);
    for page in numbers {
        assert_bent(&path(drawing(&s), page, 3), BEGIN, END, "a page");
    }
}

/// A connector inside a group is drawn between its ends, in the frame of the group.
#[test]
fn a_connector_in_a_group_gets_a_path() {
    let inner = line(3, (2.0, 3.0), (5.0, 1.0), &format!("{DYNAMIC}{EMPTY}"));
    let group = format!(
        "<Shape ID='7' Type='Group'><XForm><PinX>5</PinX><PinY>3.5</PinY><Width>8</Width><Height>5</Height><LocPinX>4</LocPinX><LocPinY>2.5</LocPinY></XForm>\
         <Shapes>{inner}</Shapes></Shape>"
    );
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &one_page(&group));
    // The group's corner is at (1, 1) of the page.
    assert_bent(&path(drawing(&s), 1, 3), (3.0, 4.0), (6.0, 2.0), "in a group");
}

/// A connector the routing makes no route for, such as one on a locked layer, gets the straight line.
#[test]
fn a_connector_on_a_locked_layer_gets_the_straight_line() {
    let sheet = "<Layer IX='0'><Name>L</Name><Lock>1</Lock></Layer>";
    let shapes = two_boxes() + &connector(&format!("{EMPTY}<LayerMem><LayerMember>0</LayerMember></LayerMem>"));
    let dir = Dir::new();
    let (s, _) = open(&dir, "a.vdx", &document(&format!("<Pages>{}</Pages>", page_of(1, sheet, &shapes, ""))));
    let d = drawing(&s);
    assert_eq!(rows(d, 1, 3).iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["MoveTo", "LineTo"]);
    assert_joins(&path(d, 1, 3), BEGIN, END, "on a locked layer");
}

/// A connector in a master of a stencil stays as it is.
#[test]
fn a_connector_in_a_master_stays_as_it_is() {
    let master = format!(
        "<Masters><Master ID='4' NameU='Dyn' Name='Dyn'><Shapes><Shape ID='5' Type='Shape'>{}{}{DYNAMIC}{EMPTY}</Shape></Shapes></Master></Masters>",
        frame(BEGIN, END),
        ends_of(BEGIN, END)
    );
    let page = format!("<Pages>{}</Pages>", page_of(1, "", "", ""));
    let dir = Dir::new();
    let (s, _) = open(&dir, "t.vsx", &document(&format!("{master}{page}")));
    let held = &drawing(&s).master(4).unwrap().shapes;
    let shape = held.get(0).unwrap();
    assert!(shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").all(|section| section.rows.is_empty()));
}
