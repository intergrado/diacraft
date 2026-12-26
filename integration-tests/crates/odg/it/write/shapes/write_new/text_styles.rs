//! The paragraph styles that the new shapes of a file name for their texts: one for each style sheet that the texts are on.

use std::sync::Arc;

use diacraft_doc::{Links, Text, TextPart};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, open, open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};

/// The common styles of the drawing: one for the lines and the fills, and two for the texts.
const COMMON: &str = r#"<style:style style:name="Box" style:family="graphic"/><style:style style:name="Lead" style:family="paragraph"/><style:style style:name="Note" style:family="paragraph"/>"#;

#[test]
fn new_shapes_whose_texts_are_on_two_style_sheets_name_two_paragraph_styles() {
    let mut o = open(&Drawing::a4().common(COMMON).page(&custom("s1", "1cm")));
    let sheet = |name: &str| o.doc.styles.iter().find(|style| [&style.name, &style.name_u].iter().any(|n| n.as_deref() == Some(name))).unwrap().id;
    let (look, sheets) = (sheet("Box"), [sheet("Lead"), sheet("Note")]);
    for (at, text) in [sheets[0], sheets[1], sheets[0], sheets[1]].into_iter().enumerate() {
        let id = o.index.next_id(0).unwrap() + u32::try_from(at).unwrap();
        let mut shape = rectangle(id, &format!("New.{at}"), (1.0 + 2.0 * at as f64, 3.0, 1.0, 1.0));
        Arc::make_mut(&mut shape.sheet).links = Links { line: Some(look), fill: Some(look), text: Some(text) };
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("words"))], ..Text::default() }));
        push_shape(&mut o.doc, shape);
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let content = part(&saved.bytes, "content.xml");
    let of = |at: usize| {
        let element = content.split("<draw:").find(|element| element.contains(&format!("draw:name=\"New.{at}\""))).unwrap();
        element.split_once("draw:text-style-name=\"").unwrap().1.split('"').next().unwrap()
    };
    assert_eq!((of(0), of(1)), (of(2), of(3)), "{content}");
    assert_ne!(of(0), of(1), "{content}");
    for (name, parent) in [(of(0), "Lead"), (of(1), "Note")] {
        let style = content.split("<style:style ").find(|style| style.starts_with(&format!("style:name=\"{name}\""))).unwrap();
        assert!(style.contains(&format!("style:parent-style-name=\"{parent}\"")), "{style}");
    }
    let back = open_bytes(saved.bytes);
    let texts: Vec<_> = back.doc.pages.get(0).unwrap().shapes.iter().filter(|s| s.name.as_deref().is_some_and(|n| n.starts_with("New."))).collect();
    assert_eq!(texts.iter().map(|shape| shape.sheet.links.text).collect::<Vec<_>>(), [0, 1, 0, 1].map(|at| Some(sheets[at])));
}
