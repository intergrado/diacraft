//! The rows of a path are 1, 2, 3 in a VSDX file, whatever numbers the drawing has them under. The program that opens the file counts them from 1: a path that starts at 0 is not shown there, and one with
//! a gap is drawn askew. The drawing in the window goes on with its own numbers, so each save after the first has to number it in the same way.

mod every_source;

use std::collections::BTreeMap;

use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, Lookup, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, SheetRef, Value as Held,
};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, geometry};
use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const PAGE: &str = concat!("/vis", "io/pages/page1.xml");
const MASTER: &str = concat!("/vis", "io/masters/master1.xml");
const MASTERS: &str = concat!("/vis", "io/masters/masters.xml");

/// The path of an old drawing file: rows 1, 2, 3, 5, 6 and 8. The third row names the one after the gap, and the last one the first.
const PATH: &str = "<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X F='Width'>3</X><Y>0</Y></LineTo>\
     <LineTo IX='3'><X F='Geometry1.X5'>2.5</X><Y>1</Y></LineTo><LineTo IX='5'><X>2.5</X><Y>2</Y></LineTo>\
     <LineTo IX='6'><X>0</X><Y>2</Y></LineTo><LineTo IX='8'><X F='Geometry1.X1'>0</X><Y F='Geometry1.Y1'>0</Y></LineTo></Geom>";

fn frame(pin: u32) -> String {
    format!(
        "<XForm><PinX>{pin}</PinX><PinY>4</PinY><Width>3</Width><Height>2</Height><LocPinX F='Width*0.5'>1.5</LocPinX><LocPinY F='Height*0.5'>1</LocPinY></XForm>"
    )
}

/// An old drawing file: shape 1 with the path, shape 2 with a formula on it, and the shapes 3 and 4 on a master with the path, of which 3 has row 5 as its own and 4 deletes row 6.
///
/// Shape 3 has row 3 too once it is opened. The open works out what the shape takes from its master, and the master's `Geometry1.X5` in row 3 is the shape's own row 5 there: 2, where the master has
/// 2.5. A result that is not the master's is held by the shape in a row of its own, with the formula left to the master.
fn old_drawing() -> String {
    let master = format!(
        "<Masters><Master ID='1' NameU='Tag' Name='Tag'><Shapes><Shape ID='5' Type='Shape'>{}{PATH}</Shape></Shapes></Master></Masters>",
        frame(2)
    );
    let own = "<Geom IX='0'><LineTo IX='5'><X>2</X><Y>2</Y></LineTo></Geom>";
    let less = "<Geom IX='0'><LineTo IX='6' Del='1'/></Geom>";
    let shapes = [
        format!("<Shape ID='1' Type='Shape'>{}{PATH}</Shape>", frame(2)),
        "<Shape ID='2' Type='Shape'><XForm><PinX F='Sheet.1!Geometry1.X6+7'>7</PinX><PinY>6</PinY><Width>1</Width><Height>1</Height></XForm></Shape>"
            .to_owned(),
        format!("<Shape ID='3' Type='Shape' Master='1'>{}{own}</Shape>", frame(5)),
        format!("<Shape ID='4' Type='Shape' Master='1'>{}{less}</Shape>", frame(8)),
    ]
    .concat();
    document(&format!(
        "{master}<Pages><Page ID='1' NameU='P' Name='P'><PageSheet><PageProps><PageWidth>11</PageWidth><PageHeight>8.5</PageHeight></PageProps></PageSheet><Shapes>{shapes}</Shapes></Page></Pages>"
    ))
}

fn opened(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write(name, bytes) }));
    s
}

/// Saves the drawing by the command `id`, and asks that the check after the save found no difference.
fn save(s: &mut Session, id: &str, params: Value) {
    let saved = run(s, id, params);
    assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{saved}");
}

fn file_of(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

fn first_path() -> SectionKey {
    SectionKey::new("Geometry", Some(0))
}

/// The rows of the first path that `shape` holds itself, a deleted one with a minus sign.
fn rows_of(shape: &Shape) -> String {
    let rows = shape.sheet.section(&first_path()).into_iter().flat_map(|section| section.rows.iter());
    rows.map(|row| format!("{}{} ", if row.del { "-" } else { "" }, row.ix.unwrap())).collect::<String>().trim_end().to_owned()
}

fn shape(d: &Document, id: u32) -> &Shape {
    d.page(1).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap()
}

/// The rows of the shapes 1, 3 and 4 and of the master.
fn rows(d: &Document) -> [String; 4] {
    [rows_of(shape(d, 1)), rows_of(shape(d, 3)), rows_of(shape(d, 4)), rows_of(d.masters.get(0).unwrap().shapes.get(0).unwrap())]
}

/// The points that each shape draws, in the order it draws them.
fn points(d: &Document) -> Vec<Vec<(String, f64, f64)>> {
    [1, 3, 4].map(|id| geometry(d, id)).to_vec()
}

/// The formula in the cell `name` of the row `row` of the first path of shape 1.
fn formula(d: &Document, row: u32, name: &str) -> String {
    match shape(d, 1).sheet.lookup(&CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), name)) {
        Lookup::Found(Cell { formula: FormulaSlot::Local(formula), .. }) => formula.source.to_string(),
        other => panic!("row {row} {name}: {other:?}"),
    }
}

/// The value of the `X` that shape 3 holds in the row `row` with the formula of its master.
fn worked_out(d: &Document, row: u32) -> String {
    match shape(d, 3).sheet.lookup(&CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), "X")) {
        Lookup::Found(Cell { formula: FormulaSlot::Inherit, value: Some(value), .. }) => value.text().to_owned(),
        other => panic!("row {row}: {other:?}"),
    }
}

#[test]
fn an_old_drawing_with_gaps_is_saved_with_the_rows_counted() {
    let dir = Dir::new();
    let mut s = opened(&dir, "old.vdx", old_drawing().as_bytes());
    let read = doc(&s).clone();
    assert_eq!(rows(&read), ["1 2 3 5 6 8", "3 5", "-6", "1 2 3 5 6 8"], "the drawing in the window keeps the numbers of its file");
    assert_eq!(worked_out(&read, 3), "2");
    save(&mut s, "file.save_as", json!({ "path": dir.path("new.vsdx") }));
    assert_eq!(rows(doc(&s)), rows(&read));
    let file = file_of(&dir, "new.vsdx");
    assert_eq!(rows(&file), ["1 2 3 4 5 6", "3 4", "-5", "1 2 3 4 5 6"]);
    assert_eq!(worked_out(&file, 3), "2");
    assert_eq!(points(&file), points(&read));
    assert_eq!(
        (formula(&file, 3, "X"), formula(&file, 6, "X"), formula(&file, 6, "Y")),
        ("Geometry1.X4".into(), "Geometry1.X1".into(), "Geometry1.Y1".into())
    );
    let pin = shape(&file, 2).sheet.cells.get("PinX").unwrap();
    assert!(matches!(&pin.formula, FormulaSlot::Local(formula) if &*formula.source == "Sheet.1!Geometry1.X5+7"), "{pin:?}");
    // Opened again, what a formula names is worked out from the row it named before.
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("new.vsdx") }));
    run(&mut back, "sheet.set_cell", json!({ "id": 1, "page": 1, "cell": "Geometry1.X4", "formula": "2.25" }));
    assert_eq!(geometry(doc(&back), 1)[2].1, 2.25);
}

/// The drawing in the window has the rows 1, 2, 3, 5, 6, 8 and its file has 1 to 6, and each save compares the two.
#[test]
fn a_save_after_the_first_changes_what_was_edited_and_nothing_else() {
    let dir = Dir::new();
    let mut s = opened(&dir, "old.vdx", old_drawing().as_bytes());
    save(&mut s, "file.save_as", json!({ "path": dir.path("new.vsdx") }));
    let first = dir.read("new.vsdx");
    save(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("new.vsdx"), first, "a save with no edit");

    // The point after the gap is moved, in the shape alone and in the one on the master.
    for id in [1, 3] {
        run(&mut s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "Geometry1.Y5", "formula": "1.75" }));
    }
    save(&mut s, "file.save", json!({}));
    let moved = file_of(&dir, "new.vsdx");
    assert_eq!(rows(&moved), ["1 2 3 4 5 6", "3 4", "-5", "1 2 3 4 5 6"]);
    assert_eq!((geometry(&moved, 1)[3].2, geometry(&moved, 3)[3].2), (1.75, 1.75));
    assert_eq!(points(&moved), points(doc(&s)));
    let (before, after) = (parts(&first), parts(&dir.read("new.vsdx")));
    assert_ne!(before[PAGE], after[PAGE]);
    for part in [MASTER, MASTERS] {
        assert_eq!(before[part], after[part], "{part}: no master was changed, so its icon is the one it had");
    }

    // The edits are undone: the page is the one of the first save.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s, "file.save", json!({}));
    let undone = parts(&dir.read("new.vsdx"));
    for part in [PAGE, MASTER, MASTERS] {
        assert_eq!(before[part], undone[part], "{part}");
    }
    assert_eq!(rows(doc(&s)), ["1 2 3 5 6 8", "3 5", "-6", "1 2 3 5 6 8"]);
}

/// A drawing whose paths start at 0, as an earlier version read a scene and saved it in DiaCraft's own format.
#[test]
fn a_drawing_with_rows_from_zero_is_saved_with_rows_from_one() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.edit("A path from 0", |doc| {
        let number = |text: &str| Cell::constant(Held::from_text(text));
        let mut path = Section::new("Geometry", Some(0));
        for (ix, (kind, x, y)) in (0_u32..).zip([("MoveTo", "0", "0"), ("LineTo", "2", "0"), ("LineTo", "2", "1"), ("LineTo", "0", "0")]) {
            path.rows.push(Row::indexed(ix, Some(kind), vec![("X", number(x)), ("Y", number(y))]));
        }
        let mut shape = Shape::new(1);
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        for (name, value) in [("PinX", "3"), ("PinY", "3"), ("Width", "2"), ("Height", "1"), ("LocPinX", "1"), ("LocPinY", "0.5")] {
            sheet.cells.insert(name.into(), number(value));
        }
        sheet.sections.push(std::sync::Arc::new(path));
        std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(vec![std::sync::Arc::new(shape)]);
        Ok(())
    })
    .unwrap();
    run(&mut s, "file.save_as", json!({ "path": dir.path("scene.diacraft") }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path("scene.diacraft") }));
    let drawn = geometry(doc(&s), 1);
    assert_eq!((rows_of(shape(doc(&s), 1)).as_str(), drawn.len()), ("0 1 2 3", 4));
    save(&mut s, "file.save_as", json!({ "path": dir.path("scene.vsdx") }));
    let file = file_of(&dir, "scene.vsdx");
    assert_eq!((rows_of(shape(&file, 1)), geometry(&file, 1)), ("1 2 3 4".to_owned(), drawn));
}

/// A file of another program with gaps in a path: what nobody edits is not touched, and a path that loses a row is counted.
#[test]
fn a_file_of_another_program_keeps_its_gaps_where_nothing_is_edited() {
    let row = |kind: &str, ix: u32, x: &str, y: &str| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#);
    let path = [row("MoveTo", 1, "0", "0"), row("LineTo", 2, "2", "0"), row("LineTo", 4, "2", "1"), row("LineTo", 7, "0", "0")].concat();
    let one = |id: u32| {
        format!(
            r#"<Shape ID="{id}" Type="Shape"><Cell N="PinX" V="{id}"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Section N="Geometry" IX="0">{path}</Section></Shape>"#
        )
    };
    let dir = Dir::new();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&[one(1), one(2)].concat())).build();
    let mut s = opened(&dir, "theirs.vsdx", &bytes);
    run(&mut s, "shape.move", json!({ "ids": [2], "dx": 1, "dy": 0 }));
    save(&mut s, "file.save", json!({}));
    let file = file_of(&dir, "theirs.vsdx");
    assert_eq!((rows_of(shape(&file, 1)).as_str(), rows_of(shape(&file, 2)).as_str()), ("1 2 4 7", "1 2 4 7"));
    s.edit("One row less", |doc| {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let sheet = &mut std::sync::Arc::make_mut(page.shapes.get_mut(1).unwrap()).sheet;
        std::sync::Arc::make_mut(sheet).section_mut(&first_path()).unwrap().retain_rows(|row| row.ix != Some(2));
        Ok(())
    })
    .unwrap();
    save(&mut s, "file.save", json!({}));
    let file = file_of(&dir, "theirs.vsdx");
    assert_eq!((rows_of(shape(&file, 1)).as_str(), rows_of(shape(&file, 2)).as_str()), ("1 2 4 7", "1 2 3"));
    assert_eq!(geometry(&file, 2), geometry(doc(&s), 2));
}

/// The paths that do not count 1, 2, 3 and on, in the masters of `d` and in the shapes on its pages, of which one that stands for a shape of a master is asked with its master's rows. → how many
/// paths were looked at.
pub(crate) fn uncounted(d: &Document, wrong: &mut Vec<String>) -> usize {
    let resolver = Resolver::new(d);
    let mut seen = 0_usize;
    let mut look = |what: &str, shape: &Shape, sheet: Option<SheetRef>| {
        for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del) {
            seen += 1;
            let key = SectionKey::new("Geometry", section.ix);
            let rows: Vec<Option<u32>> = match &sheet {
                None => section.rows.iter().map(|row| row.ix).collect(),
                // A row that the shape deletes leaves its place in the count.
                Some(sheet) => {
                    let gone = section.rows.iter().filter(|row| row.del).map(|row| row.ix);
                    let shown = resolver.effective_rows(sheet, &key).unwrap_or_default();
                    let shown = shown.iter().map(|row| if let RowKey::Ix(ix) = &row.key { Some(*ix) } else { None });
                    let mut rows: Vec<Option<u32>> = shown.chain(gone).collect();
                    rows.sort_unstable();
                    rows
                }
            };
            if !rows.iter().zip(1_u32..).all(|(row, ix)| *row == Some(ix)) {
                wrong.push(format!("{what} shape {} path {:?}: {rows:?}", shape.id, section.ix));
            }
        }
    };
    for master in d.masters.iter() {
        master.shapes.walk().for_each(|(shape, _)| look(&format!("master {}", master.id), shape, None));
    }
    for page in d.pages.iter() {
        for (shape, _) in page.shapes.walk() {
            let linked = shape.master.is_some() || shape.master_shape.is_some();
            let at = linked.then(|| resolver.find_shape(diacraft_doc::Owner::Page(page.id), shape.id)).flatten().map(SheetRef::Shape);
            look(&format!("page {}", page.id), shape, at);
        }
    }
    seen
}
