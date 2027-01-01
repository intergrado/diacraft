//! **What every file that DiaCraft writes holds**, over every built-in template and stencil and a drawing of each other format: an open path with an arrowhead and nothing to fill says
//! `NoFill` 1, every `Layer` row holds `Color`, `Snap`, `Glue`, `Active`, `Status`, `Visible` and `Print`, and a shape with a picture states the four cells of its box. And over the same
//! drawings, the figures that the guard of edits takes a VSDX page from say no less than the writer makes of it.

use diacraft_doc::{CellAddr, Document, EffectiveRow, Owner, Resolver, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{ensure_master, stencils};
use diacraft_sheetxml::model::save_figures_in_full;
use diacraft_vsdx::{Kind, Variant, WriteOptions, write_with};
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, rect};

/// The stencils one part of the sweep over them takes.
const STENCIL_PARTS: usize = 4;

/// What the written files were looked at for.
#[derive(Default)]
struct Seen {
    shapes: usize,
    /// Open paths with an arrowhead and nothing to fill whose section, or whose master's, says `NoFill` 0: they keep it.
    said_filled: Vec<String>,
    paths: usize,
    rows: usize,
    pictures: usize,
}

fn value_of(resolver: &Resolver<'_>, at: &SheetRef, addr: &CellAddr) -> Option<f64> {
    let cell = resolver.resolve_or_root(at, addr).and_then(|held| held.value.cell)?;
    cell.value.as_ref().and_then(diacraft_doc::Value::number)
}

/// The point `x`, `y` of a row, when the row has one.
fn point(row: &EffectiveRow<'_>) -> Option<(f64, f64)> {
    let number = |name: &str| {
        let held = row.cells.iter().find(|(cell, _)| cell.as_str() == name)?.1.value.cell?;
        held.value.as_ref().and_then(diacraft_doc::Value::number)
    };
    Some((number("X")?, number("Y")?))
}

/// Whether the rows are an open path that covers nothing when it is filled: parts of straight lines that stand on one line each.
fn covers_nothing(rows: &[EffectiveRow<'_>]) -> bool {
    let mut parts: Vec<Vec<(f64, f64)>> = Vec::new();
    for row in rows {
        let kind = row.row_type.as_deref().unwrap_or("");
        if !matches!(kind, "MoveTo" | "LineTo" | "RelMoveTo" | "RelLineTo") {
            return false;
        }
        let at = point(row).expect("a point");
        if kind.ends_with("MoveTo") || parts.is_empty() {
            parts.push(Vec::new());
        }
        parts.last_mut().expect("a part").push(at);
    }
    parts.iter().all(|part| {
        let (Some(&(x, y)), Some(&(u, v))) = (part.first(), part.last()) else { return true };
        part.iter().all(|&(a, b)| ((a - x) * (v - y) - (b - y) * (u - x)).abs() < 1e-6)
    })
}

/// Whether the path ends where it did not begin.
fn is_open(rows: &[EffectiveRow<'_>]) -> bool {
    let first = rows.iter().find_map(point);
    let last = rows.iter().rev().find_map(point);
    let moves = rows.iter().filter(|row| row.row_type.as_deref().is_some_and(|kind| kind.ends_with("MoveTo"))).count();
    let whole = rows.iter().any(|row| row.row_type.as_deref() == Some("Ellipse"));
    !whole && (moves > 1 || first.zip(last).is_some_and(|(a, b)| (a.0 - b.0).abs() > 1e-6 || (a.1 - b.1).abs() > 1e-6))
}

#[track_caller]
fn assert_arrows_shown(resolver: &Resolver<'_>, at: &SheetRef, shape: &Shape, seen: &mut Seen, what: &str) {
    let arrow = |name: &str| value_of(resolver, at, &CellAddr::direct(name)).is_some_and(|number| number != 0.0);
    if !arrow("BeginArrow") && !arrow("EndArrow") {
        return;
    }
    for key in resolver.effective_sections(at, "Geometry").expect("the shape") {
        let rows = resolver.effective_rows(at, &key).expect("the section");
        let hollow = value_of(resolver, at, &CellAddr::direct("FillPattern")).is_none_or(|number| number == 0.0);
        if !is_open(&rows) || !(hollow || covers_nothing(&rows)) {
            continue;
        }
        seen.paths += 1;
        let no_fill = value_of(resolver, at, &CellAddr::in_section("Geometry", key.ix, "NoFill"));
        match no_fill {
            Some(0.0) => seen.said_filled.push(format!("{what}: shape {}", shape.id)),
            _ => assert_eq!(no_fill, Some(1.0), "{what}: shape {} has an arrowhead on an open path {:?} with nothing to fill", shape.id, key.ix),
        }
    }
}

#[track_caller]
fn look_at_list(resolver: &Resolver<'_>, owner: Owner, shapes: &ShapeList, under: &[u32], seen: &mut Seen, what: &str) {
    for (index, shape) in shapes.iter().enumerate() {
        let mut path = under.to_vec();
        path.push(u32::try_from(index).expect("a shape"));
        let at = SheetRef::Shape(ShapeRef { owner, path: path.clone() });
        if shape.del {
            continue;
        }
        seen.shapes += 1;
        assert_arrows_shown(resolver, &at, shape, seen, what);
        if shape.foreign.is_some() {
            seen.pictures += 1;
            for name in ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"] {
                let held = resolver.resolve(&at, &CellAddr::direct(name)).and_then(|held| held.value.cell);
                assert!(held.is_some(), "{what}: the picture {} states no {name}", shape.id);
            }
        }
        look_at_list(resolver, owner, &shape.children, &path, seen, what);
    }
}

#[track_caller]
fn assert_layers_whole(sheet: &diacraft_doc::Sheet, seen: &mut Seen, what: &str) {
    for section in sheet.sections.iter().filter(|section| section.name.as_str() == "Layer") {
        for row in section.rows.iter().filter(|row| !row.del) {
            seen.rows += 1;
            for name in ["Color", "Snap", "Glue", "Active", "Status", "Visible", "Print"] {
                assert!(row.cells.get(name).is_some(), "{what}: a layer row with no {name}");
            }
        }
    }
}

/// The guard of the drawing of a VSDX file takes a page from its figures, so they must say no less of `doc` than its pages are in a file.
#[track_caller]
fn assert_figures_say_no_less(doc: &Document, what: &str) {
    let figures = save_figures_in_full(doc, diacraft_vsdx::allowance());
    let (items, bytes) = (figures.part_items, figures.part_bytes);
    for whole in [None, Some(false)] {
        let (of_a_file, its_bytes) = diacraft_vsdx::largest_part(doc, whole).unwrap_or_else(|| panic!("{what}: the pages are not made"));
        assert!(
            items >= of_a_file && bytes >= its_bytes,
            "{what}: {items} items and {bytes} bytes by the figures, {of_a_file} and {its_bytes} of a file ({whole:?})"
        );
    }
}

#[track_caller]
fn look_at(bytes: &[u8], seen: &mut Seen, what: &str) {
    let doc: Document = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the written file opens").0;
    let resolver = Resolver::new(&doc);
    for page in doc.pages.iter() {
        look_at_list(&resolver, Owner::Page(page.id), &page.shapes, &[], seen, what);
        assert_layers_whole(&page.sheet, seen, what);
    }
    for master in doc.masters.iter() {
        look_at_list(&resolver, Owner::Master(master.id), &master.shapes, &[], seen, what);
        assert_layers_whole(&master.sheet, seen, what);
    }
}

fn save_as_vsdx(s: &mut Session, dir: &Dir) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path("out.vsdx"), "drop_macros": true }));
    dir.read("out.vsdx")
}

fn templates(part: diacraft_testkit_base::parts::Part) {
    let mut seen = Seen::default();
    for template in part.of(diacraft_engine::template::templates().iter()) {
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": template.id }));
        assert_figures_say_no_less(s.document().expect("the drawing"), template.id);
        look_at(&save_as_vsdx(&mut s, &dir), &mut seen, template.id);
    }
}

diacraft_testkit_base::in_parts!(templates: part_1, part_2, part_3, part_4);

/// Every master of each stencil of the part `part`, hidden ones too and those they bring, written as one `.vssx` for each stencil.
fn built_in_stencils(part: usize) {
    let options = WriteOptions { variant: Some(Variant { kind: Kind::Stencil, macro_enabled: false }), ..WriteOptions::default() };
    let mut seen = Seen::default();
    for stencil in stencils().iter().skip(part).step_by(STENCIL_PARTS).filter(|stencil| !stencil.masters().is_empty()) {
        let mut drawing = Document::new_blank();
        for spec in stencil.masters() {
            ensure_master(&mut drawing, spec).unwrap_or_else(|why| panic!("{}: {why}", spec.id));
        }
        assert_figures_say_no_less(&drawing, stencil.id);
        let written = write_with(&drawing, None, &options).unwrap_or_else(|why| panic!("{}: {why}", stencil.id));
        look_at(&written.bytes, &mut seen, stencil.id);
    }
    println!("part {part}: {} shapes, {} open paths with arrowheads, {:?} say NoFill 0", seen.shapes, seen.paths, seen.said_filled);
    assert!(seen.shapes > 100, "the sweep looked at {} shapes", seen.shapes);
}

#[test]
fn every_built_in_stencil_holds_them_part_1() {
    built_in_stencils(0);
}

#[test]
fn every_built_in_stencil_holds_them_part_2() {
    built_in_stencils(1);
}

#[test]
fn every_built_in_stencil_holds_them_part_3() {
    built_in_stencils(2);
}

#[test]
fn every_built_in_stencil_holds_them_part_4() {
    built_in_stencils(3);
}

/// Lines, a corner and a connector with arrowheads, a picture, and a layer.
fn odg() -> Vec<u8> {
    let styles = "<draw:marker draw:name=\"Arrow\" svg:viewBox=\"0 0 20 30\" svg:d=\"M10 0l-10 30h20z\"/>\
<style:style style:name=\"arrows\" style:family=\"graphic\"><style:graphic-properties draw:marker-start=\"Arrow\" draw:marker-end=\"Arrow\" draw:fill=\"none\"/></style:style>";
    let line = "<draw:line draw:style-name=\"arrows\" draw:layer=\"layout\" svg:x1=\"1cm\" svg:y1=\"5cm\" svg:x2=\"6cm\" svg:y2=\"7cm\"><text:p/></draw:line>";
    let poly = "<draw:polyline draw:style-name=\"arrows\" draw:layer=\"layout\" svg:width=\"3cm\" svg:height=\"2cm\" svg:x=\"8cm\" svg:y=\"5cm\" svg:viewBox=\"0 0 3000 2000\" draw:points=\"0,0 3000,0 3000,2000\"><text:p/></draw:polyline>";
    let shapes = format!("{}{line}{poly}", rect("A", (1.0, 1.0, 4.0, 2.0), "hello"));
    Drawing::new().common(styles).page(&shapes).bytes()
}

fn drawio() -> Vec<u8> {
    let vertex = |id: &str, style: &str, x: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"100\" width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>"
        )
    };
    let edge = |id: &str, style: &str| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"a\" target=\"b\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
        )
    };
    let cells = [
        vertex("a", "", 100),
        vertex("b", "shape=cylinder3;", 400),
        vertex("c", "line;startArrow=classic;endArrow=classic;", 600),
        edge("d", "startArrow=oval;endArrow=classic;"),
        edge("e", "curved=1;endArrow=diamond;"),
        "<mxCell id=\"l\" value=\"Notes\" parent=\"0\"/>".to_owned(),
    ]
    .concat();
    format!(
        "<mxfile host=\"app.diagrams.net\"><diagram name=\"Page-1\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
    .into_bytes()
}

#[test]
fn a_drawing_of_each_other_format_holds_them() {
    let mermaid = b"flowchart LR\n  A[a] --> B{b}\n  B -.-> C((c))\n  C --- A\n".to_vec();
    let dot = b"digraph { a -> b; b -> c [arrowhead=diamond]; a -> a }".to_vec();
    let files: [(&str, Vec<u8>); 5] =
        [("a.odg", odg()), ("a.drawio", drawio()), ("a.excalidraw", diacraft_testkit::scenejson::mixed()), ("a.mmd", mermaid), ("a.dot", dot)];
    let mut seen = Seen::default();
    for (name, bytes) in files {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, name, &bytes);
        assert_figures_say_no_less(s.document().expect("the drawing"), name);
        look_at(&save_as_vsdx(&mut s, &dir), &mut seen, name);
    }
    assert!(seen.paths > 3 && seen.rows > 0, "{} paths, {} layer rows", seen.paths, seen.rows);
}
