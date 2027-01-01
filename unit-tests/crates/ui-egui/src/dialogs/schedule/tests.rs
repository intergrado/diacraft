use diacraft_engine::Session;
use diacraft_engine::doc::{Owner, TextPart};

use super::*;

/// The words that the last member of the shape `id` of the page `page` holds.
fn words(s: &Session, page: u32, id: u32) -> String {
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    let text = shape.children.iter().next_back().and_then(|member| member.text.as_ref()).unwrap();
    text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// The list shows each form as the first mark of a timeline from 28 November 2026 on then shows its date.
#[test]
fn each_form_of_a_date_is_shown_as_a_timeline_shows_it() {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let made = s.execute("shape.drop", &json!({"master": "timeline.block-timeline", "page": page, "x": 5.0, "y": 5.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    for (form, shown) in DATE_FORM.into_iter().zip(DATE_FORM_SHOWN) {
        let ask = json!({"id": id, "page": page, "start": "2026-11-28", "finish": "2027-02-28", "date_format": form});
        s.execute("timeline.configure", &ask).unwrap_or_else(|refused| panic!("{form}: {refused}"));
        let marks: Vec<u32> = s.document().unwrap().page(page).unwrap().shapes.iter().map(|shape| shape.id).filter(|shape| *shape != id).collect();
        let texts: Vec<String> = marks.iter().map(|mark| words(&s, page, *mark)).collect();
        assert!(texts.iter().any(|text| text == shown), "{form}: {texts:?}, not {shown}");
    }
}

/// The dates of a timeline are English whatever the language of the window, so the list shows them as they are.
#[test]
fn the_forms_of_a_date_are_no_words_to_translate() {
    for shown in DATE_FORM_SHOWN {
        assert_eq!(shown_word("schedule.date_format", shown), shown);
    }
}
