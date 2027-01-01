//! A scene page whose colour is its own background page: duplicating it copies that background too, in one undo step, and never past the page limit.
use crate::{run, snapshot, support::native_common::Dir};
use diacraft_doc::{Document, MAX_PAGES};
use diacraft_engine::Session;
use diacraft_testkit::scenejson::rect;
use serde_json::json;

/// A session holding a scene opened from a file with a page colour: page 1 and its own background page.
fn coloured() -> Session {
    coloured_as("#123456")
}

fn coloured_as(colour: &str) -> Session {
    let dir = Dir::new();
    let input = serde_json::to_vec(&json!({"type":"excalidraw","version":2,
        "elements":[rect("a",0.,0.,96.,48.)], "appState":{"viewBackgroundColor":colour}}))
    .unwrap();
    let path = dir.write("coloured.json", &input);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    s
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

#[test]
fn duplicating_a_page_with_its_own_background_is_one_undo_step() {
    let mut s = coloured();
    assert_eq!(doc(&s).pages.len(), 2, "the scene page and its colour");
    let own = doc(&s).page(1).unwrap().back_page.unwrap();
    // The background is as large as its page, whose cells it names in full: the form every program reads.
    let said = |name: &str| match &doc(&s).page(own).unwrap().sheet.cell(name).unwrap().formula {
        diacraft_doc::FormulaSlot::Local(formula) => formula.source.to_string(),
        other => panic!("no formula of its own: {other:?}"),
    };
    assert_eq!(["PageWidth", "PageHeight"].map(said), ["Pages[1]!ThePage!PageWidth", "Pages[1]!ThePage!PageHeight"]);
    let before = snapshot(&s);
    let copy = u32::try_from(run(&mut s, "page.duplicate", json!({"id":1}))["id"].as_u64().unwrap()).unwrap();
    // The copy and a background of its own, which the source keeps.
    assert_eq!(doc(&s).pages.len(), 4);
    let copied = doc(&s).page(copy).unwrap().back_page.unwrap();
    assert_ne!(copied, own);
    assert!(doc(&s).page(copied).unwrap().background);
    assert_eq!(doc(&s).page(1).unwrap().back_page, Some(own));
    assert_eq!(s.history().unwrap().undo_len(), before.undo_steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Duplicate Page"));
    // One undo takes both pages away.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s).pages.len(), 4);
    assert_eq!(doc(&s).page(copy).unwrap().back_page, Some(copied));
}

#[test]
fn a_page_with_its_own_background_is_not_duplicated_past_the_page_limit() {
    let s = coloured();
    let mut full = doc(&s).clone();
    while full.pages.len() < MAX_PAGES - 1 {
        full.add_page(None).unwrap();
    }
    // One page is left, and the copy needs two: the drawing is left as it was.
    let kept = full.clone();
    assert!(diacraft_engine::draw::duplicate_page(&mut full, 1).is_err());
    assert_eq!(full, kept);
    // With two pages left, it is made: the last page added goes.
    full.pages.remove(full.pages.len() - 1).unwrap();
    let made = diacraft_engine::draw::duplicate_page(&mut full, 1).unwrap();
    assert_eq!(full.pages.len(), MAX_PAGES);
    assert!(full.page(made.id).unwrap().back_page.is_some_and(|back| back != doc(&s).page(1).unwrap().back_page.unwrap()));
}

/// The fill colour, pattern and transparency of the rectangle that is the background of the page `page`.
fn background_fill(s: &Session, page: u32) -> (String, f64, f64) {
    let back = &doc(s).background_chain(page)[0];
    let sheet = &back.shapes.get(0).unwrap().sheet;
    let value = |name: &str| sheet.cells.get(name).and_then(|cell| cell.value.clone());
    let number = |name: &str| value(name).and_then(|v| v.number()).unwrap_or(0.);
    (value("FillForegnd").unwrap().text().to_owned(), number("FillPattern"), number("FillForegndTrans"))
}

#[test]
fn the_page_colour_of_a_scene_is_the_same_after_odg() {
    for (given, trans) in [("#123456", 0.), ("#12345680", 1. - 128. / 255.)] {
        let mut s = coloured_as(given);
        let dir = Dir::new();
        let out = dir.path("page.odg");
        run(&mut s, "file.save_as", json!({"path":out}));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path":out}));
        let (colour, pattern, transparency) = background_fill(&again, 1);
        assert_eq!((colour.as_str(), pattern), ("#123456", 1.), "{given}");
        // .odg holds opacity as a whole percentage.
        assert!((transparency - trans).abs() < 0.01, "{given}: {transparency}");
    }
}
