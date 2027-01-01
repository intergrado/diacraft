//! A link in the text of a shape (`text:a`) and an edit of its paragraph: the link stays on its words, with its address and its bytes.
//!
//! The first file is one as LibreOffice writes it: a box that says "See this page first", with "this page" a link. Each test makes an edit as the engine leaves it in the model, saves it into the file,
//! reads the file made with the crate's reader, and saves the same model again, which is no edit.

pub(crate) mod divided;

use std::sync::Arc;

use diacraft_doc::TextPart;
use diacraft_odg::{OriginalPackage, WriteError, WriteOptions, WriteWork, Written, write_counted};
use diacraft_testkit_base::rng::SplitMix;

use crate::package::flat::Flat;
use crate::package::flat_write;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real};
use crate::write::text::write_runs::{chars, chars_of, set_parts, set_row, shape, the_shape};

/// The start tag of the link of the first file, and the whole link.
const TAG: &str = r#"<text:a xlink:type="simple" xlink:href="https://example.org/page">"#;

const END: &str = "</text:a>";

/// A bold text style, and two that a link's tag names.
const STYLES: &str = concat!(
    r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#,
    r##"<style:style style:name="T5" style:family="text"><style:text-properties fo:color="#000080"/></style:style>"##,
    r##"<style:style style:name="T6" style:family="text"><style:text-properties fo:color="#800000"/></style:style>"##
);

const LIST: &str = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="&#8226;"/></text:list-style>"#;

/// The shape with the text `inner`, in a file with no text style: the first a save makes is `T1`.
fn drawing(inner: &str) -> Drawing {
    Drawing::a4().auto(LIST).page(&shape("x", "1cm", inner))
}

/// The same in a file with the text styles [`STYLES`].
fn styled(inner: &str) -> Drawing {
    Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner))
}

/// The paragraph of the first file: "See this page first", "this page" a link.
fn first() -> String {
    format!("<text:p>See {TAG}this page{END} first</text:p>")
}

/// What is written in the shape: from its start tag to its geometry.
fn text_of(saved: &Written) -> String {
    let after = part(&saved.bytes, "content.xml");
    let from = after.find("<draw:custom-shape").and_then(|k| after[k..].find('>').map(|e| k + e + 1)).unwrap();
    after[from..after.find("<draw:enhanced-geometry").unwrap()].to_owned()
}

/// Saves the model, and holds what every save of a text with links does: the file reads as the model's characters, and a second and a third save are no edit and give the same bytes.
fn saved(o: &Open) -> Written {
    let w = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let back = open_bytes(w.bytes.clone());
    assert_eq!(chars_of(the_shape(&back.doc)), chars_of(the_shape(&o.doc)), "the file reads as the model's characters");
    let again = real(&o.doc, &w.bytes, &w.index).unwrap_or_else(|e| panic!("a second save: {e}"));
    assert!(!again.edited && again.bytes == w.bytes, "a second save is no edit");
    let third = real(&o.doc, &again.bytes, &again.index).unwrap_or_else(|e| panic!("a third save: {e}"));
    assert!(!third.edited && third.bytes == w.bytes, "a third save is no edit");
    w
}

/// The markup of the paragraphs `inner` once their characters are `now`, and the classes of the notes of the save.
fn retyped(inner: &str, now: &str) -> (String, Vec<&'static str>) {
    with_parts(&drawing(inner), vec![chars(now)])
}

/// The same of the drawing `d` once the parts of the text are `now`.
fn with_parts(d: &Drawing, now: Vec<TextPart>) -> (String, Vec<&'static str>) {
    let mut o = open(d);
    set_parts(&mut o, now);
    let w = saved(&o);
    (text_of(&w), w.notes.iter().map(|n| n.class()).collect())
}

/// [`retyped`] for an edit the save says nothing of.
fn quietly(inner: &str, now: &str) -> String {
    let (text, notes) = retyped(inner, now);
    assert!(notes.is_empty(), "{inner} to {now:?}: {notes:?}");
    text
}

/// The markup of `inner` once the characters from `from` to `to` of its text are bold.
fn bold(inner: &str, from: usize, to: usize) -> String {
    let mut o = open(&drawing(inner));
    make_bold(&mut o, from, to);
    text_of(&saved(&o))
}

fn make_bold(o: &mut Open, from: usize, to: usize) {
    let text: Vec<char> = chars_of(the_shape(&o.doc)).chars().collect();
    let cut = |a: usize, b: usize| text[a..b].iter().collect::<String>();
    set_row(o, "Character", 1, &[("Style", 1.0)]);
    set_parts(o, vec![chars(&cut(0, from)), TextPart::Cp(1), chars(&cut(from, to)), TextPart::Cp(0), chars(&cut(to, text.len()))]);
}

/// The words of a refusal.
fn refusal(result: Result<Written, WriteError>) -> String {
    match result {
        Err(WriteError::Unsupported(words)) => words.to_owned(),
        Err(other) => panic!("another error: {other}"),
        Ok(w) => panic!("the save was not refused: {}", text_of(&w)),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------ the file of the run

#[test]
fn a_word_beside_a_link_is_changed_and_the_link_keeps_its_bytes() {
    assert_eq!(quietly(&first(), "See this page now"), format!("<text:p>See {TAG}this page{END} now</text:p>"));
    assert_eq!(quietly(&first(), "Read this page first"), format!("<text:p>Read {TAG}this page{END} first</text:p>"));
}

#[test]
fn a_word_beside_a_link_is_made_bold_and_the_link_keeps_its_place() {
    assert_eq!(
        bold(&first(), 0, 3),
        format!(r#"<text:p><text:span text:style-name="T1">See</text:span> {TAG}this page{END}<text:s/>first</text:p>"#)
    );
}

#[test]
fn a_part_of_a_link_made_bold_is_one_link_round_two_spans() {
    let after = bold(&first(), 9, 13);
    assert_eq!(after, format!(r#"<text:p>See {TAG}this <text:span text:style-name="T1">page</text:span>{END}<text:s/>first</text:p>"#));
}

#[test]
fn all_three_edits_at_once_keep_the_link_the_bold_and_the_address() {
    let mut o = open(&drawing(&first()));
    set_row(&mut o, "Character", 1, &[("Style", 1.0)]);
    set_parts(
        &mut o,
        vec![TextPart::Cp(1), chars("See"), TextPart::Cp(0), chars(" this "), TextPart::Cp(1), chars("page"), TextPart::Cp(0), chars(" now")],
    );
    let b = |t: &str| format!(r#"<text:span text:style-name="T1">{t}</text:span>"#);
    assert_eq!(text_of(&saved(&o)), format!("<text:p>{} {TAG}this {}{END}<text:s/>now</text:p>", b("See"), b("page")));
}

// ------------------------------------------------------------------------------------------------------------------------------------ the rows of the rule

/// Each row of the rule on a paragraph with one link, and with a second link after it, which keeps its words and its address whatever is done to the first.
#[test]
fn each_edit_leaves_the_link_where_the_rule_says_and_a_second_link_on_its_words() {
    let p = |inner: String| format!("<text:p>{inner}</text:p>");
    let link = |words: &str| format!("{TAG}{words}{END}");
    let cases: [(&str, &str, String); 9] = [
        ("typed before it", "Go see this page first", p(format!("Go see {} first", link("this page")))),
        ("typed right at its start", "See Xthis page first", p(format!("See X{}<text:s/>first", link("this page")))),
        ("typed right at its start, as its first letter", "See tthis page first", p(format!("See t{}<text:s/>first", link("this page")))),
        ("typed right after it", "See this pageX first", p(format!("See {}X first", link("this page")))),
        ("typed inside it", "See this web page first", p(format!("See {} first", link("this web<text:s/>page")))),
        ("deleted inside it", "See page first", p(format!("See {} first", link("page")))),
        ("its words deleted", "See  first", p("See <text:s/>first".to_owned())),
        ("typed over its words", "See that site first", p(format!("See {} first", link("that site")))),
        ("changed on both sides", "Look at this page now", p(format!("Look at {}<text:s/>now", link("this page")))),
    ];
    let other = r#"<text:a xlink:href="https://example.org/b">more</text:a>"#;
    for (what, now, expected) in cases {
        assert_eq!(quietly(&first(), now), expected, "{what}");
        let two = first().replace("</text:p>", &format!(" or {other}</text:p>"));
        let after = quietly(&two, &format!("{now} or more"));
        assert!(after.ends_with(&format!(" or {other}</text:p>")), "{what}, with a second link: {after}");
        assert_eq!(after.matches(TAG).count(), expected.matches(TAG).count(), "{what}, with a second link: {after}");
        let words = |markup: &str| markup.split_once(TAG).map(|(_, rest)| rest.split_once(END).unwrap().0.to_owned());
        assert_eq!(words(&after), words(&expected), "{what}, with a second link: {after}");
    }
}

/// Enter in a link makes two links with one address, one in each paragraph, and an `xml:id`, which names one element, stays with the first. Backspace after it leaves each link on its words.
#[test]
fn enter_in_a_link_makes_two_and_an_id_stays_with_the_first() {
    let with_id = TAG.replace("<text:a ", r#"<text:a xml:id="lnk1" "#);
    let inner = format!("<text:p>See {with_id}this page{END} first</text:p>");
    let mut o = open(&drawing(&inner));
    set_parts(&mut o, vec![chars("See this\npage first")]);
    let w = saved(&o);
    assert_eq!(text_of(&w), format!("<text:p>See {with_id}this{END}</text:p><text:p>{TAG}page{END}<text:s/>first</text:p>"));
    assert!(w.notes.is_empty(), "{:?}", w.notes);
    // The two paragraphs joined again.
    let mut o = open_bytes(w.bytes);
    set_parts(&mut o, vec![chars("See thispage first")]);
    assert_eq!(text_of(&saved(&o)), format!("<text:p>See {with_id}this{END}{TAG}page{END}<text:s/>first</text:p>"));
}

/// Enter at an edge of a link leaves it whole, in the paragraph its words are in.
#[test]
fn enter_at_an_edge_of_a_link_leaves_it_whole() {
    assert_eq!(
        quietly(&first(), "See \nthis page first"),
        format!("<text:p>See<text:s/></text:p><text:p>{TAG}this page{END}<text:s/>first</text:p>")
    );
    assert_eq!(quietly(&first(), "See this page\n first"), format!("<text:p>See {TAG}this page{END}</text:p><text:p><text:s/>first</text:p>"));
}

/// A text replaced as a whole keeps a link whose words it has, and loses one whose words it has not: the save says so once for the shape.
#[test]
fn a_text_replaced_whole_keeps_the_links_whose_words_it_has_and_the_save_says_which_it_lost() {
    assert_eq!(quietly(&first(), "Now read this page, please"), format!("<text:p>Now read {TAG}this page{END}, please</text:p>"));
    let (after, notes) = retyped(&first(), "Nothing of it");
    assert_eq!((after.as_str(), notes), ("<text:p>Nothing of it</text:p>", vec!["text_links_left_out"]));
    let two = first().replace(" first", &format!(" or {TAG}that one{END}"));
    let mut o = open(&drawing(&two));
    set_parts(&mut o, vec![chars("Nothing of it")]);
    let w = saved(&o);
    let words: Vec<String> = w.notes.iter().map(ToString::to_string).collect();
    assert_eq!(words.len(), 1, "one note for the shape: {words:?}");
    assert!(words[0].starts_with("2 links of the text of shape") && words[0].contains("on page 1 are not in the file"), "{words:?}");
}

/// "here" twice, the second of them a link: the link goes to the second of the new text when that holds it twice too, and to none when it does not. "there" is not "here".
#[test]
fn a_link_goes_to_the_same_one_of_its_words() {
    let inner = format!("<text:p>go here or {TAG}here{END} now</text:p>");
    assert_eq!(quietly(&inner, "come here and here then"), format!("<text:p>come here and {TAG}here{END}<text:s/>then</text:p>"));
    for now in ["come here and there then", "come there and there then", "come here and here or here then"] {
        let (after, notes) = retyped(&inner, now);
        assert_eq!((after, notes), (format!("<text:p>{now}</text:p>"), vec!["text_links_left_out"]), "{now}");
    }
    // Two links whose words change places each keep their address.
    let other = r#"<text:a xlink:href="https://example.org/b">"#;
    let inner = format!("<text:p>x {TAG}alpha{END} and {other}beta{END} y</text:p>");
    assert_eq!(quietly(&inner, "z beta or alpha w"), format!("<text:p>z {other}beta{END}<text:s/>or {TAG}alpha{END}<text:s/>w</text:p>"));
}

/// Two paragraphs joined, and a paragraph with a link taken out.
#[test]
fn joined_paragraphs_keep_their_links_and_a_paragraph_taken_out_takes_its_own() {
    let two = format!("<text:p>one {TAG}alpha{END}</text:p><text:p>{TAG}beta{END} two</text:p>");
    assert_eq!(quietly(&two, "one alpha, beta two"), format!("<text:p>one {TAG}alpha{END}, {TAG}beta{END}<text:s/>two</text:p>"));
    assert_eq!(quietly(&two, "one alpha"), format!("<text:p>one {TAG}alpha{END}</text:p>"));
    assert_eq!(quietly(&two, "beta two"), format!("<text:p>{TAG}beta{END} two</text:p>"));
}

/// A paragraph taken out beside one with a link leaves its bookmark in that one, whose bytes stay.
#[test]
fn a_bookmark_of_a_paragraph_taken_out_goes_into_the_paragraph_with_a_link() {
    let mark = r#"<text:bookmark text:name="B"/>"#;
    assert_eq!(
        quietly(&format!("{}<text:p>gone{mark}</text:p>", first()), "See this page first"),
        first().replace("</text:p>", &format!("{mark}</text:p>"))
    );
    assert_eq!(
        quietly(&format!("<text:p>gone{mark}</text:p>{}", first()), "See this page first"),
        first().replace("<text:p>", &format!("<text:p>{mark}"))
    );
}

// ------------------------------------------------------------------------------------------------------------------------------------ what stands in and round a link

/// A link in a span, a span in a link, and a link whose tag names text styles: the link stands outside the spans of its words when the paragraph is written whole, and the styles its tag names stay in the
/// file.
#[test]
fn spans_in_and_round_a_link_and_the_styles_its_tag_names_stay() {
    let span = |t: &str| format!(r#"<text:span text:style-name="T1">{t}</text:span>"#);
    let within = styled(&format!("<text:p>{}</text:p>", span(&format!("Ask {TAG}the desk{END} now"))));
    let (after, notes) = with_parts(&within, vec![chars("Ask the desk then")]);
    assert_eq!((after, notes), (format!("<text:p>{}</text:p>", span(&format!("Ask {TAG}the desk{END} then"))), vec![]));
    let (after, notes) = with_parts(&within, vec![chars("Do ask the desk, then")]);
    assert_eq!((after, notes), (format!("<text:p>{}{TAG}{}{END}{}</text:p>", span("Do ask "), span("the desk"), span(", then")), vec![]));
    let round = styled(&format!("<text:p>Ask {TAG}the {}{END} now</text:p>", span("desk")));
    let now = vec![chars("Do ask the "), TextPart::Cp(1), chars("desk"), TextPart::Cp(0), chars(", then")];
    let (after, notes) = with_parts(&round, now);
    assert_eq!((after, notes), (format!("<text:p>Do ask {TAG}the {}{END}, then</text:p>", span("desk")), vec![]));
    // The styles of the tag, which nothing else names.
    let named = TAG.replace("<text:a ", r#"<text:a text:style-name="T5" text:visited-style-name="T6" "#);
    let mut o = open(&styled(&format!("<text:p>See {named}this page{END} first</text:p>")));
    make_bold(&mut o, 0, 3);
    let w = saved(&o);
    let content = part(&w.bytes, "content.xml");
    assert!(content.contains(&named) && content.contains(r#"style:name="T5""#) && content.contains(r#"style:name="T6""#), "{content}");
    // And go with it.
    set_parts(&mut o, vec![chars("See first")]);
    let content = part(&saved(&o).bytes, "content.xml");
    assert!(!content.contains("<text:a ") && !content.contains(r#"style:name="T5""#) && !content.contains(r#"style:name="T6""#), "{content}");
}

/// A bookmark at each edge of a link, inside it and outside it, stays on its side when the paragraph is written whole.
#[test]
fn a_bookmark_at_an_edge_of_a_link_stays_on_its_side() {
    let m = |name: &str| format!(r#"<text:bookmark text:name="{name}"/>"#);
    let inner = format!("<text:p>See {}{TAG}{}this page{}{END}{} first</text:p>", m("A"), m("B"), m("C"), m("D"));
    let after = bold(&inner, 0, 3);
    let expected = format!(
        r#"<text:p><text:span text:style-name="T1">See</text:span> {}{TAG}{}this page{}{END}{}<text:s/>first</text:p>"#,
        m("A"),
        m("B"),
        m("C"),
        m("D")
    );
    assert_eq!(after, expected);
    // A link whose words go leaves the marks that stood in it.
    let after = quietly(&inner, "See  first");
    assert_eq!(after, format!("<text:p>See {}{}{}{}<text:s/>first</text:p>", m("A"), m("B"), m("C"), m("D")));
}

/// A page number in a link, two links side by side, a link that starts a paragraph and one that ends it, and the space right after one, which is written as LibreOffice writes it.
#[test]
fn fields_neighbours_and_the_ends_of_a_paragraph_keep_a_link_whole() {
    let number = "<text:page-number>3</text:page-number>";
    let inner = format!("<text:p>On {TAG}page {number}{END} here</text:p>");
    let mut o = open(&drawing(&inner));
    let parts: Vec<TextPart> = the_shape(&o.doc).text.as_ref().unwrap().parts.to_vec();
    let parts = parts
        .into_iter()
        .map(|p| if matches!(&p, TextPart::Chars(c) if c.starts_with("On")) { chars("Look on page ") } else { p })
        .collect::<Vec<_>>();
    let parts = parts.into_iter().map(|p| if matches!(&p, TextPart::Chars(c) if &**c == " here") { chars(" there") } else { p }).collect();
    set_parts(&mut o, parts);
    let w = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text_of(&w), format!("<text:p>Look on {TAG}page {number}{END}<text:s/>there</text:p>"));
    let other = r#"<text:a xlink:href="https://example.org/b">"#;
    let side = format!("<text:p>{TAG}one{END}{other}two{END}</text:p>");
    assert_eq!(quietly(&side, "a onetwo b"), format!("<text:p>a {TAG}one{END}{other}two{END}<text:s/>b</text:p>"));
    assert_eq!(quietly(&side, "onetwo b"), format!("<text:p>{TAG}one{END}{other}two{END}<text:s/>b</text:p>"));
    assert_eq!(quietly(&side, "a onetwo"), format!("<text:p>a {TAG}one{END}{other}two{END}</text:p>"));
}

/// A link with no words shows nothing: an edit in place leaves it, and a paragraph written whole leaves it out, with no word.
#[test]
fn a_link_with_no_words_is_left_by_an_edit_in_place_and_not_written_again() {
    for empty in [format!("{TAG}{END}"), TAG.replace('>', "/>")] {
        let inner = format!("<text:p>See {empty}this page</text:p>");
        assert_eq!(quietly(&inner, "See this site"), format!("<text:p>See {empty}this site</text:p>"), "{empty}");
        // (A paragraph with nothing in it but runs has each run written alone, and the space at the start of one is `text:s`.)
        assert_eq!(bold(&inner, 0, 3), r#"<text:p><text:span text:style-name="T1">See</text:span><text:s/>this page</text:p>"#, "{empty}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------ where the text is

/// A list's item, a text box and a flat drawing: the same rule.
#[test]
fn a_link_in_a_list_a_text_box_and_a_flat_drawing_keeps_its_words() {
    let item = |p: &str| format!(r#"<text:list text:style-name="L1"><text:list-item>{p}</text:list-item></text:list>"#);
    let mut o = open(&drawing(&item(&first())));
    let parts: Vec<TextPart> = the_shape(&o.doc).text.as_ref().unwrap().parts.to_vec();
    let look = |now: &str| parts.iter().map(|p| if matches!(p, TextPart::Chars(_)) { chars(now) } else { p.clone() }).collect::<Vec<_>>();
    set_parts(&mut o, look("Look at this page now"));
    assert_eq!(text_of(&saved(&o)), item(&format!("<text:p>Look at {TAG}this page{END}<text:s/>now</text:p>")));
    set_parts(&mut o, look("See this\npage first"));
    assert_eq!(
        text_of(&saved(&o)),
        format!(
            r#"<text:list text:style-name="L1"><text:list-item><text:p>See {TAG}this{END}</text:p></text:list-item><text:list-item><text:p>{TAG}page{END}<text:s/>first</text:p></text:list-item></text:list>"#
        )
    );
    let frame = format!(
        "\n    <draw:frame draw:name=\"x\" svg:x=\"1cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><draw:text-box>{}</draw:text-box></draw:frame>",
        first()
    );
    let mut o = open(&Drawing::a4().page(&frame));
    set_parts(&mut o, vec![chars("Look at this page now")]);
    let content = part(&saved(&o).bytes, "content.xml");
    let written = format!("<text:p>Look at {TAG}this page{END}<text:s/>now</text:p>");
    assert!(content.contains(&format!("<draw:text-box>{written}</draw:text-box>")), "{content}");
    let mut o = open_bytes(Flat::of(&drawing(&first())).bytes());
    set_parts(&mut o, vec![chars("Look at this page now")]);
    let w = flat_write::save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    flat_write::second_save_is_no_edit(&o.doc, &w);
    let flat = flat_write::text_of(&w.bytes);
    assert!(flat.contains(&written), "{flat}");
}

/// Attributes in single quotes, a prefix that is not `text`, and `xlink` bound on the paragraph: the tag is the file's, byte for byte.
#[test]
fn the_tag_of_a_link_is_copied_as_the_file_spells_it() {
    let quoted = "<text:a xlink:type='simple' xlink:href='https://example.org/?a=1&amp;b=\"2\"'  >";
    assert_eq!(
        quietly(&first().replace(TAG, quoted), "Look at this page now"),
        format!("<text:p>Look at {quoted}this page{END}<text:s/>now</text:p>")
    );
    let declared = r#"<text:p xmlns:web="http://www.w3.org/1999/xlink">"#;
    let tag = r#"<text:a web:href="https://example.org/page">"#;
    let inner = first().replace("<text:p>", declared).replace(TAG, tag);
    assert_eq!(quietly(&inner, "Look at this page now"), format!("{declared}Look at {tag}this page{END}<text:s/>now</text:p>"));
    // Another paragraph has no such binding, and neither has one whose span bound it: the link is not written there.
    let mut o = open(&drawing(&inner));
    set_parts(&mut o, vec![chars("See this\npage first")]);
    assert!(refusal(real(&o.doc, &o.bytes, &o.index)).contains("namespace prefixes"));
    let span = r#"<text:span xmlns:web="http://www.w3.org/1999/xlink">"#;
    let mut o = open(&drawing(&format!("<text:p>{span}See {tag}this page{END} first</text:span></text:p>")));
    set_parts(&mut o, vec![chars("Look at this page now")]);
    assert!(refusal(real(&o.doc, &o.bytes, &o.index)).contains("namespace prefixes"));
    // Its own binding goes with it.
    let own = r#"<text:a xmlns:web="http://www.w3.org/1999/xlink" web:href="https://example.org/page">"#;
    let after = quietly(&first().replace(TAG, own), "See this\npage first");
    assert_eq!(after, format!("<text:p>See {own}this{END}</text:p><text:p>{own}page{END}<text:s/>first</text:p>"));
}

/// A link in a link, and a link that holds an element the writer does not map, are refused where their paragraph is written whole, in the words of any other such element.
#[test]
fn a_link_in_a_link_and_one_that_holds_what_the_writer_does_not_map_are_refused_in_words() {
    for held in [format!("{TAG}page{END}"), r#"<text:change-start text:change-id="c"/>page"#.to_owned(), "<office:event-listeners/>page".to_owned()] {
        let mut o = open(&drawing(&format!("<text:p>See {TAG}this {held}{END} first</text:p>")));
        set_parts(&mut o, vec![chars("Look at this page now")]);
        assert!(refusal(real(&o.doc, &o.bytes, &o.index)).contains("does not map"), "{held}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------ the cost

/// The counts of a save of `o`, which must be made.
fn counted(o: &Open) -> WriteWork {
    let mut work = WriteWork::default();
    let saved = write_counted(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default(), &mut work);
    let saved = saved.unwrap_or_else(|e| panic!("the save was refused: {} ({e})", e.class()));
    assert_eq!(chars_of(the_shape(&open_bytes(saved.bytes).doc)), chars_of(the_shape(&o.doc)));
    work
}

/// A paragraph of `n` links of one word, the words of `lengths` lengths, with `change` made of its characters.
fn many(n: usize, lengths: usize, change: impl Fn(&str) -> String) -> Open {
    let word = |k: usize| "w".repeat(1 + k % lengths);
    let inner: String = (0..n).map(|k| format!(r#"<text:a xlink:href="u{k}">{}</text:a> "#, word(k))).collect();
    let mut o = open(&drawing(&format!("<text:p>a {inner}b</text:p>")));
    let text = chars_of(the_shape(&o.doc));
    set_parts(&mut o, vec![chars(&change(&text))]);
    o
}

/// 100,000 links in one paragraph, with a letter changed after them, and with both ends of the paragraph changed so that every link is looked for by its words: each is saved, and the work grows with the
/// links and not with their square.
#[test]
fn the_work_of_a_paragraph_of_links_grows_with_the_links() {
    type Case<'a> = (&'a str, usize, &'a dyn Fn(&str) -> String);
    let ends = |t: &str| format!("x{}y", &t[1..t.len() - 1]);
    let last = |t: &str| format!("{}y", &t[..t.len() - 1]);
    let after = |t: &str| format!("{}z{}", &t[..t.len() - 2], &t[t.len() - 2..]);
    let units = |w: &WriteWork| [w.zero_steps, w.tokenized_bytes, w.bytes_copied, w.order_steps];
    let cases: [Case<'_>; 4] = [
        ("one letter, in place", 3, &last),
        ("a letter typed after the last link", 3, &after),
        ("both ends", 1, &ends),
        ("both ends, words of 40 lengths", 40, &ends),
    ];
    for (what, lengths, change) in cases {
        let [base, small, large] = [1usize, 1_000, 4_000].map(|n| units(&counted(&many(n, lengths, change))));
        for ((b, s), l) in base.into_iter().zip(small).zip(large) {
            let (s_extra, l_extra) = (s.saturating_sub(b), l.saturating_sub(b));
            assert!(l_extra * 10 <= s_extra * 42 + 6_400, "{what}: {b}, {s}, {l}");
        }
    }
    let o = many(100_000, 1, ends);
    let w = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text_of(&w).matches("<text:a ").count(), 100_000, "each link is found by its words");
    for change in [&last as &dyn Fn(&str) -> String, &after] {
        let o = many(100_000, 3, change);
        let w = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(text_of(&w).matches("<text:a ").count(), 100_000);
    }
}

/// A link with a megabyte of attributes is copied once for each part it has.
#[test]
fn a_link_with_a_megabyte_of_attributes_is_kept() {
    let tag = TAG.replace(">", &format!(r#" office:title="{}">"#, "t".repeat(1 << 20)));
    let after = quietly(&first().replace(TAG, &tag), "Look at this page now");
    assert_eq!(after, format!("<text:p>Look at {tag}this page{END}<text:s/>now</text:p>"));
}

/// The text of the shape is replaced by none: the links go with it.
#[test]
fn a_text_deleted_whole_takes_its_links() {
    let mut o = open(&drawing(&first()));
    let id = crate::write::text::write_runs::id_of(&o.doc);
    crate::write::plan::write_core::shape_mut(&mut o.doc, 0, id).text = Some(Arc::new(diacraft_doc::Text::default()));
    let w = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(!text_of(&w).contains("text:a") && w.notes.is_empty(), "{} {:?}", text_of(&w), w.notes);
}

// ------------------------------------------------------------------------------------------------------------------------------------ random paragraphs and edits

/// Letters and spaces, few enough that words repeat.
fn random_words(rng: &mut SplitMix) -> String {
    (0..=rng.below(5)).map(|_| ["a", "b", "ab", " ", "c "][rng.below(5)]).collect()
}

/// A paragraph of words, bookmarks, bold spans and links, the marks and the links numbered on from `next`.
fn random_paragraph(rng: &mut SplitMix, next: &mut usize) -> String {
    let mut out = String::new();
    for _ in 0..=rng.below(5) {
        *next += 1;
        let words = random_words(rng);
        match rng.below(6) {
            0 => out.push_str(&format!(r#"<text:bookmark text:name="M{next}"/>"#)),
            1 => out.push_str(&format!(r#"<text:span text:style-name="T1">{words}</text:span>"#)),
            2 | 3 => out.push_str(&format!(r#"<text:a xlink:href="u{next}">{words}</text:a>"#)),
            4 => out.push_str(&format!(
                r#"<text:a xlink:href="u{next}">{words}<text:bookmark text:name="M{next}"/><text:span text:style-name="T1">b{words}</text:span></text:a>"#
            )),
            _ => out.push_str(&words),
        }
    }
    format!("<text:p>{out}</text:p>")
}

/// The links of the shape's text as it was read: the address, the paragraph and the characters of each.
fn read_links(o: &Open) -> Vec<(String, String, (usize, usize))> {
    let text = the_shape(&o.doc).text.as_ref();
    let paragraphs: Vec<String> = chars_of(the_shape(&o.doc)).split('\n').map(str::to_owned).collect();
    let held = text.and_then(|t| t.ext.get()).map(|e| e.odf.paragraphs.clone()).unwrap_or_default();
    let mut out = Vec::new();
    for (paragraph, markup) in paragraphs.iter().zip(&held) {
        for run in &markup.runs {
            let Some(element) = run.element.as_ref().filter(|e| &*e.name == "text:a") else { continue };
            let (from, to) = (run.from as usize, run.to as usize);
            let words = paragraph.chars().skip(from).take(to - from).collect();
            out.push((element.attrs.get("xlink:href").unwrap().to_owned(), words, (from, to)));
        }
    }
    out
}

/// Random edits, one to three between two saves, of random paragraphs: the save is refused in words or made, the file reads with the model's characters, each mark is in it once, no link is made round no character,
/// and in a text of one paragraph a link that lies in what the two texts share at either end has its words, and no link is there twice.
#[test]
fn a_random_edit_of_paragraphs_with_links_keeps_every_link_it_does_not_touch() {
    let mut made = 0;
    for seed in 0..1_500 {
        let rng = &mut SplitMix(seed);
        let mut next = 0;
        let inner: String = (0..=rng.below(2)).map(|_| random_paragraph(rng, &mut next)).collect();
        let mut o = open(&styled(&inner));
        let old: Vec<char> = chars_of(the_shape(&o.doc)).chars().collect();
        if old.is_empty() {
            continue;
        }
        let before = read_links(&o);
        let mut now = old.clone();
        for _ in 0..=rng.below(3) {
            let from = rng.below(now.len() + 1);
            let to = (from + rng.below(4)).min(now.len());
            let put = if rng.below(8) == 0 { "\n".to_owned() } else { random_words(rng) };
            now.splice(from..to, put.chars());
        }
        let text: String = now.iter().collect();
        let cut = rng.below(now.len() + 1);
        set_row(&mut o, "Character", 9, &[("Style", 2.0)]);
        set_parts(&mut o, vec![chars(&now[..cut].iter().collect::<String>()), TextPart::Cp(9), chars(&now[cut..].iter().collect::<String>())]);
        let w = match real(&o.doc, &o.bytes, &o.index) {
            Ok(w) => w,
            Err(WriteError::Unsupported(_)) => continue,
            Err(e) => panic!("seed {seed}: {inner} to {text:?}: {e}"),
        };
        made += 1;
        let after = part(&w.bytes, "content.xml");
        let told = || format!("seed {seed}: {inner} to {text:?}: {}", text_of(&w));
        let back = open_bytes(w.bytes.clone());
        assert_eq!(chars_of(the_shape(&back.doc)), text, "{}", told());
        for mark in inner.split("text:name=\"").skip(1).map(|m| m.split('"').next().unwrap()) {
            assert_eq!(after.matches(&format!("text:name=\"{mark}\"")).count(), 1, "{mark}: {}", told());
        }
        let links = read_links(&back);
        // (A link that shows nothing stays in a paragraph that keeps its bytes.)
        let was_empty = |address: &String| before.iter().any(|(a, words, _)| a == address && words.is_empty());
        assert!(links.iter().all(|(address, words, _)| !words.is_empty() || was_empty(address)), "{}", told());
        let again = real(&o.doc, &w.bytes, &w.index).unwrap_or_else(|e| panic!("{}: a second save: {e}", told()));
        assert!(!again.edited && again.bytes == w.bytes, "a second save is an edit: {}", told());
        if old.contains(&'\n') || now.contains(&'\n') {
            continue;
        }
        let head = old.iter().zip(&now).take_while(|(a, b)| a == b).count();
        let room = old.len().min(now.len()) - head;
        let tail = old.iter().rev().zip(now.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
        for (address, words, (from, to)) in before.iter().filter(|(_, words, _)| !words.is_empty()) {
            let found: Vec<&String> = links.iter().filter(|(a, ..)| a == address).map(|(_, words, _)| words).collect();
            assert!(found.len() <= 1, "{address}: {}", told());
            if *to <= head || *from >= old.len() - tail {
                assert_eq!(found, vec![words], "{address}: {}", told());
            }
        }
    }
    assert!(made > 1_000, "{made} saves were made");
}
