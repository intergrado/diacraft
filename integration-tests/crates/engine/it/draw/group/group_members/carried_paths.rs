//! **A line that lies along the axes of its parent keeps its path through a turn, whatever rows it has** (`docs/commands/shapes.md`): splines, Bezier rows, an
//! ellipse, an infinite line and a path of thousands of rows are drawn after Ungroup as they were in the turned group, and a path that cannot be carried is refused.

use super::*;
use crate::draw::group::group::{end_on_page, parent_to_page, pose};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape, shape_with};

const STROKE: &str = r##"<Cell N="LineWeight" V="0.03"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/>"##;

fn row(kind: &str, ix: usize, cells: &[(&str, f64)]) -> String {
    let cells: String = cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect();
    format!(r#"<Row T="{kind}" IX="{ix}">{cells}</Row>"#)
}

fn section(rows: &[String]) -> String {
    format!(r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>{}</Section>"#, rows.concat())
}

fn start() -> String {
    row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)])
}

/// The paths, each with its name: rows in the frame of a line 2 wide and 1 high.
fn paths() -> Vec<(&'static str, String)> {
    let spline = [
        start(),
        row("SplineStart", 2, &[("X", 0.3), ("Y", 0.8), ("A", 0.0), ("B", 0.0), ("C", 1.0), ("D", 3.0)]),
        row("SplineKnot", 3, &[("X", 1.0), ("Y", 1.2), ("A", 0.0)]),
        row("SplineKnot", 4, &[("X", 1.6), ("Y", -0.3), ("A", 0.0)]),
        row("SplineKnot", 5, &[("X", 2.0), ("Y", 1.0), ("A", 0.5)]),
    ];
    let cubic = [start(), row("RelCubBezTo", 2, &[("X", 1.0), ("Y", 1.0), ("A", 0.2), ("B", 1.2), ("C", 0.8), ("D", -0.2)])];
    let quad = [start(), row("RelQuadBezTo", 2, &[("X", 1.0), ("Y", 1.0), ("A", 0.5), ("B", 1.5)])];
    let ellipse = [row("Ellipse", 1, &[("X", 1.0), ("Y", 0.5), ("A", 1.9), ("B", 0.5), ("C", 1.0), ("D", 0.9)])];
    let endless = [row("InfiniteLine", 1, &[("X", 0.0), ("Y", 0.0), ("A", 2.0), ("B", 1.0)])];
    let mut long = vec![start()];
    long.extend(
        (1..6000)
            .map(|i| row("LineTo", i + 1, &[("X", f64::from(u32::try_from(i).unwrap()) / 3000.0), ("Y", f64::from(u32::try_from(i % 2).unwrap()))])),
    );
    vec![
        ("a spline", section(&spline)),
        ("a cubic Bezier row", section(&cubic)),
        ("a quadratic Bezier row", section(&quad)),
        ("an ellipse", section(&ellipse)),
        ("an infinite line", section(&endless)),
        ("6,000 rows", section(&long)),
    ]
}

/// A page with group 10 at (5, 5), 4 by 3, and in it line 11 from (1, 1) to (3, 2), sized by its ends, with the path `path`.
fn drawing(path: &str) -> (Session, Dir) {
    let line = shape(
        11,
        &format!(
            r#"<Cell N="BeginX" V="1"/><Cell N="BeginY" V="1"/><Cell N="EndX" V="3"/><Cell N="EndY" V="2"/><Cell N="PinX" V="2" F="(BeginX+EndX)*0.5"/><Cell N="PinY" V="1.5" F="(BeginY+EndY)*0.5"/>
<Cell N="Width" V="2" F="EndX-BeginX"/><Cell N="Height" V="1" F="EndY-BeginY"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="Angle" V="0"/>{STROKE}{path}"#
        ),
    );
    let group = shape_with(
        10,
        r#" Type="Group""#,
        &format!(
            r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="5"/><Cell N="Width" V="4"/><Cell N="Height" V="3"/><Cell N="LocPinX" V="2"/><Cell N="LocPinY" V="1.5"/><Shapes>{line}</Shapes>"#
        ),
    );
    let dir = Dir::new();
    let file = dir.path("in.vsdx");
    let sized = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&group);
    std::fs::write(&file, VsdxBuilder::new().page(sized).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": file}));
    (s, dir)
}

fn ends(d: &Document) -> [P; 2] {
    [end_on_page(d, 11, "Begin"), end_on_page(d, 11, "End")]
}

/// The two points of the infinite line of shape 11, on the page.
fn points_of_endless(d: &Document) -> [P; 2] {
    let place = at(d, 11);
    let rows =
        Resolver::new(d).effective_rows(&SheetRef::Shape(place.clone()), &diacraft_doc::SectionKey::new("Geometry", Some(0))).unwrap_or_default();
    let own = pose(d, &place);
    let value = |name: &str| {
        let found = rows.first().and_then(|row| row.cells.iter().find(|(n, _)| n.as_str() == name));
        found.and_then(|(_, f)| f.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
    };
    [("X", "Y"), ("A", "B")].map(|(x, y)| parent_to_page(d, 11, own.up((value(x), value(y)))))
}

/// What of the drawing is otherwise than it was: the picture, and for an infinite line, which no picture shows, its two points.
fn otherwise(s: &Session, picture: &Rendered, endless: Option<[P; 2]>) -> Option<&'static str> {
    if render(s).rgba_premul != picture.rgba_premul {
        return Some("the picture");
    }
    let moved = endless.is_some_and(|was| points_of_endless(doc(s)).iter().zip(&was).any(|(a, b)| !near_p(*a, *b)));
    moved.then_some("the infinite line")
}

#[test]
fn ungroup_of_a_turned_group_carries_every_kind_of_path() {
    let mut wrong = Vec::new();
    for (what, path) in paths() {
        let (mut s, dir) = drawing(&path);
        run(&mut s, "shape.rotate", json!({"ids": [10], "by": 30}));
        let endless = (what == "an infinite line").then(|| points_of_endless(doc(&s)));
        let (was, picture, before) = (ends(doc(&s)), render(&s), snapshot(&s));
        run(&mut s, "shape.ungroup", json!({"ids": [10]}));
        assert!(ends(doc(&s)).iter().zip(&was).all(|(a, b)| near_p(*a, *b)), "{what}: the ends {:?}, want {was:?}", ends(doc(&s)));
        wrong.extend(otherwise(&s, &picture, endless).map(|part| format!("{what}: {part}")));
        assert_eq!(check_session(&s), Ok(()), "{what}");
        // Undo before any save: a save writes the time of the save into the document.
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{what}: one Undo gives the drawing back");
        run(&mut s, "edit.redo", json!({}));
        for name in ["out.vsdx", "out.diacraft"] {
            let file = dir.path(name);
            run(&mut s, "file.save_as", json!({"path": file}));
            let mut t = Session::isolated();
            run(&mut t, "file.open", json!({"path": file}));
            wrong.extend(otherwise(&t, &picture, endless).map(|part| format!("{what}, {name}: {part}")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_line_taken_out_of_a_turned_group_and_put_back_is_drawn_as_it_was() {
    let mut wrong = Vec::new();
    for (what, path) in paths() {
        let (mut s, _dir) = drawing(&path);
        run(&mut s, "shape.rotate", json!({"ids": [10], "by": 30}));
        let endless = (what == "an infinite line").then(|| points_of_endless(doc(&s)));
        let picture = render(&s);
        run(&mut s, "shape.remove_from_group", json!({"ids": [11]}));
        assert_eq!(top(doc(&s)), [11], "{what}: the line is out, and its group went with it");
        wrong.extend(otherwise(&s, &picture, endless).map(|part| format!("{what}: {part}")));
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A path that cannot be carried is refused before anything changes: a polyline whose points cannot be read, and a Bezier row, a share of the box, in a frame that comes out
/// with no height.
#[test]
fn a_path_that_cannot_be_carried_is_refused_and_nothing_changes() {
    let broken =
        section(&[start(), r#"<Row T="PolylineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="1"/><Cell N="A" V="not a list"/></Row>"#.to_owned()]);
    let cubic = paths().swap_remove(1).1;
    for (path, by) in [(broken, 30.0), (cubic, -(0.5_f64.atan().to_degrees()))] {
        let (mut s, _dir) = drawing(&path);
        run(&mut s, "shape.rotate", json!({"ids": [10], "by": by}));
        let words = refused(&mut s, "shape.ungroup", json!({"ids": [10]}));
        assert!(words.contains("cannot be carried"), "{words}");
    }
}

/// A Cut and a Copy ask whether the path can be carried before the line leaves the page: one that cannot is refused there, out of a turned group and out of a flipped one. Catches a
/// line that is off the page and on a clipboard that no page takes it from.
#[test]
fn a_line_whose_path_cannot_be_carried_is_not_cut_out_of_a_turned_or_flipped_group() {
    let broken =
        section(&[start(), r#"<Row T="PolylineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="1"/><Cell N="A" V="not a list"/></Row>"#.to_owned()]);
    for (turn, params) in [("shape.rotate", json!({"ids": [10], "by": 30})), ("shape.flip", json!({"ids": [10], "axis": "horizontal"}))] {
        let (mut s, _dir) = drawing(&broken);
        run(&mut s, turn, params.clone());
        for copy in ["edit.cut", "edit.copy"] {
            let words = refused(&mut s, copy, json!({"ids": [11], "page": 1}));
            assert!(words.contains("cannot be carried"), "{copy} after {turn}: {words}");
        }
        for (what, path) in paths() {
            let (mut s, _dir) = drawing(&path);
            run(&mut s, turn, params.clone());
            run(&mut s, "edit.cut", json!({"ids": [11], "page": 1}));
            run(&mut s, "edit.paste", json!({"page": 1, "x": 5.0, "y": 7.0}));
            assert_eq!(check_session(&s), Ok(()), "{what} after {turn}");
        }
    }
    // A group that stands as the page does lets the line go as its rows are.
    let (mut s, _dir) = drawing(&broken);
    run(&mut s, "edit.cut", json!({"ids": [11], "page": 1}));
    run(&mut s, "edit.paste", json!({"page": 1, "x": 5.0, "y": 7.0}));
    assert_eq!(top(doc(&s)).len(), 2, "the group, which holds nothing now, and the line");
}
