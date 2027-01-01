use diacraft_doc::Owner;

use super::*;
use crate::formatting::TextFormat;

/// A new drawing with `n` text boxes that say nothing, and their places.
fn boxes(n: u32) -> (Document, u32, Vec<ShapeRef>) {
    let mut doc = Document::new_blank();
    let page = 1;
    let places = (0..n)
        .map(|i| {
            let at = (1.0, 1.0 + 2.0 * f64::from(i));
            let id = crate::draw::add_text_box_above(&mut doc, page, at, (2.0, 1.0), "", 0, false).unwrap().id;
            doc.find_shape(Owner::Page(page), id).unwrap()
        })
        .collect();
    (doc, page, places)
}

#[test]
fn each_stretch_of_formats_is_one_pass_over_all_the_shapes() {
    // A pass looks at what is read through other sheets on the whole page: one for each shape would cost the shapes times the page.
    let (mut doc, page, places) = boxes(3);
    let bold = TextFormat { bold: Some(true), ..TextFormat::default() };
    let italic = TextFormat { italic: Some(true), ..TextFormat::default() };
    let spans = [Span::new(0, 3, bold), Span::new(4, 8, italic)];
    crate::tally::core::reset();
    assert!(put_words(&mut doc, page, &places, Words { text: "Red bold", spans: &spans }).unwrap());
    assert_eq!(crate::tally::core::text_formats(), 2);
    // Each shape has the words and their three runs: bold, plain and italic.
    for at in &places {
        let text = doc.shape(at).unwrap().text.as_ref().unwrap();
        assert_eq!(text.parts.iter().filter(|part| matches!(part, diacraft_doc::TextPart::Chars(_))).count(), 3, "{:?}", text.parts);
    }
}
