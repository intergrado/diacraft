//! What the file had round a paragraph whose letters were changed, in a drawing written from nothing: the letters are the drawing's, and the heading or the list is the file's that the drawing was read
//! from.

use std::sync::Arc;

use diacraft_doc::{Document, TextPart};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use super::model_text::{STYLES, content_of, drawing_with, model_of};

/// `inner` read as the text of a shape, with the letters `old` changed to `new`, written from nothing. → the text in the markup.
fn written(inner: &str, changes: &[(&str, &str)]) -> String {
    let mut doc: Document = model_of(&drawing_with(STYLES, inner));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let text = Arc::make_mut(Arc::make_mut(page.shapes.get_mut(0).unwrap()).text.as_mut().unwrap());
    for part in &mut text.parts {
        if let TextPart::Chars(letters) = part {
            *letters = changes.iter().fold(letters.to_string(), |letters, (old, new)| letters.replacen(old, new, 1)).into();
        }
    }
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    read(&bytes, &Limits::default()).unwrap();
    let xml = content_of(&bytes);
    let shape = &xml[xml.find("<draw:custom-shape").unwrap()..xml.find("<draw:enhanced-geometry").unwrap()];
    shape[shape.find("<text:").unwrap()..].to_owned()
}

fn numbered(items: &[&str]) -> String {
    let items: String = items.iter().map(|item| format!("<text:list-item><text:p>{item}</text:p></text:list-item>")).collect();
    format!(r#"<text:list text:style-name="L2">{items}</text:list>"#)
}

/// A numbered item reads with no bullet, so no cell says that it is one: a letter changed in it leaves it in its list, and the items after it with it.
#[test]
fn an_item_of_a_numbered_list_whose_letters_changed_stays_in_it() {
    let read = numbered(&["one", "two", "three"]);
    for (old, new) in [("one", "first"), ("two", "second"), ("three", "last")] {
        let items = ["one", "two", "three"].map(|item| if item == old { new } else { item });
        assert_eq!(written(&read, &[(old, new)]), numbered(&items), "{old}");
    }
    assert_eq!(written(&read, &[("one", "a"), ("two", "b"), ("three", "c")]), numbered(&["a", "b", "c"]), "each of them");
    let plain = "<text:list><text:list-item><text:p>one</text:p></text:list-item></text:list>";
    assert_eq!(written(plain, &[("one", "first")]), plain.replace("one", "first"), "a list of no style");
}

/// The place of an item is told by the paragraphs round it that did not change, also where the text has more of them than the file.
#[test]
fn a_changed_item_is_found_between_the_paragraphs_that_did_not_change() {
    let text = |items: &[&str], after: &str| format!("{}{after}", numbered(items));
    let read = text(&["one", "two", "three"], "<text:p>end</text:p>");
    let more = text(&["one", "second", "three"], "<text:p>end</text:p><text:p>more</text:p>");
    assert_eq!(written(&read, &[("two", "second"), ("end", "end\nmore")]), more);
}

/// No cell says that a line is a heading, or holds an attribute that DiaCraft does not read.
#[test]
fn a_heading_whose_letters_changed_is_the_same_heading() {
    let read = r#"<text:h text:outline-level="2">one</text:h><text:p xml:id="mark">two</text:p>"#;
    assert_eq!(written(read, &[("one", "first")]), read.replace("one", "first"));
    assert_eq!(written(read, &[("one", "first"), ("two", "second")]), read.replace("one", "first").replace("two", "second"));
}
