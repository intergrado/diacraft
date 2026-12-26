use std::sync::Arc;

use diacraft_doc::{ExtData, OdfText, RawAttrs, Text, TextPart};

use super::*;
use crate::write::runs_model::characters_stamp;

/// A text of the characters `now`, whose markup was read of the characters `read`, each paragraph with a link from and to these characters.
fn text(read: &[(&str, (u32, u32))], now: &str) -> Text {
    let link =
        |to: usize| RawElement { name: Arc::from("text:a"), attrs: RawAttrs::from_pairs([("xlink:href", format!("u{to}"))]), children: Vec::new() };
    let paragraphs = read
        .iter()
        .enumerate()
        .map(|(number, (characters, (from, to)))| {
            let as_read = Text { parts: vec![TextPart::Chars(Arc::from(*characters))], ..Text::default() };
            let model = model_paragraphs(&as_read, &mut 0).unwrap();
            let runs = vec![OdfRun { from: *from, to: *to, element: Some(Arc::new(link(number))), ..OdfRun::default() }];
            OdfParagraph { characters: Some(characters_stamp(&model.paras[0], [(*from, *to)].into_iter())), runs, ..OdfParagraph::default() }
        })
        .collect();
    let mut text = Text { parts: vec![TextPart::Chars(Arc::from(now))], ..Text::default() };
    *text.ext.make_mut() = ExtData { odf: OdfText { paragraphs, ..OdfText::default() }, ..ExtData::default() };
    text
}

fn found(text: &Text) -> Vec<(String, LinkPlace)> {
    text_links(text, &mut 0).into_iter().map(|link| (link.element.attrs.get("xlink:href").unwrap().to_owned(), link.at)).collect()
}

/// The links of the paragraphs whose characters are those they were read with, where they stand now, with paragraphs put in before them or after them.
#[test]
fn a_text_holds_the_links_of_the_paragraphs_it_has_still() {
    let read = [("see one", (4, 7)), ("two now", (0, 3))];
    let at = |paragraph, from, to| LinkPlace { paragraph, from, to };
    assert_eq!(found(&text(&read, "see one\ntwo now")), [("u0".to_owned(), at(0, 4, 7)), ("u1".to_owned(), at(1, 0, 3))]);
    assert_eq!(found(&text(&read, "see one\ntwo then")), [("u0".to_owned(), at(0, 4, 7))]);
    assert_eq!(found(&text(&read, "new\nsee one\ntwo now")), [("u0".to_owned(), at(1, 4, 7)), ("u1".to_owned(), at(2, 0, 3))]);
    assert_eq!(found(&text(&read, "see one\ntwo now\nnew")).len(), 2);
    assert_eq!(found(&text(&read, "other")), []);
    assert_eq!(found(&Text::default()), []);
}
