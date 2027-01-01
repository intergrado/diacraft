//! **A VSDX file names a cell of another page's own sheet in full**, `Pages[Plan]!ThePage!PageWidth`: the program that opens the file refuses the short form `Pages[Plan]!PageWidth`, which
//! DiaCraft reads as the same cell. Every writer names in full what it writes; **a formula the file already holds is not rewritten** by a save into it, and a file of another type is a new one.
//! So it is with the other forms that program refuses: a call on that sheet and a master's cell named short, a page's name in quotes and a blank outside ASCII between two parts.
//!
//! Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, Owner, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use diacraft_vsdx::{Kind, OriginalBytes, Variant, WriteOptions, Written, write_with};

use crate::read_ok;
use crate::support::spliced;
use crate::write::model::model_writer::{model_write, text_of};

const NOW: i64 = 1_700_000_000;
const PAGE1: &str = "/visio/pages/page1.xml"; // brand-ok: a part name the format defines
const SHORT: &str = "Pages[Plan]!PageWidth";
const FULL: &str = "Pages[Plan]!ThePage!PageWidth";

/// Formulas the other program refuses, and each as a save writes it.
const FORMS: [(&str, &str); 6] = [
    ("Pages[Plan]!PAGENAME()", "Pages[Plan]!ThePage!PAGENAME()"),
    ("Masters[Box]!PageWidth+Pages[Plan]!ThePage!X*0", "Masters[Box]!ThePage!PageWidth+Pages[Plan]!ThePage!X*0"),
    ("Pages['Plan']!ThePage!PageWidth", "Pages[Plan]!ThePage!PageWidth"),
    ("Pages['Bob''s plan']!Sheet.1!Width", "Pages[Bob's plan]!Sheet.1!Width"),
    ("Pages['2024']!ThePage!PageWidth", "Pages[2024]!ThePage!PageWidth"),
    ("1 IN+\u{a0}Pages[Plan]!ThePage!PageWidth", "1 IN+ Pages[Plan]!ThePage!PageWidth"),
];

fn options() -> WriteOptions {
    WriteOptions { now: Some(NOW), ..WriteOptions::default() }
}

fn drawing_type(kind: Kind) -> Variant {
    Variant { kind, macro_enabled: false }
}

/// A `Width` or `Height` of 11 in that the formula `says` gives, as a file holds it.
fn width(name: &str, says: &str) -> String {
    format!(r#"<Cell N="{name}" V="11" U="IN" F="{says}"/>"#)
}

/// A file of two pages, the second called Plan; the shape of the first holds `cells` and a `PinX`.
fn file_with(cells: &str) -> Vec<u8> {
    let shape = shape_with(11, " Type=\"Shape\"", &format!("{}{cells}", cell("PinX", "1")));
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shape)).page(PageSpec::new(2, "Plan")).build()
}

fn save_as(doc: &Document, original: &[u8], baseline: &Document, variant: Option<Variant>) -> Written {
    let original = OriginalBytes { bytes: original, baseline: Some(baseline) };
    spliced::save_into(doc, &original, &WriteOptions { variant, ..options() }).unwrap_or_else(|e| panic!("{e}"))
}

/// Writes `edit` into a cell of the first shape of the first page.
fn write(doc: &mut Document, name: &str, edit: CellEdit) {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    doc.write_cell(&sheet, &CellAddr::direct(name), edit, WriteOrigin::AutomationForce).unwrap();
}

fn formula(says: &str) -> Cell {
    Cell::with_formula(says, Some(Value::from_text("11")))
}

/// Every formula of the drawing that names a page, in the order of the sheets: the document's, the styles', the masters' and the pages', each sheet before its shapes.
fn formulas(doc: &Document) -> Vec<String> {
    fn of_sheet(sheet: &diacraft_doc::Sheet, out: &mut Vec<String>) {
        let rows = sheet.sections.iter().flat_map(|section| section.rows.iter()).flat_map(|row| row.cells.iter());
        for (_, cell) in sheet.cells.iter().chain(rows) {
            if let FormulaSlot::Local(formula) = &cell.formula
                && formula.source.contains("Pages[")
            {
                out.push(formula.source.to_string());
            }
        }
    }
    fn of_shapes(shapes: &diacraft_doc::ShapeList, out: &mut Vec<String>) {
        for shape in shapes.iter() {
            of_sheet(&shape.sheet, out);
            of_shapes(&shape.children, out);
        }
    }
    let mut out = Vec::new();
    of_sheet(&doc.sheet, &mut out);
    doc.styles.iter().for_each(|style| of_sheet(&style.sheet, &mut out));
    for master in doc.masters.iter() {
        of_sheet(&master.sheet, &mut out);
        of_shapes(&master.shapes, &mut out);
    }
    for page in doc.pages.iter() {
        of_sheet(&page.sheet, &mut out);
        of_shapes(&page.shapes, &mut out);
    }
    out
}

/// A drawing never saved that names the width of the page Plan in the short form in every place a sheet is held, and a shape of that page once.
fn drawing() -> Document {
    let group = ShapeBuilder::new(20).group().formula("Width", SHORT, "11").child(ShapeBuilder::new(21).formula("Width", SHORT, "11"));
    let mut doc = DocBuilder::new()
        .style(3, StyleBuilder::new().name("Wide").formula("LineWeight", SHORT, "11"))
        .master(1, MasterBuilder::new().name("Box").formula("PageWidth", SHORT, "11").shape(ShapeBuilder::new(5).formula("Width", SHORT, "11")))
        .page(
            1,
            PageBuilder::new()
                .name("Page-1")
                .formula("PageHeight", SHORT, "11")
                .shape(group)
                .shape(ShapeBuilder::new(22).formula("Width", "Pages[Plan]!Sheet.1!Width", "2"))
                .shape(ShapeBuilder::new(23).row_formula("User", None, RowKey::Name(Arc::from("Wide")), "Value", SHORT, "11")),
        )
        .page(2, PageBuilder::new().name("Plan").cell("PageWidth", "11").shape(ShapeBuilder::new(1).cell("Width", "2")))
        .build();
    doc.write_cell(&SheetRef::Document, &CellAddr::direct("Probe"), CellEdit::Cell(formula(SHORT)), WriteOrigin::AutomationForce).unwrap();
    doc
}

#[test]
fn a_new_file_names_every_cell_of_a_pages_own_sheet_in_full_wherever_a_sheet_is_held() {
    let doc = drawing();
    assert_eq!(formulas(&doc).iter().filter(|says| *says == SHORT).count(), 8, "the control: {:?}", formulas(&doc));
    for written in [write_with(&doc, None, &options()).unwrap_or_else(|e| panic!("{e}")), model_write(&doc, false)] {
        let (back, _) = read_ok(&written.bytes);
        let shape_of_the_page = "Pages[Plan]!Sheet.1!Width";
        assert_eq!(formulas(&back), [FULL, FULL, FULL, FULL, FULL, FULL, FULL, shape_of_the_page, FULL]);
        assert_eq!(formulas(&written.document), formulas(&back), "what the save hands back is what the file reads as");
        let first = back.pages.get(0).unwrap().shapes.get(0).unwrap();
        assert_eq!(first.sheet.cell("Width").unwrap().value.as_ref().map(Value::text), Some("11"), "the value stands");
    }
}

#[test]
fn a_save_into_a_file_leaves_the_short_form_the_file_holds_and_writes_in_full_what_an_edit_wrote() {
    let bytes = file_with(&format!("{}{}", width("Width", SHORT), width("Height", SHORT)));
    let (base, _) = read_ok(&bytes);
    let was = text_of(&bytes, PAGE1);
    assert_eq!(formulas(&base), [SHORT, SHORT], "a file that holds the short form opens as it is");
    // No edit, and the same type named: the page's part is the file's own.
    for variant in [None, Some(drawing_type(Kind::Drawing))] {
        assert_eq!(text_of(&save_as(&base, &bytes, &base, variant).bytes, PAGE1), was);
    }
    // An edit of another cell, and a new value of the very cell that no person wrote: the formulas stand.
    let mut edited = base.clone();
    write(&mut edited, "PinX", CellEdit::Value(Value::from_text("2")));
    let held = base.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cell("Width").unwrap().clone();
    write(&mut edited, "Width", CellEdit::Cell(Cell { value: Some(Value::from_text("12")), ..held }));
    let (back, _) = read_ok(&save_as(&edited, &bytes, &base, None).bytes);
    assert_eq!(formulas(&back), [SHORT, SHORT]);
    // One of the two written: that one is named in full, and the other is the file's.
    let mut edited = base.clone();
    write(&mut edited, "Height", CellEdit::Cell(formula("Pages[Plan]!PageWidth*2")));
    let page = text_of(&save_as(&edited, &bytes, &base, None).bytes, PAGE1);
    assert!(page.contains(&width("Width", SHORT)) && page.contains("F=\"Pages[Plan]!ThePage!PageWidth*2\""), "{page}");
}

#[test]
fn a_formula_every_form_of_which_is_refused_is_written_in_the_form_every_program_reads_and_a_files_own_stands() {
    let shape = |id: u32, says: &str| shape_with(id, " Type=\"Shape\"", &(cell("PinX", "1") + &width("Width", says)));
    let shapes: String = (11..).zip(FORMS).map(|(id, (says, _))| shape(id, says)).collect();
    let bytes = VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").shapes(&shapes))
        .page(PageSpec::new(2, "Plan"))
        .page(PageSpec::new(3, "2024"))
        .page(PageSpec::new(4, "Bob's plan"))
        .build();
    let (base, _) = read_ok(&bytes);
    let (held, wanted) = (FORMS.map(|(says, _)| says), FORMS.map(|(_, form)| form));
    assert_eq!(formulas(&base), held, "a file opens as it is");
    // A save into the file, with an edit of another cell of every shape but the first, whose formula is written anew.
    let mut edited = base.clone();
    for at in 0..FORMS.len() {
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), u32::try_from(at).unwrap()));
        let edit =
            if at == 0 { ("Width", CellEdit::Cell(formula(&format!("{}&\"\"", held[0])))) } else { ("PinX", CellEdit::Value(Value::from_text("2"))) };
        edited.write_cell(&sheet, &CellAddr::direct(edit.0), edit.1, WriteOrigin::AutomationForce).unwrap();
    }
    let into_the_file = save_as(&edited, &bytes, &base, None);
    let written = format!("{}&\"\"", wanted[0]);
    let mut expected = held;
    expected[0] = &written;
    assert_eq!(formulas(&read_ok(&into_the_file.bytes).0), expected);
    // A new file: another type, and a drawing written from the model.
    for written in [save_as(&base, &bytes, &base, Some(drawing_type(Kind::Template))), model_write(&base, false)] {
        assert_eq!(formulas(&read_ok(&written.bytes).0), wanted);
        assert_eq!(formulas(&written.document), wanted, "what the save hands back is what the file reads as");
    }
    assert_eq!(formulas(&read_ok(&model_write(&base, true).bytes).0), held, "a visit to another format and back");
}

#[test]
fn a_file_of_another_type_is_a_new_file() {
    let bytes = file_with(&width("Width", SHORT));
    let (base, _) = read_ok(&bytes);
    for variant in [drawing_type(Kind::Template), Variant { kind: Kind::Drawing, macro_enabled: true }] {
        let written = save_as(&base, &bytes, &base, Some(variant));
        assert_eq!(formulas(&read_ok(&written.bytes).0), [FULL], "{variant:?}");
        assert_eq!(formulas(&written.document), [FULL], "{variant:?}");
        assert!(written.as_written.as_ref().is_some_and(|doc| formulas(doc) == [FULL]), "the check after the save compares what was written");
    }
}

#[test]
fn the_unchanged_drawing_of_another_program_keeps_its_formulas_when_it_is_written_from_the_model() {
    let bytes = file_with(&width("Width", SHORT));
    let (doc, _) = read_ok(&bytes);
    assert_eq!(formulas(&read_ok(&model_write(&doc, true).bytes).0), [SHORT], "a visit to another format and back");
    assert_eq!(formulas(&read_ok(&model_write(&doc, false).bytes).0), [FULL], "a drawing that was edited");
}

#[test]
fn a_page_the_save_renames_is_followed_by_the_cell_in_full() {
    let bytes = file_with(&width("Width", SHORT));
    let (base, _) = read_ok(&bytes);
    let mut renamed = base.clone();
    renamed.rename_page(2, "page2").unwrap();
    let written = save_as(&renamed, &bytes, &base, None);
    assert_eq!(formulas(&read_ok(&written.bytes).0), ["Pages[Page-2]!ThePage!PageWidth"]);
}
