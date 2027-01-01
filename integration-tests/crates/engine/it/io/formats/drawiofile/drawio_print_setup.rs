//! How a page of a draw.io file prints: on the paper its `pageWidth` and `pageHeight` are, at the zoom its `pageScale` gives, on
//! as many sheets as draw.io prints. The drawing itself is 1 to 1, and a save gives the page back as the file had it.

use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};
use diacraft_render::Renderer;
use diacraft_render::print::{PagePlan, plan_page, published_page};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, opened};

/// The print scales tried: the smallest and the largest that the reported files have, 1 and two between them, and the largest a page takes.
const SCALES: [f64; 6] = [0.1, 0.5, 1.0, 1.5, 2.0, 1_000.0];

/// Papers of draw.io's list as its files have them, upright and sideways, with the code of each: Letter, A4, A3, A5 and Tabloid, and A4 as DiaCraft writes it.
const PAPERS: [(&str, &str, f64); 8] = [
    ("850", "1100", 1.0),
    ("1100", "850", 1.0),
    ("827", "1169", 9.0),
    ("1169", "827", 9.0),
    ("1654", "1169", 8.0),
    ("583", "827", 11.0),
    ("1100", "1700", 3.0),
    ("826.77", "1169.29", 9.0),
];

/// The attributes of a model with the paper `width` by `height` at the print scale `scale`.
pub(crate) fn paper((width, height): (&str, &str), scale: f64) -> String {
    format!("pageScale=\"{scale}\" pageWidth=\"{width}\" pageHeight=\"{height}\"")
}

/// A page whose model has `attributes` and `cells`.
pub(crate) fn page_of(attributes: &str, cells: &str) -> String {
    format!("<diagram name=\"P\"><mxGraphModel page=\"1\" {attributes}><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>")
}

/// A box `id` with words and a line of its own, 40 by 20 px at `(x, y)`.
pub(crate) fn boxed(id: &str, (x, y): (f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{id}\" style=\"rounded=0;html=1;fontSize=18;strokeWidth=3;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"40\" height=\"20\" as=\"geometry\"/></mxCell>"
    )
}

/// The settings of paper that the pages of `xml` have, each `pageScale`, `pageWidth` and `pageHeight`, and whether DiaCraft's mark of a drawing scale is on it.
pub(crate) fn settings(xml: &str) -> Vec<(String, bool)> {
    let pages = xml.split("</diagram>").filter_map(|page| page.find("<diagram ").map(|at| &page[at..]));
    pages
        .map(|page| {
            let from = page.find("pageScale=").expect("a scale");
            let to = from + page[from..].find("pageHeight=\"").expect("a height") + "pageHeight=\"".len();
            let end = to + page[to..].find('"').expect("the end of the height") + 1;
            (page[from..end].to_owned(), page.contains("diacraftScaled=\"1\""))
        })
        .collect()
}

/// The number the sheet of page `at` holds in its cell `name`; `None` when no sheet on the way has it.
pub(crate) fn on_page(doc: &Document, at: usize, name: &str) -> Option<f64> {
    let sheet = SheetRef::Page(doc.pages.get(at).expect("the page").id);
    let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name))?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number())
}

/// How the first page of `doc` prints.
fn plan(doc: &Document) -> PagePlan {
    plan_page(doc, doc.pages.get(0).expect("a page").id).expect("the page prints")
}

/// The drawing of `xml` as `file.open` makes it.
fn open(dir: &Dir, xml: &str) -> diacraft_engine::Session {
    opened(&dir.write("made.drawio", xml.as_bytes()))
}

#[test]
fn a_page_prints_on_the_sheets_draw_io_prints_it_on() {
    let dir = Dir::new();
    for (width, height, kind) in PAPERS {
        let (w, h): (f64, f64) = (width.parse().unwrap(), height.parse().unwrap());
        for scale in SCALES {
            for (across, down) in [(1, 1), (2, 1), (3, 2)] {
                let what = format!("{width} by {height} at {scale}, {across} by {down}");
                // A shape in the first sheet and one that ends where the last does.
                let last = (f64::from(across) * w * scale - 40.0, f64::from(down) * h * scale - 20.0);
                let s = open(&dir, &mxfile(&[page_of(&paper((width, height), scale), &format!("{}{}", boxed("a", (0.0, 0.0)), boxed("b", last)))]));
                let doc = s.document().unwrap();
                let plan = plan(doc);
                assert_eq!((plan.across, plan.down), (across, down), "{what}");
                assert_eq!(on_page(doc, 0, "PaperKind"), Some(kind), "{what}");
                assert!(
                    (plan.sheet_size.0 - w / 100.0).abs() < 0.006 && (plan.sheet_size.1 - h / 100.0).abs() < 0.006,
                    "{what}: {:?}",
                    plan.sheet_size
                );
                // Each sheet starts where draw.io's does, to the rounding of a paper to whole px on each sheet before it.
                for sheet in &plan.sheets {
                    let corner = (f64::from(sheet.col) * w * scale / 100.0, plan.page_size.1 - f64::from(sheet.row) * h * scale / 100.0);
                    let at = sheet.to_sheet * diacraft_geom::kurbo::Point::new(corner.0, corner.1);
                    assert!(at.x.abs() < 0.0051 * f64::from(sheet.col) + 1e-6 && at.y.abs() < 0.0051 * f64::from(sheet.row) + 1e-6, "{what}: {at:?}");
                }
            }
        }
    }
}

#[test]
fn a_paper_no_printer_paper_is_leaves_the_page_the_one_it_has() {
    let dir = Dir::new();
    for (size, kind, way) in [
        (("1600", "900"), None, Some(2.0)),
        (("0.5", "1100"), None, None),
        (("690", "980"), Some(34.0), Some(1.0)),
        (("1654", "2336"), Some(66.0), Some(1.0)),
        (("980", "1390"), Some(42.0), Some(1.0)),
        (("700", "1000"), Some(7.0), Some(1.0)),
    ] {
        let s = open(&dir, &mxfile(&[page_of(&paper(size, 2.0), &boxed("a", (0.0, 0.0)))]));
        let doc = s.document().unwrap();
        assert_eq!(on_page(doc, 0, "PaperKind"), kind, "{size:?}");
        assert_eq!(on_page(doc, 0, "PrintPageOrientation"), way, "{size:?}");
    }
}

#[test]
fn the_drawing_read_with_no_session_prints_as_the_opened_one_does() {
    let xml = mxfile(&[page_of(&paper(("1169", "827"), 1.5), &(boxed("a", (0.0, 0.0)) + &boxed("b", (1_800.0, 10.0))))]);
    let (doc, _) = diacraft_engine::drawiofile::read_unattended(xml.as_bytes(), "made.drawio").unwrap().expect("a draw.io file");
    let dir = Dir::new();
    let s = open(&dir, &xml);
    let (alone, opened) = (plan(&doc), plan(s.document().unwrap()));
    assert_eq!((alone.sheet_size, alone.scale, alone.across, alone.down), (opened.sheet_size, opened.scale, opened.across, opened.down));
    assert_eq!((alone.across, alone.down), (2, 1));
}

#[test]
fn a_page_with_a_drawing_scale_prints_as_it_did() {
    let dir = Dir::new();
    let s = open(&dir, &mxfile(&[page_of(&format!("{} diacraftScaled=\"1\"", paper(("827", "1169"), 50.0)), &boxed("a", (0.0, 0.0)))]));
    let doc = s.document().unwrap();
    assert_eq!(on_page(doc, 0, "DrawingScale"), Some(50.0));
    assert_eq!(["PaperKind", "PrintPageOrientation"].map(|name| on_page(doc, 0, name)), [None, None]);
    assert!((plan(doc).scale - 1.0).abs() < 1e-12);
}

#[test]
fn an_open_is_no_edit_and_a_save_gives_the_settings_and_the_sizes_back() {
    let dir = Dir::new();
    for (width, height, _) in PAPERS {
        for scale in SCALES {
            let what = format!("{width} by {height} at {scale}");
            let attributes = paper((width, height), scale);
            let mut s = open(&dir, &mxfile(&[page_of(&attributes, &boxed("a", (0.0, 0.0)))]));
            assert_eq!(run(&mut s, "file.status", json!({}))["dirty"], false, "{what}");
            run(&mut s, "file.save_as", json!({ "path": dir.path("again.drawio") }));
            let xml = String::from_utf8(dir.read("again.drawio")).unwrap();
            assert_eq!(settings(&xml), [(attributes, false)], "{what}");
            for part in ["x=\"0\" y=\"0\" width=\"40\" height=\"20\"", "fontSize=18;", "strokeWidth=3;"] {
                assert!(xml.contains(part), "{what}: no {part} in {xml}");
            }
            // Opened and saved once more, the same bytes.
            let mut s = opened(&dir.path("again.drawio"));
            run(&mut s, "file.save_as", json!({ "path": dir.path("third.drawio") }));
            assert_eq!(dir.read("third.drawio"), dir.read("again.drawio"), "{what}");
        }
    }
}

#[test]
fn a_page_of_several_sheets_is_saved_with_the_paper_of_one() {
    let dir = Dir::new();
    for scale in [0.1, 0.5, 1.5, 2.0] {
        let attributes = paper(("827", "1169"), scale);
        let far = (2.0 * 827.0 * scale - 40.0, 2.0 * 1169.0 * scale - 20.0);
        let mut s = open(&dir, &mxfile(&[page_of(&attributes, &format!("{}{}", boxed("a", (0.0, 0.0)), boxed("b", far)))]));
        let before = plan(s.document().unwrap());
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("again.drawio") }));
        assert!(!saved.to_string().contains("drawio_write_page_grown"), "at {scale}: {saved}");
        let xml = String::from_utf8(dir.read("again.drawio")).unwrap();
        assert_eq!(settings(&xml), [(attributes, false)], "at {scale}");
        let after = plan(opened(&dir.path("again.drawio")).document().unwrap());
        assert_eq!((after.across, after.down, after.page_size), (before.across, before.down, before.page_size), "at {scale}");
    }
}

#[test]
fn each_page_of_a_file_keeps_its_own() {
    let dir = Dir::new();
    let marked = format!("{} diacraftScaled=\"1\"", paper(("850", "1100"), 20.0));
    let attributes = [paper(("850", "1100"), 2.0), paper(("1169", "827"), 0.1), marked, paper(("827", "1169"), 1.0)];
    let pages: Vec<String> = attributes.iter().map(|attributes| page_of(attributes, &boxed("a", (0.0, 0.0)))).collect();
    let mut s = open(&dir, &mxfile(&pages));
    let doc = s.document().unwrap();
    let zooms: Vec<f64> = (0..4).map(|at| on_page(doc, at, "ScaleX").unwrap_or(1.0)).collect();
    assert_eq!(zooms, [0.5, 10.0, 1.0, 1.0]);
    let scales: Vec<f64> = (0..4).map(|at| on_page(doc, at, "DrawingScale").unwrap_or(1.0)).collect();
    assert_eq!(scales, [1.0, 1.0, 20.0, 1.0]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("again.drawio") }));
    let xml = String::from_utf8(dir.read("again.drawio")).unwrap();
    let want: Vec<(String, bool)> = attributes.iter().map(|of| (of.replace(" diacraftScaled=\"1\"", ""), of.contains("diacraftScaled"))).collect();
    assert_eq!(settings(&xml), want);
}

/// The pixels of the top left 85 by 110 px of the first page of `doc` at 100 to the inch, which is one sheet at the print scale 0.1.
pub(crate) fn corner(doc: &Document) -> Vec<u8> {
    let sheet = published_page(doc, doc.pages.get(0).expect("a page").id, false).expect("the page is drawn");
    let picture = Renderer::new().render_sheet(doc, &sheet, 100.0);
    let row = usize::try_from(picture.width).unwrap() * 4;
    picture.rgba_premul.chunks(row).take(110).flat_map(|line| line[..85 * 4].to_vec()).collect()
}

/// The shapes of [`corner`]'s picture: a box with words, an ellipse with a thick line and a connector with ends between them.
pub(crate) fn drawing() -> String {
    let shape = |id: &str, style: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"{id}\" style=\"{style}html=1;fontSize=11;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"10\" y=\"{y}\" width=\"60\" height=\"28\" as=\"geometry\"/></mxCell>"
        )
    };
    let way = "<mxCell id=\"way\" style=\"startArrow=oval;endArrow=block;strokeWidth=2;\" edge=\"1\" parent=\"1\" source=\"One\" target=\"Two\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>";
    [
        shape("One", "rounded=0;fillColor=#DAE8FC;strokeColor=#6C8EBF;", 8),
        shape("Two", "ellipse;strokeWidth=3;fillColor=#FFF2CC;", 70),
        way.to_owned(),
    ]
    .concat()
}

#[test]
fn the_drawing_looks_the_same_at_every_print_scale() {
    let dir = Dir::new();
    let at = |scale: f64| corner(open(&dir, &mxfile(&[page_of(&paper(("850", "1100"), scale), &drawing())])).document().unwrap());
    let plain = at(1.0);
    assert!(plain.chunks(4).any(|pixel| pixel[3] > 0), "something is drawn");
    for scale in [0.1, 0.5, 1.5, 2.0] {
        let picture = at(scale);
        assert_eq!(picture.len(), plain.len());
        // The rounding of a place on a page of another height may move a colour by a step or two at an edge.
        let far = picture.iter().zip(&plain).filter(|(a, b)| a.abs_diff(**b) > 4).count();
        assert_eq!(far, 0, "at {scale}");
    }
}
