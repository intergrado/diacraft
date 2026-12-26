//! The pages that a session holds with the index of an `.odg`: as the file was read, which is before the open repairs the drawing, and what of them the drawing no longer shares.

use diacraft_odg::HeldPage;

use super::super::hold::{Sizer, held_beside};
use super::*;
use crate::odgfile::OdgState;

/// The shapes of each page of the drawing.
const SHAPES: usize = 30;

/// What `state` holds with its index beside the drawing of `s`, without the undo steps, which hold the drawing as it was opened too.
fn beside(s: &Session, state: &OdgState) -> u64 {
    let doc = s.save_inputs().unwrap().doc;
    held_beside(&doc, &doc, None, state.held_pages(), &[], u64::MAX, &mut 0)
}

fn state_of(s: &Session) -> OdgState {
    s.source().and_then(|file| file.odg()).unwrap().clone()
}

/// Whether the index holds the page at `at` as the file was read, and as the very page of the drawing.
fn shares_as_read(s: &Session, state: &OdgState, at: usize) -> bool {
    let page = s.document().unwrap().pages.get(at).unwrap();
    matches!(state.index().page(at).unwrap().held_page(), Some(HeldPage::AsRead(held)) if Arc::ptr_eq(held, page))
}

/// A session that opened a drawing holds its pages once: the index's are the drawing's own. Once every shape of a page has moved, the page as it was read is held for the index alone, and is counted.
#[test]
fn pages_as_read_cost_nothing_until_the_drawing_no_longer_shares_them() {
    let (mut s, dir) = opened_with(&drawing_with_pages(&[rectangles(SHAPES), rectangles(SHAPES)], ""));
    let state = state_of(&s);
    assert_eq!(state.held_pages().len(), 2, "both pages are held");
    assert!(shares_as_read(&s, &state, 0) && shares_as_read(&s, &state, 1));
    assert_eq!(beside(&s, &state), 0, "a page that the drawing shares costs nothing");
    let page = s.document().unwrap().pages.get(0).unwrap().clone();
    let ids: Vec<u32> = page.shapes.iter().map(|shape| shape.id).collect();
    s.execute("shape.move", &json!({ "page": page.id, "ids": ids, "dx": 0.25, "dy": 0.0 })).unwrap();
    let mut sizer = Sizer::default();
    let old: u64 = page.shapes.iter().map(|shape| sizer.shape_once(shape)).sum();
    let counted = beside(&s, &state);
    assert!(old > 0 && counted > old, "each of the {SHAPES} shapes as it was read, {old} bytes, and the page: {counted}");
    assert!(shares_as_read(&s, &state, 1), "the other page is the drawing's still");
    // Saved, the page is the one the save had, and the page as it was read is let go of.
    s.execute("file.save", &json!({})).unwrap();
    let saved = state_of(&s);
    assert!(matches!(saved.index().page(0).unwrap().held_page(), Some(HeldPage::AsSaved(_))) && shares_as_read(&s, &saved, 1));
    assert!(beside(&s, &saved) < old, "{} is less than {old}", beside(&s, &saved));
    let _ = std::fs::remove_dir_all(dir);
}

/// Past what a session may hold of the model, an edit is made when the drawing alone is no larger for it. The pages that the index holds of the drawing, as it was read and then as it was saved, are let
/// go of when that is judged, as the undo steps are.
#[test]
fn an_edit_of_every_shape_of_a_drawing_past_the_figure_is_made_while_the_index_holds_its_pages() {
    let (mut s, dir) = opened(SHAPES);
    let half = s.model_held().unwrap() / 2;
    s.lower_model_most(half);
    edit_every_shape(&mut s);
    s.execute("file.save", &json!({})).unwrap();
    assert!(matches!(state_of(&s).index().page(0).unwrap().held_page(), Some(HeldPage::AsSaved(_))));
    edit_every_shape(&mut s);
    let _ = std::fs::remove_dir_all(dir);
}

/// The one shape of the first page of `doc` as the containers it names itself in and out of: the text of its cell.
fn ties(doc: &Document) -> Option<String> {
    ties_of(doc.pages.get(0).unwrap())
}

fn ties_of(page: &diacraft_doc::Page) -> Option<String> {
    page.shapes.get(0).unwrap().sheet.cell("Relationships")?.formula.text().map(str::to_owned)
}

/// The open breaks a loop of containers that a file holds. The index holds the page as it was before that, so that the repair is a change of the drawing, and a save writes it.
#[test]
fn a_page_with_a_loop_of_containers_is_held_as_the_file_has_it_and_a_save_writes_the_repair() {
    let cells = "&lt;Sheet>&lt;Cell N=&quot;Relationships&quot; V=&quot;0&quot; F=&quot;SUM(DEPENDSON(1,Sheet.1!SheetRef()))&quot;/>&lt;/Sheet>";
    let style = format!(
        r##"<style:style style:name="loop" style:family="graphic"><style:graphic-properties xmlns:dc="urn:app.diacraft:extension" dc:version="1" dc:cells="{cells}"/></style:style>"##
    );
    let shape = r#"<draw:rect draw:style-name="loop" draw:layer="layout" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#;
    let (mut s, dir) = opened_with(&drawing_with_styles(shape, &style));
    let looped = Some("SUM(DEPENDSON(1,Sheet.1!SheetRef()))".to_owned());
    let repaired = ties(s.document().unwrap());
    assert_ne!(repaired, looped, "the open broke the loop");
    let state = state_of(&s);
    let Some(HeldPage::AsRead(held)) = state.index().page(0).unwrap().held_page() else { panic!("the page as it was read") };
    assert_eq!(ties_of(held), looped, "the page before the repair");
    assert!(beside(&s, &state) > 0, "a page the drawing does not share");
    // Saved with no edit but the repair, the file holds no loop, and the index the page that has none.
    s.execute("file.save", &json!({})).unwrap();
    let bytes = std::fs::read(dir.join("a.odg")).unwrap();
    let (doc, _) = diacraft_odg::read(&bytes, &diacraft_odg::Limits::default()).unwrap();
    assert_eq!(ties(&doc), repaired, "the file holds the repair");
    let state = state_of(&s);
    let Some(HeldPage::AsSaved(held)) = state.index().page(0).unwrap().held_page() else { panic!("the page as it was saved") };
    assert_eq!(ties_of(held), repaired);
    let _ = std::fs::remove_dir_all(dir);
}
