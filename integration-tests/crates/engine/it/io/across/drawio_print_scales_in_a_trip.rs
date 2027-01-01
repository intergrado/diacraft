//! A `.drawio` file's own `pageScale` is draw.io's print scale: no size on its page is measured by it, read or written, also after the drawing was saved as a file of another type. A scale set
//! in DiaCraft is a drawing scale, which is.

use diacraft_doc::Document;
use diacraft_render::print::plan_page;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The print scales tried: the two that draw.io's files have most, and one that enlarges.
const PRINT: [f64; 3] = [1.5, 2.0, 0.1];

/// A draw.io file whose page has the `pageScale` `k`: words with and without a size of their own, a box with none, two connectors with line ends and a label in a border, all within one
/// tile at every scale of [`PRINT`].
fn file(k: f64) -> String {
    let boxed = |id: &str, value: &str, style: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"10\" y=\"{y}\" width=\"40\" height=\"15\" as=\"geometry\"/></mxCell>"
        )
    };
    let edge = |id: &str, value: &str, style: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"10\" y=\"{y}\" as=\"sourcePoint\"/><mxPoint x=\"70\" y=\"{y}\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        )
    };
    let words = "Ab&lt;span style=&quot;font-size:18px&quot;&gt;c&lt;/span&gt;";
    let border = "edgeLabel;fontSize=7;labelBorderColor=#FF0000;labelBackgroundColor=#FFFFFF;";
    let cells = [
        boxed("a", words, "rounded=0;whiteSpace=wrap;html=1;fontSize=12;strokeWidth=2;spacing=3;shadow=1;", 10),
        boxed("d", "d", "rounded=0;whiteSpace=wrap;", 30),
        boxed("n", "", "rounded=0;whiteSpace=wrap;", 50),
        edge("e", "w", "startArrow=classic;endArrow=block;startSize=4;endSize=6;strokeWidth=1;fontSize=9;", 80),
        edge("f", "", "", 95),
        format!("<mxCell id=\"b\" value=\"b\" style=\"{border}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"0.5\" relative=\"1\" as=\"geometry\"/></mxCell>"),
    ]
    .concat();
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"{k}\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    mxfile(&[page])
}

/// The model of the one page of `xml`: its settings and its cells.
fn model(xml: &str) -> &str {
    &xml[xml.find("<mxGraphModel").expect("a model")..]
}

/// The cells of the one page of `xml`.
fn cells(xml: &str) -> &str {
    &xml[xml.find("<root>").expect("a model")..]
}

/// The file of `k`, opened, saved as `name`, opened and saved as `.drawio`.
fn through(k: f64, name: &str) -> String {
    let dir = Dir::new();
    dir.write("made.drawio", file(k).as_bytes());
    let mut s = opened(&dir.path("made.drawio"));
    run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
    let mut s = opened(&dir.path(name));
    run(&mut s, "file.save_as", json!({ "path": dir.path("again.drawio") }));
    String::from_utf8(dir.read("again.drawio")).expect("a file in UTF-8")
}

#[test]
fn a_draw_io_page_with_a_print_scale_is_saved_as_a_page_with_none_is() {
    let (plain, _) = save(&reopen(&file(1.0)));
    assert!(plain.contains("pageScale=\"1\""), "{plain}");
    for k in PRINT {
        let (xml, saved) = save(&reopen(&file(k)));
        assert_eq!(model(&xml), model(&plain).replace("pageScale=\"1\"", &format!("pageScale=\"{k}\"")), "at {k}");
        assert!(!xml.contains("diacraftScaled"), "{xml}");
        assert!(saved.written.notes.iter().all(|note| note.class != "drawio_write_effect_dropped"), "at {k}: {:?}", saved.written.notes);
        // And again, from what was written.
        assert_eq!(save(&reopen(&xml)).0, xml, "at {k}");
    }
}

#[test]
fn a_print_scale_stays_one_through_every_file_of_our_own() {
    for name in ["plan.vsdx", "plan.diacraft", "plan.odg"] {
        let plain = through(1.0, name);
        for k in PRINT {
            let xml = through(k, name);
            assert!(xml.contains(&format!("pageScale=\"{k}\"")) && !xml.contains("diacraftScaled"), "{name} at {k}: {xml}");
            assert_eq!(cells(&xml), cells(&plain), "{name} at {k}");
        }
    }
}

/// The sheets the first page of `doc` prints on: how large each is, how many there are across and down, and the zoom.
fn sheets(doc: &Document) -> ((f64, f64), (u32, u32), f64) {
    let plan = plan_page(doc, doc.pages.get(0).expect("a page").id).expect("the page prints");
    (plan.sheet_size, (plan.across, plan.down), plan.scale)
}

/// Two sheets of A4 held sideways, at each print scale: the paper, its way round, the zoom and the page are the same after a trip, and so is the page of the `.drawio` file.
#[test]
fn how_a_page_prints_goes_through_every_file_of_our_own() {
    for name in ["plan.vsdx", "plan.diacraft", "plan.odg", "plan.drawio"] {
        for k in PRINT {
            let what = format!("{name} at {k}");
            let settings = format!("pageScale=\"{k}\" pageWidth=\"1169\" pageHeight=\"827\"");
            let x = 1169.0 * k + 5.0;
            let far = format!(
                "<mxCell id=\"far\" value=\"far\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"5\" width=\"40\" height=\"15\" as=\"geometry\"/></mxCell>"
            );
            let made = file(k)
                .replace(&format!("pageScale=\"{k}\" pageWidth=\"850\" pageHeight=\"1100\""), &settings)
                .replace("</root>", &format!("{far}</root>"));
            let dir = Dir::new();
            let mut s = opened(&dir.write("made.drawio", made.as_bytes()));
            let before = sheets(s.document().expect("a drawing"));
            // At 0.1 a sheet is less high than the drawing, so it takes two down as well.
            assert_eq!((before.1, before.2), ((2, if k < 1.0 { 2 } else { 1 }), 1.0 / k), "{what}");
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            let mut s = opened(&dir.path(name));
            let after = sheets(s.document().expect("a drawing"));
            assert_eq!(after.1, before.1, "{what}");
            for (got, want) in [(after.0.0, before.0.0), (after.0.1, before.0.1), (after.2, before.2)] {
                assert!((got - want).abs() < 1e-6, "{what}: {got} and it was {want}");
            }
            run(&mut s, "file.save_as", json!({ "path": dir.path("again.drawio") }));
            let xml = String::from_utf8(dir.read("again.drawio")).expect("a file in UTF-8");
            assert!(xml.contains(&settings) && !xml.contains("diacraftScaled"), "{what}: {xml}");
        }
    }
}

#[test]
fn a_scale_set_on_a_page_that_had_a_print_scale_is_a_drawing_scale() {
    let dir = Dir::new();
    dir.write("made.drawio", file(2.0).as_bytes());
    let mut s = opened(&dir.path("made.drawio"));
    run(&mut s, "page.scale", json!({ "preset": "metric_1_50" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("plan.drawio") }));
    let xml = String::from_utf8(dir.read("plan.drawio")).expect("a file in UTF-8");
    assert!(xml.contains("diacraftScaled=\"1\"") && xml.contains("pageScale=\"50\""), "{xml}");
    for (id, key, px) in [("s1", "fontSize", 12.0), ("s1", "strokeWidth", 2.0), ("s1", "spacingLeft", 3.0)] {
        let got: f64 = key_of(&xml, id, key).and_then(|said| said.parse().ok()).unwrap_or_else(|| panic!("no {key} on {id}: {xml}"));
        assert!((got - px * 50.0).abs() <= 0.0051, "{key} of {id} is {got}, and {px} times 50");
    }
}
