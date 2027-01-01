//! A wide arrow or a pair of lines whose ends are on connection points, saved as an OpenDocument drawing and opened again: it has the cells, the formulas and the glue it had, is drawn as
//! it was, and follows its shapes.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Cells, Document, Owner, Resolver, RowKey, Shape, SheetRef, Value, WriteOrigin, connector_block};
use diacraft_engine::Session;
use diacraft_engine::draw::connector_path;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_edge_glue::{connects_of, doc, edge, opened, way};
use crate::run;
use crate::support::native_common::Dir;

/// The ends of an arrow from the right side of one box to the left side of another.
const SIDES: &str = "exitX=1;exitY=0.5;exitDx=0;exitDy=0;entryX=0;entryY=0.5;entryDx=0;entryDy=0;";

/// The end of an arrow under the middle of a box.
const UNDER: &str = "entryX=0.5;entryY=1;";

const WIDE: &str = "shape=flexArrow;endArrow=classic;";

/// The cells of the heads of a line.
const HEADS: [&str; 2] = ["BeginArrow", "EndArrow"];

/// What an arrow is: every cell of its own and of the rows of its sections, by where it stands, its heads as the drawing shows them and its rows of glue. The
/// outline it is drawn as is among the sections.
struct Held {
    cells: BTreeMap<String, Cell>,
    heads: [f64; 2],
    glue: Vec<String>,
}

/// A box of 80 by 40 of `style` in the group `parent` (`1` is the page).
fn box_of(id: &str, x: f64, y: f64, style: &str, parent: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>"
    )
}

/// The free end of a connector.
fn place(kind: &str, x: f64, y: f64) -> String {
    format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"{kind}\"/>")
}

/// Boxes `a` and `b` of the styles `a` and `b`, level with each other, and the connector `e` from one to the other.
fn between_styled(a: &str, b: &str, style: &str, inside: &str) -> String {
    format!("{}{}{}", box_of("a", 100.0, 100.0, a, "1"), box_of("b", 300.0, 100.0, b, "1"), edge("e", style, "a", "b", inside))
}

fn between(style: &str, inside: &str) -> String {
    between_styled("", "", style, inside)
}

/// A box `b` and the connector `e` of `style` from a free place under it to its under side, the box in `of_box` and the connector in `of_edge`: `g` is a group at (200, 200).
fn under(style: &str, of_box: &str, of_edge: &str) -> String {
    let at = |of: &str| if of == "g" { 0.0 } else { 200.0 };
    let (bx, ex) = (at(of_box), at(of_edge));
    let ends = format!("{}{}", place("sourcePoint", ex + 20.0, ex + 80.0), place("targetPoint", ex + 20.0, ex + 30.0));
    let group = if of_box == "g" || of_edge == "g" {
        "<mxCell id=\"g\" value=\"\" style=\"group\" vertex=\"1\" connectable=\"0\" parent=\"1\"><mxGeometry x=\"200\" y=\"200\" width=\"100\" height=\"100\" as=\"geometry\"/></mxCell>"
    } else {
        ""
    };
    let edge = edge("e", style, "", "b", &ends).replace("parent=\"1\"", &format!("parent=\"{of_edge}\""));
    format!("{group}{}{edge}", box_of("b", bx, bx, "", of_box))
}

/// Every shape of the first page that is drawn as an outline along its route, members of groups among them, by their `ID`s.
fn arrows(doc: &Document) -> Vec<Arc<Shape>> {
    let page = doc.first_foreground_page().expect("a page");
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().collect();
    let mut out = Vec::new();
    while let Some(shape) = stack.pop() {
        if connector_block::has_outline(&shape.sheet) {
            out.push(Arc::clone(shape));
        }
        stack.extend(shape.children.iter());
    }
    out.sort_by_key(|shape| shape.id);
    assert!(!out.is_empty(), "no wide arrow on the page");
    out
}

fn add(out: &mut BTreeMap<String, Cell>, at: &str, cells: &Cells) {
    for (name, cell) in cells {
        out.insert(format!("{at}{}", name.as_str()), cell.clone());
    }
}

/// The heads of the shape `id` of the first page, its own or its styles': 0 where nothing says one.
fn heads(doc: &Document, id: u32) -> [f64; 2] {
    let page = doc.first_foreground_page().expect("a page").id;
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).expect("the arrow"));
    let resolver = Resolver::new(doc);
    HEADS.map(|name| {
        let found = resolver.resolve(&at, &CellAddr::direct(name));
        found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()?.number())).unwrap_or(0.0)
    })
}

fn held(doc: &Document) -> Vec<Held> {
    let one = |shape: &Arc<Shape>| {
        let mut cells = BTreeMap::new();
        add(&mut cells, "", &shape.sheet.cells);
        for section in shape.sheet.sections.iter().filter(|s| !s.del) {
            let key = format!("{}{:?}/", section.name.as_str(), section.ix);
            add(&mut cells, &key, &section.cells);
            for row in section.rows.iter().filter(|r| !r.del) {
                add(&mut cells, &format!("{key}{:?}{:?}/", row.ix, row.name), &row.cells);
            }
        }
        let glue = connects_of(doc, shape.id)
            .iter()
            .map(|c| format!("{:?} {:?} to {} {:?} {:?}", c.from_cell, c.from_part, c.to_sheet, c.to_cell, c.to_part))
            .collect();
        Held { cells, heads: heads(doc, shape.id), glue }
    };
    arrows(doc).iter().map(one).collect()
}

/// `got` has every cell of `want`, with its formula and its value, no formula of its own that `want` lacks, and the same glue.
fn assert_same(want: &[Held], got: &[Held], what: &str) {
    assert_eq!(want.len(), got.len(), "{what}: the arrows");
    for (want, got) in want.iter().zip(got) {
        assert_eq!(got.heads, want.heads, "{what}: the heads");
        for (at, cell) in &want.cells {
            // A head that is none is no marker in the file, and a read gives it no cell: the heads shown, above, are what counts.
            if HEADS.contains(&at.as_str()) && !got.cells.contains_key(at) && cell.formula.text().is_none() {
                continue;
            }
            let back = got.cells.get(at).unwrap_or_else(|| panic!("{what}: no {at}, which was {cell:?}"));
            assert_eq!(back.formula.text(), cell.formula.text(), "{what}: the formula of {at}");
            match (cell.value.as_ref().and_then(Value::number), back.value.as_ref().and_then(Value::number)) {
                (Some(was), Some(is)) => assert!((was - is).abs() <= 1e-6, "{what}: {at} is {is}, not {was}"),
                _ => assert_eq!(back.value, cell.value, "{what}: {at}"),
            }
        }
        for (at, cell) in &got.cells {
            assert!(cell.formula.text().is_none() || want.cells.contains_key(at), "{what}: {at} has a formula of its own, {cell:?}");
        }
        assert_eq!(got.glue, want.glue, "{what}: the glue");
    }
}

/// The drawing of the file `path` in a session of its own.
fn open(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The drawing of `s` saved as `.odg` and opened again is the arrow that `s` holds.
fn comes_back(s: &mut Session, dir: &Dir, what: &str) -> Session {
    let want = held(doc(s));
    let path = dir.path("arrow.odg");
    run(s, "file.save_as", json!({ "path": path }));
    let back = open(&path);
    assert_same(&want, &held(doc(&back)), what);
    back
}

fn saved_and_opened(cells: &str, what: &str) {
    let (mut s, dir) = opened(cells);
    assert!(held(doc(&s)).iter().any(|arrow| !arrow.glue.is_empty()), "{what}: glued");
    comes_back(&mut s, &dir, what);
}

#[test]
fn a_wide_arrow_on_connection_points_is_saved_as_an_opendocument_drawing_and_comes_back() {
    let wide = format!("{WIDE}{SIDES}");
    let below = format!("{}{}", box_of("a", 100.0, 100.0, "", "1"), box_of("b", 100.0, 300.0, "", "1"));
    let cases = [
        ("both ends", between(&wide, "")),
        (
            "the begin alone",
            format!(
                "{}{}",
                box_of("a", 100.0, 100.0, "", "1"),
                edge("e", &format!("{WIDE}exitX=1;exitY=0.5;"), "a", "", &place("targetPoint", 290.0, 260.0))
            ),
        ),
        (
            "the end alone",
            format!(
                "{}{}",
                box_of("b", 300.0, 100.0, "", "1"),
                edge("e", &format!("{WIDE}entryX=0;entryY=0.5;"), "", "b", &place("sourcePoint", 190.0, 200.0))
            ),
        ),
        ("a block arrow", between(&format!("shape=arrow;{SIDES}"), "")),
        ("a pair of lines", between(&format!("shape=link;{SIDES}"), "")),
        ("from below to above", format!("{below}{}", edge("e", &format!("{WIDE}exitX=0.5;exitY=1;entryX=0.5;entryY=0;"), "a", "b", ""))),
        ("right angles", between(&format!("{wide}edgeStyle=orthogonalEdgeStyle;"), "")),
        ("a bend", between(&wide, &way(&[(240.0, 180.0)]))),
        ("two heads", between(&format!("shape=flexArrow;startArrow=block;endArrow=classic;{SIDES}"), "")),
        ("under one box", under(&format!("shape=flexArrow;{UNDER}"), "1", "1")),
        ("a named style", under(&format!("arrow;{UNDER}"), "1", "1")),
        // Glued to the box itself: saved before too, and it stays so.
        ("no connection point", under("shape=flexArrow;", "1", "1")),
    ];
    for (what, cells) in &cases {
        saved_and_opened(cells, what);
    }
}

#[test]
fn an_arrow_or_the_box_it_enters_in_a_group_is_saved_as_an_opendocument_drawing() {
    let style = format!("shape=flexArrow;{UNDER}");
    for (what, of_box, of_edge) in [("both in a group", "g", "g"), ("the arrow in a group", "1", "g"), ("the box in a group", "g", "1")] {
        saved_and_opened(&under(&style, of_box, of_edge), what);
    }
}

#[test]
fn an_arrow_on_a_turned_a_mirrored_a_rounded_or_a_slanted_box_is_saved_as_an_opendocument_drawing() {
    let wide = format!("{WIDE}{SIDES}");
    let parallelogram = "shape=parallelogram;perimeter=parallelogramPerimeter;";
    let targets =
        [("turned", "rotation=30;"), ("mirrored", "flipH=1;"), ("rounded", "rounded=1;"), ("slanted", parallelogram), ("an ellipse", "ellipse;")];
    for (what, style) in targets {
        saved_and_opened(&between_styled(style, style, &wide, ""), what);
    }
}

/// How many connection points the shape `id` of the first page has.
fn points(doc: &Document, id: u32) -> usize {
    let page = doc.first_foreground_page().expect("a page");
    let shape = page.shapes.iter().find(|s| s.id == id).expect("the box");
    let sections = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection");
    sections.map(|s| s.rows.iter().filter(|r| !r.del).count()).sum()
}

/// One more connection point for the shape `id` of the first page, with the name `Mine`, at its lower left corner.
fn named_point(s: &mut Session, id: u32) {
    let page = doc(s).first_foreground_page().expect("a page").id;
    let written = s.edit("a named point", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), id).expect("the box"));
        for cell in ["X", "Y"] {
            let at = CellAddr::in_row("Connection", None, RowKey::name("Mine"), cell);
            d.write_cell(&sheet, &at, CellEdit::Cell(Cell::constant(Value::from_text("0"))), WriteOrigin::Drawing).expect("a cell of the row");
        }
        Ok(())
    });
    written.expect("the row is written");
}

/// The `ID`s of the shapes the arrows are glued to, each once.
fn targets(doc: &Document) -> Vec<u32> {
    let mut out: Vec<u32> = arrows(doc).iter().flat_map(|arrow| connects_of(doc, arrow.id)).map(|c| c.to_sheet).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Where the ends of the arrows are, as their cells say.
fn ends(doc: &Document) -> Vec<f64> {
    let cell = |shape: &Arc<Shape>, name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    arrows(doc).iter().flat_map(|a| ["BeginX", "BeginY", "EndX", "EndY"].map(|name| cell(a, name).expect("an end"))).collect()
}

#[test]
fn an_arrow_of_an_opened_drawing_follows_its_box_and_is_saved_into_the_drawing_again() {
    let wide = format!("{WIDE}{SIDES}");
    let cases = [
        ("both ends", between(&wide, "")),
        ("right angles", between(&format!("{wide}edgeStyle=orthogonalEdgeStyle;"), "")),
        ("a pair of lines", between(&format!("shape=link;{SIDES}"), "")),
        ("the box in a group", under(&format!("shape=flexArrow;{UNDER}"), "g", "1")),
        ("both in a group", under(&format!("shape=flexArrow;{UNDER}"), "g", "g")),
    ];
    for (what, cells) in &cases {
        let (mut s, dir) = opened(cells);
        let mut back = comes_back(&mut s, &dir, what);
        let before = ends(doc(&back));
        let target = *targets(doc(&back)).last().expect("a box");
        for s in [&mut s, &mut back] {
            run(s, "shape.move", json!({ "ids": [target], "dx": 0.5, "dy": -1.0 }));
        }
        assert_ne!(ends(doc(&back)), before, "{what}: the arrow follows");
        let (moved, moved_back) = (held(doc(&s)), held(doc(&back)));
        if *what == "right angles" {
            // A line of an `.odg` drawing turns half way between its ends, and any other near one of them.
            assert_eq!((&moved[0].heads, &moved[0].glue), (&moved_back[0].heads, &moved_back[0].glue), "{what}, moved");
            for (s, turn) in [(&s, 0.1875), (&back, 0.85)] {
                let route = connector_path(doc(s), 1, arrows(doc(s))[0].id).expect("a route").points;
                assert!(
                    route.len() == 4 && (route[1].0 - route[0].0 - turn).abs() < 1e-6,
                    "{what}, moved: {route:?} does not turn {turn} from its begin"
                );
            }
        } else {
            assert_same(&moved, &moved_back, &format!("{what}, moved"));
        }
        let want = held(doc(&back));
        run(&mut back, "file.save", json!({}));
        assert_same(&want, &held(doc(&open(&dir.path("arrow.odg")))), &format!("{what}, saved again"));
    }
}

#[test]
fn the_arrow_of_a_vsdx_file_and_of_diacrafts_own_is_saved_as_an_opendocument_drawing() {
    let wide = format!("{WIDE}{SIDES}");
    for kind in ["vsdx", "diacraft"] {
        for (what, cells) in [("both ends", between(&wide, "")), ("both in a group", under(&format!("shape=flexArrow;{UNDER}"), "g", "g"))] {
            let (mut first, dir) = opened(&cells);
            let path = dir.path(&format!("arrow.{kind}"));
            run(&mut first, "file.save_as", json!({ "path": path }));
            let mut s = open(&path);
            comes_back(&mut s, &dir, &format!("{what} of a {kind} file"));
        }
    }
}

#[test]
fn an_arrow_on_a_point_of_a_box_whose_points_were_changed_is_saved_as_an_opendocument_drawing() {
    let cells = between(&format!("{WIDE}{SIDES}"), "");
    let glued = |s: &Session, arrow: u32, to: u32| connects_of(doc(s), arrow).iter().find(|c| c.to_sheet == to).and_then(|c| c.to_part);

    // Another point of the box deleted: the rows move.
    let (mut s, dir) = opened(&cells);
    let (first, arrow) = (targets(doc(&s))[0], arrows(doc(&s))[0].id);
    let part = glued(&s, arrow, first).expect("glued to a point");
    run(&mut s, "sheet.delete_row", json!({ "id": first, "section": "Connection", "row": if part == 100 { 2 } else { 1 } }));
    assert!(glued(&s, arrow, first).is_some_and(|part| part >= 100), "still on a point");
    comes_back(&mut s, &dir, "a point deleted beside it");

    // A point with a name after the others, as a file may hold one (no command adds a name to numbered rows): the end is moved to it.
    let (mut s, dir) = opened(&cells);
    let (first, arrow) = (targets(doc(&s))[0], arrows(doc(&s))[0].id);
    let added = points(doc(&s), first);
    named_point(&mut s, first);
    assert_eq!(points(doc(&s), first), added + 1);
    run(&mut s, "connector.reconnect", json!({ "id": arrow, "end": "begin", "target": { "id": first, "point": added } }));
    assert_eq!(glued(&s, arrow, first), u32::try_from(100 + added).ok(), "on the point with the name");
    comes_back(&mut s, &dir, "a named point");
}

#[test]
fn two_arrows_on_one_point_are_saved_as_an_opendocument_drawing() {
    let wide = format!("{WIDE}{SIDES}");
    let cells = format!(
        "{}{}{}{}{}",
        box_of("a", 100.0, 100.0, "", "1"),
        box_of("b", 300.0, 100.0, "", "1"),
        box_of("c", 100.0, 300.0, "", "1"),
        edge("e", &wide, "a", "b", ""),
        edge("f", &wide, "c", "b", "")
    );
    let (mut s, dir) = opened(&cells);
    assert_eq!(held(doc(&s)).len(), 2);
    comes_back(&mut s, &dir, "two arrows on one point");
}
