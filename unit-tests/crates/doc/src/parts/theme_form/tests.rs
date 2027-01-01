//! The styles beside *Theme*.

use std::sync::Arc;

use super::{DEFAULT_STYLES, all};
use crate::sheet::raw::{Placed, RawAttrs, RawElement, RawNode};
use crate::{Document, MAX_STYLES, Sheet, Style};

fn style(id: u32, name: &str, parent: u32) -> Arc<Style> {
    let sheet = Sheet { links: all(Some(parent)), ..Sheet::default() };
    Arc::new(Style { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), sheet: Arc::new(sheet), ..Style::default() })
}

fn themed() -> Document {
    let mut doc = Document::new_blank();
    doc.styles.push(style(6, "Theme", 0));
    doc
}

/// `doc` with settings that state the attributes `attrs`.
fn stating(mut doc: Document, attrs: &[(&str, &str)]) -> Document {
    let settings = RawElement { name: Arc::from("DocumentSettings"), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() };
    doc.passthrough.nodes_mut().clear();
    doc.passthrough.nodes_mut().push(Placed { after: 0, node: RawNode::Element(settings) });
    doc
}

fn stated(doc: &Document) -> Vec<(String, String)> {
    let RawNode::Element(el) = &doc.passthrough.iter().next().unwrap().node else { panic!("no settings") };
    el.attrs.iter().map(|(name, value)| (name.to_owned(), value.to_owned())).collect()
}

fn cells(doc: &Document, id: u32) -> Vec<(String, String)> {
    let sheet = &doc.style(id).unwrap().sheet;
    sheet.cells.iter().map(|(name, cell)| (name.as_str().to_owned(), cell.value.as_ref().unwrap().text().to_owned())).collect()
}

#[test]
fn a_drawing_with_a_theme_style_gets_the_three_beside_it_once() {
    let mut doc = themed();
    let before = doc.clone();
    assert!(doc.lacks_theme_form());
    assert_eq!(doc.default_style(), 0);
    assert!(doc.add_theme_form());
    let held: Vec<(u32, &str)> = doc.styles.iter().map(|style| (style.id, style.name_u.as_deref().unwrap())).collect();
    assert_eq!(held, [(0, "No Style"), (6, "Theme"), (3, "Normal"), (1, "Text Only"), (2, "None")]);
    assert_eq!([3, 1, 2].map(|id| doc.style(id).unwrap().sheet.links), [all(Some(6)), all(Some(3)), all(Some(3))]);
    let pair = |(name, value): (&str, &str)| (name.to_owned(), value.to_owned());
    let given = [("EnableLineProps", "1"), ("EnableFillProps", "1"), ("EnableTextProps", "1")].map(pair);
    let mut of_normal = cells(&doc, 3);
    of_normal.sort();
    let mut wanted = given.to_vec();
    wanted.sort();
    assert_eq!(of_normal, wanted);
    wanted.extend([("LinePattern", "0"), ("FillPattern", "0")].map(pair));
    wanted.sort();
    for id in [1, 2] {
        let mut held = cells(&doc, id);
        held.sort();
        assert_eq!(held, wanted, "style {id}");
    }
    assert_eq!(doc.default_style(), 3);
    let whole = doc.clone();
    assert!(!doc.add_theme_form() && doc == whole, "a second time changes nothing");
    assert!(doc.compared_with(&before).unwrap() == before, "what it was given can be taken back for a comparison");
    assert!(doc.compared_with(&whole).is_none(), "a comparison of two that have it");
}

#[test]
fn a_drawing_with_a_style_of_one_of_the_names_or_numbers_stays_as_it_is() {
    for (id, name) in [(3, "Normal"), (7, "none"), (1, "Own 1"), (2, "Own 2"), (9, "TEXT ONLY")] {
        let mut doc = themed();
        doc.styles.push(style(id, name, 0));
        let before = doc.clone();
        assert!(!doc.add_theme_form(), "{name} {id}");
        assert!(doc == before && doc.default_style() == 0, "{name} {id}");
    }
    let mut plain = Document::new_blank();
    assert!(!plain.add_theme_form(), "a drawing without a theme style");
    let mut full = themed();
    while full.styles.len() < MAX_STYLES - 2 {
        full.styles.push(style(7, "Own", 0));
    }
    assert!(!full.add_theme_form(), "a drawing with no room for three more");
}

#[test]
fn the_settings_that_a_file_stated_name_the_new_default_and_the_others_stay() {
    let with_form = |attrs: &[(&str, &str)]| {
        let mut doc = stating(themed(), attrs);
        doc.add_theme_form();
        assert_eq!(stated(&doc).len(), attrs.len(), "the form says nothing of them");
        doc
    };
    let pairs = |held: &[(&str, &str)]| held.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect::<Vec<_>>();
    let all_of = |value: &'static str| DEFAULT_STYLES.map(|name| (name, value)).to_vec();
    let of_the_root = [all_of("0"), vec![("DefaultGuideStyle", "0")]].concat();
    let mut doc = with_form(&of_the_root);
    assert!(doc.lacks_default_style());
    doc.name_default_style();
    assert_eq!(stated(&doc), pairs(&[all_of("3"), vec![("DefaultGuideStyle", "0")]].concat()));
    assert!(!doc.lacks_default_style());
    // Beside a drawing that has the form too, the default of the file alone is taken back.
    let taken_back = doc.compared_with(&doc).unwrap();
    assert_eq!((stated(&taken_back), taken_back.styles.len()), (pairs(&of_the_root), doc.styles.len()));
    // One that names a style of the drawing stays, and one that is not stated is.
    let mut doc = with_form(&[("TopPage", "1"), ("DefaultLineStyle", "7")]);
    doc.name_default_style();
    assert_eq!(stated(&doc), pairs(&[("TopPage", "1"), ("DefaultLineStyle", "7"), ("DefaultTextStyle", "3"), ("DefaultFillStyle", "3")]));
    // Settings with no attribute are the model's own: a new file states them. A drawing without the form names no default.
    assert!(!with_form(&[]).lacks_default_style());
    assert!(!stating(themed(), &of_the_root).lacks_default_style());
}

#[test]
fn a_form_that_is_in_use_or_was_changed_is_part_of_the_drawing() {
    let mut whole = themed();
    whole.add_theme_form();
    let mut used = whole.clone();
    used.styles.push(style(7, "Own", 3));
    assert!(used.compared_with(&themed()).is_none(), "a style of a person stands on Normal");
    let mut changed = whole.clone();
    Arc::make_mut(&mut Arc::make_mut(changed.styles.get_mut(3).unwrap()).sheet)
        .cells
        .insert(crate::CellName::new("LineWeight"), crate::Cell::constant(crate::Value::from_text("1")));
    assert!(changed.compared_with(&themed()).is_none(), "Text Only was given a weight");
    assert!(themed().compared_with(&themed()).is_none(), "a drawing that was given nothing");
}
