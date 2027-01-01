//! The links of a text that an undo brings back after a save took them out of the file: each stands round its words again, with the attributes that it had.

use std::sync::Arc;

use diacraft_doc::{Text, TextPart};
use diacraft_odg::{SaveNote, links_after};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write::text::write_runs::{chars, chars_of, shape, the_shape};

/// The start tag of a link to the page `page`, with the attributes `more`.
fn tag(page: &str, more: &str) -> String {
    format!(r#"<text:a xlink:type="simple" xlink:href="https://example.org/{page}"{more}>"#)
}

/// A drawing of one box that holds `words`.
fn drawing(words: &str) -> Drawing {
    Drawing::a4().page(&shape("x", "1cm", words))
}

/// `content` with a plain space for each counted one, which the writer puts after a link.
fn with_spaces(content: &str) -> String {
    content.replace("<text:s/>", " ")
}

/// The drawing of `o` with the parts `now` for the text of its box, as an edit of the engine leaves it.
fn retyped(o: &Open, now: Vec<TextPart>) -> diacraft_doc::Document {
    let mut doc = o.doc.clone();
    let id = the_shape(&doc).id;
    let was = the_shape(&doc).text.as_deref().unwrap().clone();
    let mut text = Text { parts: now, ext: was.ext.clone() };
    let links = links_after(&was, &text, &mut 0);
    text.ext.make_mut().odf.links = links;
    shape_mut(&mut doc, 0, id).text = Some(Arc::new(text));
    doc
}

/// Saves `o` with the parts `now`, and then as it was read. Gives the `content.xml` of the first save and of the second, and what the two said.
fn there_and_back(o: &Open, now: Vec<TextPart>) -> (String, String, [Vec<SaveNote>; 2]) {
    let gone = real(&retyped(o, now), &o.bytes, &o.index).unwrap();
    let back = real(&o.doc, &gone.bytes, &gone.index).unwrap();
    let again = real(&o.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == back.bytes, "a second save is no edit");
    assert_eq!(chars_of(the_shape(&open_bytes(back.bytes.clone()).doc)), chars_of(the_shape(&o.doc)));
    (part(&gone.bytes, "content.xml"), part(&back.bytes, "content.xml"), [gone.notes, back.notes])
}

#[test]
fn a_link_is_written_round_its_words_again_with_the_attributes_it_had() {
    let words = format!("<text:p>See {}the page</text:a> for more</text:p>", tag("a", ""));
    // (A link whose words alone are others goes to the words in their place.)
    for (now, stays) in [("See chapter two for more", true), ("Nothing of it", false), ("", false)] {
        let (gone, back, notes) = there_and_back(&open(&drawing(&words)), vec![chars(now)]);
        assert_eq!(gone.contains("<text:a "), stays, "{now:?}: {gone}");
        assert!(with_spaces(&back).contains(&words), "{now:?}: {back}");
        assert_eq!(notes[1], [], "{now:?}");
    }
}

/// A link that the save before left in the file keeps its bytes there, and beside it the other comes back.
#[test]
fn a_link_comes_back_beside_one_that_stayed() {
    let words = format!("<text:p>See {}the page</text:a> or {}the book</text:a> now</text:p>", tag("a", ""), tag("b", "  "));
    let o = open(&drawing(&words));
    let (gone, back, notes) = there_and_back(&o, vec![chars("the book now")]);
    assert_eq!((gone.matches("<text:a ").count(), gone.contains(&tag("b", "  "))), (1, true), "{gone}");
    assert!(with_spaces(&back).contains(&words), "{back}");
    assert_eq!(notes[1], []);
}

/// A prefix that the link does not declare is declared on its tag where the part binds it more than once, and is not where one declaration is all there is.
#[test]
fn the_tag_of_a_link_that_came_back_declares_what_the_part_binds_twice() {
    let words = format!("<text:p>See {}the page</text:a></text:p>", tag("a", ""));
    let other = shape("y", "8cm", r#"<text:p>See <text:a xmlns:xlink="http://www.w3.org/1999/xlink" xlink:href="b">it</text:a></text:p>"#);
    let (_, back, _) = there_and_back(&open(&Drawing::a4().page(&(shape("x", "1cm", &words) + &other))), vec![chars("Nothing")]);
    assert!(back.contains(r#"<text:a xmlns:xlink="http://www.w3.org/1999/xlink" xlink:type="simple""#), "{back}");
    assert_eq!(back.matches("https://example.org/a").count(), 1);
}

/// The work of a save that gives links back grows with the links and no faster.
#[test]
fn many_links_come_back_in_work_that_grows_with_them() {
    let many = |count: usize| {
        let links: String = (0..count).map(|at| format!("{}w{at}</text:a> ", tag(&at.to_string(), ""))).collect();
        let o = open(&drawing(&format!("<text:p>{links}end</text:p>")));
        let gone = real(&retyped(&o, vec![chars("Nothing")]), &o.bytes, &o.index).unwrap();
        let back = real(&o.doc, &gone.bytes, &gone.index).unwrap();
        assert_eq!(part(&back.bytes, "content.xml").matches("<text:a ").count(), count);
        back.work.cells_compared + back.work.order_steps + back.work.zero_steps
    };
    let (few, more) = (many(50), many(200));
    assert!(more < few * 5, "{few} steps for 50 links and {more} for 200");
}
