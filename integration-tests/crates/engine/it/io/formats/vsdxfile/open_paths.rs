//! **An open path with nothing to fill is written to a `.vsdx` as not filled** (`NoFill` 1): the program that opens the file draws the arrowheads of such a path alone. A path that DiaCraft
//! draws filled and a closed one keep what they have. The saves after it keep the cell, and a file that has none keeps its bytes for all that was not edited.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeRef, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use diacraft_testkit::mxfile::encode;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::io::disk::vsdx_master_pictures::{RED, shows};
use crate::stencil::store::stencil_open::{CT_STENCIL, open as open_stencil};
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, rect_on};
use crate::{blank_session, run};

const STYLES: &str = "<style:style style:name=\"red\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"solid\" draw:fill-color=\"#ff0000\"/></style:style>\
<style:style style:name=\"hollow\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"none\"/></style:style>";

const PAGE: &str = r#"<Cell N="PageWidth" V="8"/><Cell N="PageHeight" V="6"/>"#;

/// An edit of a shape that gives it more points or a fill, with what its master holds and the pattern of the master's fill.
struct Edit {
    what: &'static str,
    shapes: String,
    run: fn(&mut Session, u64),
}

/// A straight line `name` from (1, `y`) to (5, `y` + 1) centimetres, on the style `style`.
fn line(name: &str, style: &str, y: u32) -> String {
    let to = y + 1;
    format!(
        "<draw:line draw:style-name=\"{style}\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"{name}\" svg:x1=\"1cm\" svg:y1=\"{y}cm\" svg:x2=\"5cm\" svg:y2=\"{to}cm\"><text:p/></draw:line>"
    )
}

/// A path `path` of a box of 21600 by 21600, on the style `style`.
fn outline(name: &str, style: &str, x: u32, path: &str) -> String {
    format!(
        "<draw:custom-shape draw:style-name=\"{style}\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"{name}\" svg:width=\"2cm\" svg:height=\"2cm\" svg:x=\"{x}cm\" svg:y=\"12cm\"><text:p/>\
<draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"non-primitive\" draw:enhanced-path=\"{path}\"/></draw:custom-shape>"
    )
}

/// An open path of two sides of a box, on the style `style`.
fn corner(name: &str, style: &str, x: u32) -> String {
    outline(name, style, x, "M 0 0 L 21600 0 21600 21600 N")
}

/// A plain line, a line on a filled style, an open corner that is filled, one that is not, and a rectangle.
fn odg() -> Vec<u8> {
    let shapes = [
        line("Plain", "hollow", 1),
        line("Red", "red", 4),
        corner("Filled", "red", 8),
        corner("Hollow", "hollow", 12),
        rect_on("hollow", "Box", (12.0, 3.0, 4.0, 2.0), ""),
    ]
    .concat();
    Drawing::new().common(STYLES).page(&shapes).bytes()
}

/// A stencil of the two sides of a box, closed or not, drawn filled and stroked.
fn stencil(closed: bool) -> String {
    let close = if closed { "<close/>" } else { "" };
    format!(
        "<shape w=\"100\" h=\"50\" aspect=\"variable\"><foreground><path><move x=\"0\" y=\"0\"/><line x=\"100\" y=\"0\"/><line x=\"100\" y=\"50\"/>{close}</path><fillstroke/></foreground></shape>"
    )
}

/// Three shapes of stencils: an open one with no fill, an open one that is filled and a closed one with no fill, each saying its own name.
fn drawio() -> Vec<u8> {
    let cell = |id: u32, name: &str, fill: &str, closed: bool| {
        let y = 100 * id;
        format!(
            "<mxCell id=\"{id}\" value=\"{name}\" style=\"shape=stencil({});fillColor={fill};strokeColor=#000000;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"{y}\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>",
            encode(&stencil(closed))
        )
    };
    let cells = [cell(2, "hollow", "none", false), cell(3, "filled", "#ff0000", false), cell(4, "closed", "none", true)].concat();
    format!(
        "<mxfile host=\"app.diagrams.net\"><diagram name=\"Page-1\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
    .into_bytes()
}

fn read(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the written file opens").0
}

/// The words of a shape and of its members.
fn says(shape: &Shape, word: &str) -> bool {
    let own = shape.text.as_deref().is_some_and(|text| text.parts.iter().any(|part| matches!(part, TextPart::Chars(chars) if chars.trim() == word)));
    own || shape.children.iter().any(|member| says(member, word))
}

/// `NoFill` in effect, as true or false, of each `Geometry` section of the shape at `at` and of its members.
fn no_fill_at(resolver: &Resolver<'_>, shape: &Shape, at: &ShapeRef, out: &mut Vec<bool>) {
    let sheet = SheetRef::Shape(at.clone());
    for section in resolver.effective_sections(&sheet, "Geometry").expect("the shape") {
        let held = resolver.resolve(&sheet, &CellAddr::in_section("Geometry", section.ix, "NoFill"));
        out.push(held.and_then(|held| held.value.cell).and_then(|cell| cell.value.as_ref()).is_some_and(|value| value.number() == Some(1.0)));
    }
    for (index, member) in shape.children.iter().enumerate() {
        let mut path = at.path.clone();
        path.push(u32::try_from(index).expect("a member"));
        no_fill_at(resolver, member, &ShapeRef { owner: at.owner, path }, out);
    }
}

/// [`no_fill_at`] for the top-level shape of the first page that `wanted` takes.
fn no_fill(doc: &Document, wanted: impl Fn(&Shape) -> bool) -> Vec<bool> {
    let page = doc.pages.get(0).expect("a page");
    let (index, shape) = page.shapes.iter().enumerate().find(|(_, shape)| wanted(shape)).expect("the shape");
    let mut out = Vec::new();
    let at = ShapeRef { owner: Owner::Page(page.id), path: vec![u32::try_from(index).expect("a shape")] };
    no_fill_at(&Resolver::new(doc), shape, &at, &mut out);
    assert!(!out.is_empty(), "the shape has a path");
    out
}

fn named(doc: &Document, name: &str) -> Vec<bool> {
    no_fill(doc, |shape| shape.name_u.as_deref() == Some(name))
}

fn saying(doc: &Document, word: &str) -> Vec<bool> {
    no_fill(doc, |shape| says(shape, word))
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

fn save(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save", json!({}));
    dir.read(name)
}

fn set(s: &mut Session, name: &str, cell: &str, formula: &str) {
    let id = id_of(s.document().expect("a drawing"), 0, name);
    run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
}

/// `bytes` packed again with no `NoFill` cell in its pages, which is a file as an earlier DiaCraft wrote it.
fn without_no_fill(bytes: &[u8]) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).expect("a package");
    let mut zip = PackageWriter::new(package.content_types_bytes()).expect("a package");
    let mut taken = 0;
    for name in package.parts() {
        let mut part = package.part(name).expect("a part").to_vec();
        if name.contains("/pages/page") {
            let text = String::from_utf8(part).expect("XML");
            let cells = ["<Cell N=\"NoFill\" V=\"1\"/>", "<Cell N='NoFill' V='1'/>"];
            taken += cells.iter().map(|cell| text.matches(cell).count()).sum::<usize>();
            part = cells.iter().fold(text, |text, cell| text.replace(cell, "")).into_bytes();
        }
        zip.add_with(name, &part, Some(false)).expect("a part");
    }
    assert!(taken > 0, "the file had the cell");
    zip.finish().expect("a package")
}

/// Which parts of two packages differ, with the text around the first byte that does; nothing when they hold the same parts.
pub(crate) fn difference(a: &[u8], b: &[u8]) -> String {
    let (a, b) = (Package::read(a, &Limits::default()).expect("a package"), Package::read(b, &Limits::default()).expect("a package"));
    let around = |part: &[u8], at: usize| String::from_utf8_lossy(&part[at.saturating_sub(300)..part.len().min(at + 200)]).into_owned();
    let mut said = String::new();
    for name in a.parts() {
        let (old, new) = (a.part(name).unwrap_or_default(), b.part(name).unwrap_or_default());
        if old != new {
            let at = old.iter().zip(new).position(|(x, y)| x != y).unwrap_or(old.len().min(new.len()));
            said.push_str(&format!("\n{name}\n  was: {}\n  now: {}", around(old, at), around(new, at)));
        }
    }
    for name in b.parts().filter(|name| a.part(name).is_none()) {
        said.push_str(&format!("\n{name} is new"));
    }
    said
}

/// The two files are the same bytes.
#[track_caller]
pub(crate) fn assert_bytes(now: &[u8], was: &[u8], what: &str) {
    assert!(now == was, "{what}: the parts that differ: {}", difference(was, now));
}

/// The two files hold the same parts, whatever packed them.
#[track_caller]
pub(crate) fn assert_parts(now: &[u8], was: &[u8], what: &str) {
    let said = difference(was, now);
    assert!(said.is_empty(), "{what}: {said}");
}

#[test]
fn the_open_paths_of_an_odg_with_nothing_to_fill_are_written_as_not_filled() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &odg());
    let file = read(&save_as(&mut s, &dir, "a.vsdx"));
    for name in ["Plain", "Red", "Hollow"] {
        assert_eq!(named(&file, name), [true], "{name}");
    }
    for name in ["Filled", "Box"] {
        assert_eq!(named(&file, name), [false], "{name}");
    }
}

#[test]
fn the_open_paths_of_a_drawio_drawing_with_nothing_to_fill_are_written_as_not_filled() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.drawio", &drawio());
    let file = read(&save_as(&mut s, &dir, "a.vsdx"));
    assert_eq!(saying(&file, "hollow"), [true]);
    assert_eq!(saying(&file, "filled"), [false]);
    assert_eq!(saying(&file, "closed"), [false]);
}

/// Whether the picture of the drawing has the red of the fill.
fn is_red(s: &mut Session, dir: &Dir) -> bool {
    run(s, "file.export", json!({ "path": dir.path("page.png") }));
    shows(&dir.read("page.png"), RED)
}

fn row(kind: &str, ix: u32, (x, y): (f64, f64)) -> String {
    format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#)
}

/// The rows `first` and the next one, a straight line.
fn stroke(first: u32, from: (f64, f64), to: (f64, f64)) -> String {
    row("MoveTo", first, from) + &row("LineTo", first + 1, to)
}

/// The shape 5 of 1 by 1 inch with the path `rows`, whose fill is red and has the pattern `fill`.
fn with_path(fill: u32, rows: &str) -> String {
    let cells = r##"<Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="FillForegnd" V="#c81e1e"/>"##;
    shape(5, &format!(r#"{cells}<Cell N="FillPattern" V="{fill}"/><Section N="Geometry" IX="0">{rows}</Section>"#))
}

/// A new drawing with one shape of a master that holds `shapes`. → its `ID` too.
fn dropped(dir: &Dir, shapes: &str) -> (Session, u64) {
    let stencil = VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, "Odd").shapes(shapes)).build();
    let mut s = blank_session();
    let stencil = open_stencil(&mut s, &dir.write("odd.vssx", &stencil))["id"].clone();
    let made = run(&mut s, "shape.drop", json!({"master": "Odd", "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0}));
    (s, made["id"].as_u64().expect("the shape"))
}

/// The rows of a path bound one ring for the fill, where a move is a straight edge: two lines side by side fill the square between them. Such a path is filled in the file as
/// it is in the drawing, in a shape of a master and in one with rows of its own. Lines that stand on one line have nothing to fill, as one line has.
#[test]
fn a_path_of_several_lines_that_is_filled_is_filled_in_the_file() {
    let round = r#"<Row T="Ellipse" IX="1"><Cell N="X" V="0.5"/><Cell N="Y" V="0.5"/><Cell N="A" V="1"/><Cell N="B" V="0.5"/><Cell N="C" V="0.5"/><Cell N="D" V="1"/></Row>"#;
    let mut wrong = Vec::new();
    for (what, rows, filled) in [
        ("two lines side by side", stroke(1, (0.0, 0.0), (1.0, 0.0)) + &stroke(3, (1.0, 1.0), (0.0, 1.0)), true),
        ("two lines at an angle", stroke(1, (0.0, 0.0), (0.5, 0.0)) + &stroke(3, (1.0, 0.25), (1.0, 1.0)), true),
        ("two lines that cross", stroke(1, (0.0, 0.0), (1.0, 1.0)) + &stroke(3, (1.0, 0.0), (0.0, 1.0)), true),
        ("an ellipse and a line", round.to_owned() + &stroke(2, (0.0, 0.0), (1.0, 0.0)), true),
        ("one line", stroke(1, (0.0, 0.0), (1.0, 1.0)), false),
        ("two lines, one after the other", stroke(1, (0.0, 0.0), (0.25, 0.0)) + &stroke(3, (0.75, 0.0), (1.0, 0.0)), false),
    ] {
        let shapes = with_path(1, &rows);
        for has_master in [true, false] {
            let dir = Dir::new();
            let mut s = if has_master {
                dropped(&dir, &shapes).0
            } else {
                // The shape of another program's file gets the cell once it is edited.
                let mut s =
                    open_bytes_in(&dir, "drawn.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(PAGE).shapes(&shapes)).build());
                run(&mut s, "sheet.set_cell", json!({"id": 5, "cell": "LineWeight", "formula": "3 pt"}));
                s
            };
            assert_eq!(is_red(&mut s, &dir), filled, "{what}, of a master {has_master}: the drawing");
            let file = save_as(&mut s, &dir, "a.vsdx");
            let said = no_fill(&read(&file), |_| true);
            let is_filled = is_red(&mut open_bytes_in(&dir, "b.vsdx", &file), &dir);
            if said != [!filled] || is_filled != filled {
                wrong.push(format!("{what}, of a master {has_master}: NoFill {said:?}, filled {is_filled}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} are written otherwise than they are drawn:\n{}", wrong.len(), wrong.join("\n"));
}

/// One point more in the shape makes the line of its master a corner, and a fill is given to a shape whose master has an open path with none.
fn edits() -> [Edit; 2] {
    let line = stroke(1, (0.0, 0.0), (1.0, 0.0));
    let corner = line.clone() + &row("LineTo", 3, (1.0, 1.0));
    [
        Edit {
            what: "one point more",
            shapes: with_path(1, &line),
            run: |s, id| {
                run(s, "sheet.add_row", json!({"id": id, "section": "Geometry1", "type": "LineTo"}));
                let point = json!([{"cell": "Geometry1.X3", "formula": "Width*0.5"}, {"cell": "Geometry1.Y3", "formula": "Height"}]);
                run(s, "sheet.set_cells", json!({"id": id, "writes": point}));
            },
        },
        Edit { what: "a fill", shapes: with_path(0, &corner), run: give_fill },
    ]
}

fn give_fill(s: &mut Session, id: u64) {
    run(s, "shape.format", json!({"ids": [id], "fill": "#c81e1e"}));
}

/// `NoFill` in effect of the shape `id` in the file `bytes`.
fn no_fill_of(bytes: &[u8], id: u64) -> Vec<bool> {
    no_fill(&read(bytes), |shape| u64::from(shape.id) == id)
}

/// The open path of the master is written as not filled, and its shape would have that from there: a shape that has more points or a fill of its own is filled in the file. The save after it gives the same
/// bytes, and a shape that is as the master is says nothing itself.
#[test]
fn a_shape_that_is_filled_where_its_master_is_not_is_filled_in_the_file() {
    for Edit { what, shapes, run: edit } in edits() {
        let dir = Dir::new();
        let (mut s, id) = dropped(&dir, &shapes);
        s.pin_clock(Some(1_900_000_000));
        let plain = run(&mut s, "shape.duplicate", json!({"ids": [id]}))["ids"][0].as_u64().expect("the copy");
        assert!(!is_red(&mut s, &dir), "{what}: before");
        edit(&mut s, id);
        assert!(is_red(&mut s, &dir), "{what}: the drawing");
        let first = save_as(&mut s, &dir, "a.vsdx");
        assert_eq!((no_fill_of(&first, id), no_fill_of(&first, plain)), (vec![false], vec![true]), "{what}: the edited shape and the other");
        assert_bytes(&save(&mut s, &dir, "a.vsdx"), &first, "a save with no edit");
        assert!(is_red(&mut s, &dir), "{what}: the drawing after the saves");
        let mut opened = open_bytes_in(&dir, "b.vsdx", &first);
        assert!(is_red(&mut opened, &dir), "{what}: the file");
        assert_bytes(&save(&mut opened, &dir, "b.vsdx"), &first, "opened and saved");
    }
}

/// The file says already that the path of the master is not filled when the shape is made into a filled one: in the session that saved it, and in one that opened it, where the cell is the master's own. **The
/// file shows what the window shows**, and the session that saved it shows the fill.
#[test]
fn a_shape_that_is_filled_after_the_first_save_is_in_the_file_as_it_is_in_the_window() {
    for Edit { what, shapes, run: edit } in edits() {
        for is_opened in [false, true] {
            let dir = Dir::new();
            let (mut s, id) = dropped(&dir, &shapes);
            let first = save_as(&mut s, &dir, "a.vsdx");
            assert_eq!(no_fill_of(&first, id), [true], "{what}: before");
            if is_opened {
                s = open_bytes_in(&dir, "a.vsdx", &first);
            }
            edit(&mut s, id);
            let window = is_red(&mut s, &dir);
            assert!(window || is_opened, "{what}: the session that saved");
            let second = save(&mut s, &dir, "a.vsdx");
            let file = is_red(&mut open_bytes_in(&dir, "b.vsdx", &second), &dir);
            assert_eq!((no_fill_of(&second, id), file), (vec![!window], window), "{what}, opened {is_opened}");
        }
    }
}

/// A straight line has nothing to fill, with a fill and without: its shape says nothing itself, and no fill is seen before or after.
#[test]
fn a_line_that_is_given_a_fill_stays_not_filled_by_its_master() {
    let dir = Dir::new();
    let (mut s, id) = dropped(&dir, &with_path(0, &stroke(1, (0.0, 0.0), (1.0, 0.0))));
    give_fill(&mut s, id);
    assert!(!is_red(&mut s, &dir), "the drawing");
    let file = save_as(&mut s, &dir, "a.vsdx");
    assert_eq!(no_fill_of(&file, id), [true]);
    assert!(!is_red(&mut open_bytes_in(&dir, "b.vsdx", &file), &dir), "the file");
}

/// A file of another program that says nothing of `NoFill`: an edit of the master gives it the cell, and its shape, which nobody edited, stays filled.
#[test]
fn a_shape_stays_filled_when_an_edit_gives_its_master_the_cell() {
    let dir = Dir::new();
    let more = r#"<Section N="Geometry" IX="0"><Row T="LineTo" IX="3"><Cell N="X" V="0.5"/><Cell N="Y" V="1"/></Row></Section>"#;
    let own = shape_with(1, r#" Type="Shape" Master="1""#, &format!(r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>{more}"#));
    let master = MasterSpec::new(1, "Odd").shapes(&with_path(1, &stroke(1, (0.0, 0.0), (1.0, 0.0))));
    let mut s = open_bytes_in(&dir, "a.vsdx", &VsdxBuilder::new().master(master).page(PageSpec::new(1, "Page-1").sheet(PAGE).shapes(&own)).build());
    assert!(is_red(&mut s, &dir), "the drawing");
    run(&mut s, "sheet.set_cell", json!({"master": 1, "id": 5, "cell": "LineWeight", "formula": "3 pt"}));
    let file = save(&mut s, &dir, "a.vsdx");
    assert_eq!(no_fill(&read(&file), |_| true), [false]);
    assert!(is_red(&mut open_bytes_in(&dir, "b.vsdx", &file), &dir), "the file");
}

#[test]
fn the_saves_after_the_first_keep_the_cell_and_a_save_with_no_edit_gives_the_same_bytes() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &odg());
    // A file says when it was saved, so the clock stands still.
    s.pin_clock(Some(1_900_000_000));
    let first = save_as(&mut s, &dir, "a.vsdx");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &first, "a save with no edit");
    set(&mut s, "Plain", "LineWeight", "3 pt");
    let edited = read(&save(&mut s, &dir, "a.vsdx"));
    assert_eq!(named(&edited, "Plain"), [true], "after an edit");
    assert_eq!(named(&edited, "Hollow"), [true], "a shape that was not edited");
    run(&mut s, "edit.undo", json!({}));
    let undone = save(&mut s, &dir, "a.vsdx");
    assert_eq!(named(&read(&undone), "Plain"), [true], "after an undo");
    assert_bytes(&undone, &first, "the bytes of the first save");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &undone, "a save after that one");
    let again = Dir::new();
    let mut opened = open_bytes_in(&again, "a.vsdx", &undone);
    assert_bytes(&save(&mut opened, &again, "a.vsdx"), &undone, "opened again and saved");
}

#[test]
fn a_line_that_gets_a_fill_is_no_longer_written_as_not_filled_unless_there_is_nothing_to_fill() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &odg());
    save_as(&mut s, &dir, "a.vsdx");
    set(&mut s, "Hollow", "FillPattern", "1");
    set(&mut s, "Plain", "FillPattern", "1");
    let file = read(&save(&mut s, &dir, "a.vsdx"));
    assert_eq!(named(&file, "Hollow"), [false], "DiaCraft draws the corner filled now");
    assert_eq!(named(&file, "Plain"), [true], "a straight line has nothing to fill");
}

#[test]
fn a_file_without_the_cell_keeps_its_bytes_for_all_that_was_not_edited() {
    let dir = Dir::new();
    let mut made = open_bytes_in(&dir, "a.odg", &odg());
    let older = without_no_fill(&save_as(&mut made, &dir, "a.vsdx"));
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &older);
    assert_parts(&save(&mut s, &again, "a.vsdx"), &older, "a save with no edit");
    set(&mut s, "Hollow", "LineWeight", "3 pt");
    let file = read(&save(&mut s, &again, "a.vsdx"));
    assert_eq!(named(&file, "Plain"), [false], "a line that was not edited stays as the file held it");
    assert_eq!(named(&file, "Red"), [false]);
}

#[test]
fn a_shape_that_is_new_to_an_older_file_and_a_line_that_is_given_an_arrowhead_say_it_is_not_filled() {
    let dir = Dir::new();
    let mut made = open_bytes_in(&dir, "a.odg", &odg());
    let older = without_no_fill(&save_as(&mut made, &dir, "a.vsdx"));
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &older);
    set(&mut s, "Plain", "EndArrow", "4");
    let red = id_of(s.document().expect("a drawing"), 0, "Red");
    run(&mut s, "shape.duplicate", json!({ "ids": [red] }));
    let file = read(&save(&mut s, &again, "a.vsdx"));
    assert_eq!(named(&file, "Plain"), [true], "it has an arrowhead now");
    assert_eq!(named(&file, "Red"), [false], "the line that was copied stays as it was");
    let copy = file.pages.get(0).expect("a page").shapes.iter().next_back().expect("the copy").id;
    assert_eq!(no_fill(&file, |shape| shape.id == copy), [true], "the copy is new to the file");
}

/// Three sides of a box with no fill, saved as `.vsdx`, and that file opened: the path is open and says that it is not filled. → the session, its folder and the shape's `ID`.
fn opened_sides() -> (Session, Dir, u32) {
    let dir = Dir::new();
    let sides = outline("Sides", "hollow", 8, "M 0 0 L 21600 0 21600 21600 0 21600 N");
    let mut made = open_bytes_in(&dir, "a.odg", &Drawing::new().common(STYLES).page(&sides).bytes());
    let file = save_as(&mut made, &dir, "a.vsdx");
    let s = open_bytes_in(&dir, "b.vsdx", &file);
    let doc = s.document().expect("a drawing");
    assert_eq!(named(doc, "Sides"), [true], "the file says that the path is not filled");
    let id = id_of(doc, 0, "Sides");
    (s, dir, id)
}

/// Gives the closed path a fill colour, and asserts that nothing stands in the way of it: neither after the edit nor in the file after a save.
fn takes_a_fill(s: &mut Session, dir: &Dir, id: u32) {
    run(s, "shape.format", json!({ "ids": [id], "fill": "#336699" }));
    let file = read(&save(s, dir, "b.vsdx"));
    for doc in [s.document().expect("a drawing"), &file] {
        assert_eq!(named(doc, "Sides"), [false], "the fill is drawn");
        let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).expect("a page").id), path: vec![0] });
        let pattern = Resolver::new(doc).resolve_or_root(&at, &CellAddr::direct("FillPattern")).and_then(|held| held.value.cell);
        assert_eq!(pattern.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number), Some(1.0));
    }
    assert_eq!(run(s, "shape.vertices", json!({ "id": id }))["sections"][0]["closed"], json!(true));
}

#[test]
fn an_open_path_of_a_saved_file_that_is_closed_takes_a_fill() {
    let (mut s, dir, id) = opened_sides();
    run(&mut s, "shape.close", json!({ "id": id }));
    takes_a_fill(&mut s, &dir, id);
}

#[test]
fn an_open_path_of_a_saved_file_whose_end_is_dragged_onto_its_start_takes_a_fill() {
    let (mut s, dir, id) = opened_sides();
    let listed = run(&mut s, "shape.vertices", json!({ "id": id }));
    let rows = listed["sections"][0]["rows"].as_array().expect("rows");
    let (first, last) = (&rows[0], &rows[rows.len() - 1]);
    run(&mut s, "shape.vertex_move", json!({ "id": id, "section": 0, "row": last["row"], "x": first["x"], "y": first["y"] }));
    takes_a_fill(&mut s, &dir, id);
}
