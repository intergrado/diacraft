use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::super::{Seg, of};
use super::{draws_no_line, in_model, one_path, path_ends, path_of_other_rows, path_reads_back};
use crate::read::Affine;

/// A row of the type `kind` with the cells `cells`, each a number or a constructor.
fn row(kind: &str, cells: &[(&str, &str)]) -> Arc<Row> {
    let mut row = Row { row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, text) in cells {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(text)));
    }
    Arc::new(row)
}

/// A `Geometry` section of `rows`, with the flags `flags` set to 1.
fn section(ix: u32, flags: &[&str], rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(ix));
    for name in flags {
        section.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")));
    }
    for row in rows {
        section.rows.push(row);
    }
    Arc::new(section)
}

/// A connector that runs from (4, 5) to (6, 8) in an upright frame 2 wide and 3 high.
fn sheet(sections: Vec<Arc<Section>>) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in [
        ("PinX", 5.0),
        ("PinY", 6.5),
        ("Width", 2.0),
        ("Height", 3.0),
        ("LocPinX", 1.0),
        ("LocPinY", 1.5),
        ("BeginX", 4.0),
        ("BeginY", 5.0),
        ("EndX", 6.0),
        ("EndY", 8.0),
    ] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
    }
    for section in sections {
        sheet.sections.push(section);
    }
    sheet
}

fn path(sections: Vec<Arc<Section>>) -> Option<Vec<Seg>> {
    let mut steps = 0;
    one_path(&sheet(sections), &Affine::IDENTITY, &mut steps)
}

fn start() -> Arc<Row> {
    row("MoveTo", &[("X", "0"), ("Y", "0")])
}

/// Where the segments of a path end.
fn ends(path: &[Seg]) -> Vec<(f64, f64)> {
    path.iter()
        .map(|seg| match *seg {
            Seg::Move(p) | Seg::Line(p) | Seg::Curve(_, _, p) => ((p.0 * 1e6).round() / 1e6, (p.1 * 1e6).round() / 1e6),
        })
        .collect()
}

#[test]
fn each_kind_of_row_is_the_line_it_draws_on_the_page() {
    let cases: Vec<(Arc<Row>, bool)> = vec![
        (row("LineTo", &[("X", "2"), ("Y", "3")]), false),
        (row("RelLineTo", &[("X", "1"), ("Y", "1")]), false),
        (row("PolylineTo", &[("X", "2"), ("Y", "3"), ("A", "POLYLINE(1,1,1,0,1,3)")]), false),
        (row("ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")]), true),
        (row("EllipticalArcTo", &[("X", "2"), ("Y", "3"), ("A", "1.5"), ("B", "0.5"), ("C", "0"), ("D", "1")]), true),
        (row("RelEllipticalArcTo", &[("X", "1"), ("Y", "1"), ("A", "0.75"), ("B", "0.2"), ("C", "0"), ("D", "1")]), true),
        (row("RelCubBezTo", &[("X", "1"), ("Y", "1"), ("A", "0.5"), ("B", "0"), ("C", "0.5"), ("D", "1")]), true),
        (row("RelQuadBezTo", &[("X", "1"), ("Y", "1"), ("A", "1"), ("B", "0")]), true),
        (
            row("NURBSTo", &[("X", "2"), ("Y", "3"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", "NURBS(1,3,0,0,0.5,0,0,1,0.5,1,0,1)")]),
            true,
        ),
    ];
    for (last, curved) in cases {
        let kind = last.row_type.clone().unwrap();
        let path = path(vec![section(0, &[], vec![start(), last])]).unwrap_or_else(|| panic!("{kind}: a path"));
        let ends = ends(&path);
        assert_eq!((ends.first(), ends.last()), (Some(&(4.0, 5.0)), Some(&(6.0, 8.0))), "{kind}: {path:?}");
        assert!(matches!(path.first(), Some(Seg::Move(_))) && path.iter().skip(1).all(|s| !matches!(s, Seg::Move(_))), "{kind}: {path:?}");
        assert_eq!(path.iter().any(|s| matches!(s, Seg::Curve(..))), curved, "{kind}: {path:?}");
    }
    let bends = path(vec![section(0, &[], vec![start(), row("PolylineTo", &[("X", "2"), ("Y", "3"), ("A", "POLYLINE(1,1,1,0,1,3)")])])]).unwrap();
    assert_eq!(ends(&bends), [(4.0, 5.0), (5.0, 5.0), (5.0, 8.0), (6.0, 8.0)]);
}

#[test]
fn a_spline_and_a_quadratic_are_the_cubics_that_draw_them() {
    let spline = vec![
        start(),
        row("SplineStart", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "0"), ("C", "1"), ("D", "3")]),
        row("SplineKnot", &[("X", "1"), ("Y", "3"), ("A", "0")]),
        row("SplineKnot", &[("X", "2"), ("Y", "3"), ("A", "0")]),
    ];
    let path_of_it = path(vec![section(0, &[], spline)]).unwrap();
    assert_eq!((ends(&path_of_it).first(), ends(&path_of_it).last()), (Some(&(4.0, 5.0)), Some(&(6.0, 8.0))), "{path_of_it:?}");
    let quadratic = row("RelQuadBezTo", &[("X", "1"), ("Y", "1"), ("A", "1"), ("B", "0")]);
    let raised = path(vec![section(0, &[], vec![start(), quadratic])]).unwrap();
    let [Seg::Move(_), Seg::Curve(c1, c2, _)] = raised[..] else { panic!("{raised:?}") };
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    assert!(near(c1, (4.0 + 4.0 / 3.0, 5.0)) && near(c2, (6.0, 6.0)), "{raised:?}");
}

#[test]
fn sections_that_meet_are_one_line_and_sections_that_do_not_are_none() {
    let line = |x: &str, y: &str| row("LineTo", &[("X", x), ("Y", y)]);
    let moved = |x: &str, y: &str| row("MoveTo", &[("X", x), ("Y", y)]);
    let first = || section(0, &[], vec![start(), line("1", "1")]);
    let met = path(vec![first(), section(1, &[], vec![moved("1", "1"), line("2", "3")])]).unwrap();
    assert_eq!(ends(&met), [(4.0, 5.0), (5.0, 6.0), (6.0, 8.0)]);
    assert_eq!(path(vec![first(), section(1, &[], vec![moved("1.5", "1"), line("2", "3")])]), None, "a gap between two sections");
    assert_eq!(path(vec![section(0, &[], vec![start(), line("1", "1"), moved("1.5", "1"), line("2", "3")])]), None, "a gap in one section");
    let trailing = path(vec![section(0, &[], vec![start(), line("2", "3"), moved("0", "0")])]).unwrap();
    assert_eq!(ends(&trailing), [(4.0, 5.0), (6.0, 8.0)], "a move after the line draws nothing");
    for flag in ["NoShow", "NoLine"] {
        let kept = path(vec![first(), section(1, &[flag], vec![moved("0", "3"), line("2", "0")])]).unwrap();
        assert_eq!(ends(&kept), [(4.0, 5.0), (5.0, 6.0)], "{flag}: the section draws no line");
        assert_eq!(path(vec![section(0, &[flag], vec![start(), line("2", "3")])]), None, "{flag}: nothing is drawn");
    }
    assert_eq!(path(Vec::new()), None, "no geometry");
}

#[test]
fn a_row_that_is_no_line_with_ends_and_a_cell_with_no_value_are_no_path() {
    let endless = row("InfiniteLine", &[("X", "0"), ("Y", "0"), ("A", "2"), ("B", "3")]);
    assert_eq!(path(vec![section(0, &[], vec![endless])]), None);
    assert_eq!(path(vec![section(0, &[], vec![start(), row("SomethingNew", &[("X", "2"), ("Y", "3")])])]), None);
    let mut broken = sheet(vec![section(0, &[], vec![start(), row("LineTo", &[("X", "2"), ("Y", "3")])])]);
    broken.cells.insert(CellName::new("Angle"), Cell::default());
    let mut steps = 0;
    assert_eq!(one_path(&broken, &Affine::IDENTITY, &mut steps), None);
    // A turn that is no number counts for 0, as the shape is drawn.
    broken.cells.insert(CellName::new("Angle"), Cell::constant(Value::from_text("Nothing")));
    let met = one_path(&broken, &Affine::IDENTITY, &mut steps).unwrap();
    assert_eq!(ends(&met), [(4.0, 5.0), (6.0, 8.0)]);
}

#[test]
fn a_path_past_the_bound_is_none_and_its_rows_are_counted() {
    let zigzag = |n: usize| {
        let mut rows = vec![start()];
        rows.extend((0..n).map(|i| row("LineTo", &[("X", if i % 2 == 0 { "1" } else { "0" }), ("Y", "1")])));
        sheet(vec![section(0, &[], rows)])
    };
    let mut steps = 0;
    assert!(one_path(&zigzag(500), &Affine::IDENTITY, &mut steps).is_some());
    assert_eq!(steps, 501);
    assert_eq!(one_path(&zigzag(10_001), &Affine::IDENTITY, &mut steps), None);
}

#[test]
fn a_connector_draws_no_line_when_none_of_its_sections_does() {
    let line = || row("LineTo", &[("X", "2"), ("Y", "3")]);
    for (sections, none) in [
        (vec![], true),
        (vec![section(0, &["NoShow"], vec![start(), line()]), section(1, &["NoLine"], vec![start(), line()])], true),
        (vec![section(0, &[], vec![start()])], true),
        (vec![section(0, &["NoShow"], vec![start(), line()]), section(1, &[], vec![start(), line()])], false),
        (vec![section(0, &[], vec![row("Ellipse", &[("X", "1"), ("Y", "1"), ("A", "2"), ("B", "1"), ("C", "1"), ("D", "2")])])], false),
    ] {
        assert_eq!(draws_no_line(&sheet(sections.clone())), none, "{sections:?}");
    }
}

#[test]
fn the_route_a_save_writes_into_a_file_is_an_arc_but_no_line_with_a_hop() {
    let arc = |x: &str, y: &str| row("ArcTo", &[("X", x), ("Y", y), ("A", "0.5")]);
    let line = |x: &str, y: &str| row("LineTo", &[("X", x), ("Y", y)]);
    let route = |rows: Vec<Arc<Row>>| in_model(&sheet(vec![section(0, &[], rows)]), &Affine::IDENTITY, &mut 0);
    let bent = route(vec![start(), arc("2", "3")]).unwrap();
    assert!(bent.iter().any(|s| matches!(s, Seg::Curve(..))) && ends(&bent).last() == Some(&(6.0, 8.0)), "{bent:?}");
    assert_eq!(route(vec![start(), line("0", "1"), arc("0", "1.2"), line("0", "3")]), None, "the file keeps the path of a line with a hop");
    assert!(route(vec![start(), line("0", "3"), line("2", "3")]).is_some());
}

/// **The reader makes the rows of a path again only for lines and cubics in the frame it makes itself**: any other route rides in DiaCraft's data beside its path.
#[test]
fn only_lines_and_cubics_in_the_frame_of_the_reader_are_read_back_from_the_path() {
    let line = || row("LineTo", &[("X", "2"), ("Y", "3")]);
    let curve = |e: &str| row("NURBSTo", &[("X", "2"), ("Y", "3"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", e)]);
    let reads_back = |rows: Vec<Arc<Row>>, of_the_reader: bool| {
        let mut sheet = sheet(vec![section(0, &[], rows)]);
        if of_the_reader {
            // A sheet with no pin is read in the frame along its ends.
            sheet.cells.remove(&CellName::new("PinX"));
        }
        assert!(in_model(&sheet, &Affine::IDENTITY, &mut 0).is_some());
        path_reads_back(&sheet, &Affine::IDENTITY)
    };
    assert!(reads_back(vec![start(), line()], true));
    assert!(reads_back(vec![start(), curve("NURBS(1,3,1,1,0.5,1,0,1,0.75,1,0,1)")], true));
    assert!(!reads_back(vec![start(), curve("NURBS(1,2,1,1,0.5,1,0,1)")], true), "a curve of the second degree is written as a cubic");
    assert!(!reads_back(vec![start(), row("ArcTo", &[("X", "2"), ("Y", "3"), ("A", "0.5")])], true), "an arc is written as cubics");
    assert!(!reads_back(vec![start(), line()], false), "rows in a frame of the connector's own");
}

/// The path a new connector of `sheet` is written with.
fn written(sheet: &Sheet) -> Option<Vec<Seg>> {
    of(sheet, &Affine::IDENTITY).or_else(|| path_of_other_rows(sheet, &Affine::IDENTITY, &mut 0))
}

/// About `count` points of a path, as many on each of its curves and lines.
fn sampled(path: &[Seg], count: usize) -> Vec<(f64, f64)> {
    let pieces = u32::try_from(count / path.len().max(1)).unwrap().max(1);
    let (mut pen, mut out) = ((0.0, 0.0), Vec::new());
    for seg in path {
        let (c1, c2, to) = match *seg {
            Seg::Move(p) => (p, p, p),
            Seg::Line(p) => (pen, p, p),
            Seg::Curve(c1, c2, p) => (c1, c2, p),
        };
        if matches!(seg, Seg::Move(_)) {
            pen = to;
        }
        for k in 0..=pieces {
            let t = f64::from(k) / f64::from(pieces);
            let u = 1.0 - t;
            let at = |a: f64, b: f64, c: f64, d: f64| a * u * u * u + 3.0 * b * u * u * t + 3.0 * c * u * t * t + d * t * t * t;
            out.push((at(pen.0, c1.0, c2.0, to.0), at(pen.1, c1.1, c2.1, to.1)));
        }
        pen = to;
    }
    out
}

/// How far the points of `a` lie from the nearest of `b`, at most.
fn apart(a: &[(f64, f64)], b: &[(f64, f64)]) -> f64 {
    a.iter().map(|p| b.iter().map(|q| (p.0 - q.0).hypot(p.1 - q.1)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max)
}

/// **What is written of a spline is what the renderer draws**, whatever its knots and weights say: a curve of other weights, one that begins off the pen, and none at all where a weight is 0. The spline
/// stands alone and before a line.
#[test]
fn a_connector_of_any_spline_is_written_as_the_line_the_renderer_draws() {
    let (mut plain, mut other, mut nothing) = (0, 0, 0);
    let cells: Vec<[&str; 4]> = ["0", "0.5", "1"]
        .into_iter()
        .flat_map(|a| ["1", "0", "3"].into_iter().map(move |b| (a, b)))
        .flat_map(|(a, b)| ["0", "-1"].into_iter().map(move |c| (a, b, c)))
        .flat_map(|(a, b, c)| ["1", "0", "0.4"].into_iter().map(move |d| [a, b, c, d]))
        .collect();
    let constructors = [
        "NURBS(1,3,1,1,1.5,0,0,1,0.5,3,0,1)",
        "NURBS(1,3,1,1,1.5,0,0,0.3,0.5,3,0,0.3)",
        "NURBS(1,3,1,1,1.5,0,0,0,0.5,3,0,1)",
        "NURBS(1,3,1,1,1.5,0,0.25,1,0.5,3,0.5,1)",
        "NURBS(1,2,1,1,1.5,0,0,1)",
        "NURBS(2,3,1,1,1.5,0,0,1,0.5,3,0,1,1,1,0,1)",
        "NURBS(1.5,3,1,1,0.5,0.75,0,1,1.5,2.25,0,1)",
    ];
    for e in constructors {
        for [a, b, c, d] in &cells {
            for tail in [false, true] {
                let to = if tail { [("X", "1"), ("Y", "2")] } else { [("X", "2"), ("Y", "3")] };
                let spline = row("NURBSTo", &[to[0], to[1], ("A", a), ("B", b), ("C", c), ("D", d), ("E", e)]);
                let mut rows = vec![start(), spline];
                rows.extend(tail.then(|| row("LineTo", &[("X", "2"), ("Y", "3")])));
                let sheet = sheet(vec![section(0, &[], rows)]);
                let what = format!("A {a} B {b} C {c} D {d} {e}, a line after it: {tail}");
                let (written, drawn) = (written(&sheet), one_path(&sheet, &Affine::IDENTITY, &mut 0));
                let (Some(written), Some(drawn)) = (&written, &drawn) else {
                    assert_eq!(written, drawn, "{what}");
                    nothing += 1;
                    continue;
                };
                let near = |p: Option<&(f64, f64)>, q: Option<&(f64, f64)>| p.zip(q).is_some_and(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) < 1e-6);
                assert!(near(ends(written).first(), ends(drawn).first()) && near(ends(written).last(), ends(drawn).last()), "{what}");
                let off = apart(&sampled(written, 60), &sampled(drawn, 600)).max(apart(&sampled(drawn, 60), &sampled(written, 600)));
                assert!(off < 0.05, "{what}: {off} apart: {written:?} for {drawn:?}");
                let says_all = of(&sheet, &Affine::IDENTITY).is_some();
                (plain, other) = (plain + u32::from(says_all), other + u32::from(!says_all));
            }
        }
    }
    assert!(plain == 2 && other > 100 && nothing > 20, "{plain} plain cubics, {other} others, {nothing} of nothing");
}

/// **The ends the reader judges a file's path by are those of the path that is written**, line jumps and all: a route that begins with a gap is written without it.
#[test]
fn the_ends_of_a_route_are_the_ends_of_the_path_that_is_written() {
    let line = |x: &str, y: &str| row("LineTo", &[("X", x), ("Y", y)]);
    let gap = |x: &str, y: &str| row("MoveTo", &[("X", x), ("Y", y)]);
    let weightless = row("NURBSTo", &[("X", "1"), ("Y", "2"), ("E", "NURBS(1,3,1,1,1.5,0,0,1,0.5,3,0,1)")]);
    for (what, rows, begin) in [
        ("a line", vec![start(), line("2", "3")], (4.0, 5.0)),
        ("a gap at its begin", vec![start(), gap("1", "1.5"), line("2", "3")], (4.0, 5.0)),
        (
            "an arc for a hop",
            vec![start(), line("0", "1"), row("ArcTo", &[("X", "0"), ("Y", "1.2"), ("A", "0.1")]), line("0", "3"), line("2", "3")],
            (4.0, 5.0),
        ),
        ("a curve with no weights", vec![start(), weightless, line("2", "3")], (5.0, 7.0)),
    ] {
        let sheet = sheet(vec![section(0, &[], rows)]);
        let written = written(&sheet).unwrap_or_else(|| panic!("{what}: a path"));
        let found = path_ends(&sheet, &Affine::IDENTITY, &mut 0).unwrap_or_else(|| panic!("{what}: ends"));
        let round = |p: (f64, f64)| ((p.0 * 1e6).round() / 1e6, (p.1 * 1e6).round() / 1e6);
        assert_eq!((round(found.0), round(found.1)), (begin, (6.0, 8.0)), "{what}: {written:?}");
        assert_eq!((ends(&written).first(), ends(&written).last()), (Some(&round(found.0)), Some(&round(found.1))), "{what}");
    }
    assert_eq!(path_ends(&sheet(Vec::new()), &Affine::IDENTITY, &mut 0), None);
}
