//! A file whose settings say another scale than its drawing has, which DiaCraft's data holds: a save with no edit keeps it, and one after an edit writes it on paper.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_odg::test_support::edits;
use diacraft_odg::{Limits, read};

use crate::package::flat::Flat;
use crate::package::flat_write::{save, second_save_is_no_edit};
use crate::support::drawing::{Drawing, settings};
use crate::write::plan::write_core::{Open, custom, open, open_bytes, part, real};

/// The files: the scale that the settings say, if any, those of the pages, and the scale that the settings say after an edit.
const FILES: [(Option<u32>, Scales, Option<&str>); 5] = [
    // As DiaCraft 0.2.8 saved each drawing with a scale.
    (None, &[10.0], Some("10")),
    (None, &[0.05], Some("1")),
    (None, &[10.0, 50.0], None),
    // A file of another program that DiaCraft 0.2.8 gave another scale, or a page with another.
    (Some(50), &[10.0], Some("10")),
    (Some(50), &[50.0, 10.0], Some("1")),
];

/// The declaration of the prefix of the items.
const CONFIG: &str = r#"xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0""#;

/// How many times longer the lengths of each page of a drawing are than on paper.
type Scales = &'static [f64];

fn inches(v: f64) -> Cell {
    Cell::constant(Value::from_number(v).unwrap()).with_unit("IN")
}

fn number(cell: Option<&Cell>) -> f64 {
    cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

/// The file of a drawing of one shape on each page, with the scales that its settings do not say in DiaCraft's data.
fn file(said: Option<u32>, scales: Scales) -> Vec<u8> {
    // A package with no settings has no place for a scale: its data says it.
    let mut drawing = scales.iter().fold(Drawing::a4(), |drawing, _| drawing.page(&custom("a", "2cm")));
    let mut o = open(&drawing);
    for (at, to) in scales.iter().enumerate().filter(|(_, to)| said.map(f64::from) != Some(**to)) {
        let sheet = Arc::make_mut(&mut Arc::make_mut(o.doc.pages.get_mut(at).unwrap()).sheet);
        sheet.cells.insert(CellName::new("PageScale"), inches(1.0));
        sheet.cells.insert(CellName::new("DrawingScale"), inches(*to));
    }
    let data = part(&real(&o.doc, &o.bytes, &o.index).expect("the data").bytes, "DiaCraft/document.xml");
    drawing.settings = Some(settings(&said.map(items).unwrap_or_default()));
    drawing.files.push(("DiaCraft/document.xml".to_owned(), data.into_bytes()));
    drawing.bytes()
}

pub(crate) fn items(to: u32) -> String {
    let item = |name: &str, value: u32| format!(r#"<config:config-item config:name="{name}" config:type="int">{value}</config:config-item>"#);
    item("ScaleNumerator", 1) + &item("ScaleDenominator", to)
}

/// The second number of the scale that the settings in `text` say.
fn scale_of(text: &str) -> Option<String> {
    let (_, rest) = text.split_once("ScaleDenominator\"")?;
    Some(rest.split(['>', '<']).nth(1)?.to_owned())
}

/// The settings of 1 to 50 with the prefix of the items declared on the element `on`: the root, the settings or the set.
fn declared_on(on: &str) -> String {
    let bare = settings(&items(50)).replacen(CONFIG, "", 1);
    assert!(!bare.contains(CONFIG));
    let made = bare.replacen(&format!("<{on} "), &format!("<{on} {CONFIG} "), 1).replacen(&format!("<{on}>"), &format!("<{on} {CONFIG}>"), 1);
    assert!(made.contains(CONFIG), "{made}");
    made
}

/// What another program reads of a file: its page's size, the scale that its settings say, and where its shape starts.
fn read_by_others(bytes: &[u8]) -> [Option<String>; 5] {
    let flat = !bytes.starts_with(b"PK");
    let of = |name: &str| if flat { String::from_utf8(bytes.to_vec()).unwrap() } else { part(bytes, name) };
    let attr = |text: &str, name: &str| Some(text.split_once(&format!(" {name}=\""))?.1.split('"').next()?.to_owned());
    let (content, styles) = (of("content.xml"), of("styles.xml"));
    let shape = content.split_once("<draw:custom-shape").expect("the shape").1;
    [attr(&styles, "fo:page-width"), attr(&styles, "fo:page-height"), scale_of(&of("settings.xml")), attr(shape, "svg:x"), attr(shape, "svg:width")]
}

/// Moves the shape of the first page by an inch of the drawing.
fn moved(doc: &mut Document) {
    let shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    let pin = Arc::make_mut(&mut shape.sheet).cells.get_mut("PinX").expect("a pin");
    pin.value = Value::from_number(number(Some(pin)) + 1.0);
}

/// The scale of each page and the frame of its shape.
fn held(doc: &Document) -> Vec<[f64; 5]> {
    let mut out = Vec::new();
    for page in &doc.pages {
        let shape = page.shapes.get(0).expect("the shape");
        let cell = |name: &str| number(shape.sheet.cell(name));
        let scale = number(page.sheet.cell("DrawingScale")) / number(page.sheet.cell("PageScale"));
        out.push([scale, cell("PinX"), cell("PinY"), cell("Width"), cell("Height")]);
    }
    out
}

fn same(a: &[[f64; 5]], b: &[[f64; 5]]) -> bool {
    a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// **Nobody edited it, so it is the file it was**, byte for byte, and is said to be no edit.
#[test]
fn a_save_with_no_edit_keeps_a_file_whose_settings_say_another_scale() {
    for (said, scales, _) in FILES {
        let o = open_bytes(file(said, scales));
        assert!(held(&o.doc).iter().zip(scales).all(|(held, to)| (held[0] - to).abs() < 1e-9), "the scales are read: {:?}", held(&o.doc));
        let (saved, edits) = edits::of(|| real(&o.doc, &o.bytes, &o.index).expect("the save"));
        assert!(!saved.edited && saved.notes.is_empty(), "{said:?} {scales:?}: {:?} {edits:#?}", saved.notes);
        assert!(saved.bytes == o.bytes, "{said:?} {scales:?}: {}", part(&saved.bytes, "content.xml"));
        second_save_is_no_edit(&o.doc, &saved);
    }
}

/// **An edit writes the drawing on paper**, with its scale in the settings when its pages have one, and the file is read back as the drawing. A save after that is no edit.
#[test]
fn an_edit_of_a_file_whose_settings_say_another_scale_writes_it_on_paper() {
    for (said, scales, after) in FILES {
        let mut o: Open = open_bytes(file(said, scales));
        moved(&mut o.doc);
        let saved = real(&o.doc, &o.bytes, &o.index).expect("the save");
        assert!(saved.edited, "{said:?} {scales:?}");
        let settings = part(&saved.bytes, "settings.xml");
        assert_eq!(scale_of(&settings).as_deref(), after, "{said:?} {scales:?}: {settings}");
        let back = read(&saved.bytes, &Limits::default()).expect("the file reads").0;
        assert!(same(&held(&back), &held(&o.doc)), "{said:?} {scales:?}: {:?}, not {:?}", held(&back), held(&o.doc));
        second_save_is_no_edit(&o.doc, &saved);
        let again = open_bytes(saved.bytes.clone());
        assert!(!real(&again.doc, &again.bytes, &again.index).expect("a save of the file read again").edited, "{said:?} {scales:?}");
    }
}

/// **Whatever saves came before, an edited save writes the drawing on paper with its scale in the settings**: another program reads the lengths of the first file, but for the shape that moved. The
/// settings may declare the prefix of their items on any element.
#[test]
fn another_program_reads_the_same_paper_after_every_save() {
    for on in ["office:document-settings", "office:settings", "config:config-item-set"] {
        for flat in [false, true] {
            let mut drawing = Drawing::a4().page(&custom("a", "2cm"));
            drawing.settings = Some(declared_on(on));
            // The settings of a flat drawing are under its own root.
            let root = on == "office:document-settings";
            if flat && root {
                drawing.settings = Some(settings(&items(50)));
            } else if flat {
                drawing.ns = drawing.ns.replacen(CONFIG, "", 1);
            }
            let bytes = if flat { Flat::of(&drawing).bytes() } else { drawing.bytes() };
            let first = read_by_others(&bytes);
            assert_eq!(first, ["21cm", "29.7cm", "50", "2cm", "4cm"].map(|text| Some(text.to_owned())), "{on}");
            // The saves, each after an edit or not.
            for saves in [&[true][..], &[false, true], &[true, true], &[true, false, true]] {
                let case = format!("{on}, flat {flat}, {saves:?}");
                let mut o = open_bytes(bytes.clone());
                assert!((held(&o.doc)[0][0] - 50.0).abs() < 1e-9, "{case}: the page's scale");
                let mut edits = 0.0;
                for edited in saves {
                    if *edited {
                        moved(&mut o.doc);
                        edits += 1.0;
                    }
                    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{case}: {refused}"));
                    assert_eq!(saved.edited, *edited, "{case}");
                    let now = read_by_others(&saved.bytes);
                    let x: f64 = now[3].as_deref().unwrap().trim_end_matches("cm").parse().unwrap();
                    // An inch of the drawing is a fiftieth of one on paper.
                    assert!((x - 2.0 - edits * 2.54 / 50.0).abs() < 1e-6, "{case}: {now:?}");
                    assert_eq!([&now[0], &now[1], &now[2], &now[4]], [&first[0], &first[1], &first[2], &first[4]], "{case}");
                    (o.bytes, o.index) = (saved.bytes, saved.index);
                }
                let back = open_bytes(o.bytes.clone()).doc;
                assert!(same(&held(&back), &held(&o.doc)), "{case}: {:?}, not {:?}", held(&back), held(&o.doc));
            }
        }
    }
}
