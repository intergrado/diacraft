//! Words pasted from a word processor or a web page keep their format: rich text and HTML composed here, pasted as a text box, and the
//! runs and paragraphs of it read back as the ribbon and the Text dialog read them. No test reads a real clipboard.

use diacraft_engine::draw::text_view;
use diacraft_engine::external::Kind;
use diacraft_engine::formatting::copy_offers;
use diacraft_engine::{ClipboardOffer, Received, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::io::clipboard::external_command::read_of;
use crate::{blank_session, run};

/// A session with `bytes` of `kind` pasted on its page, and the shape made.
fn pasted(kind: Kind, bytes: &[u8]) -> (Session, u32) {
    let mut s = blank_session();
    let content = read_of(kind, bytes);
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
    let answer = run(&mut s, "edit.paste_external", json!({}));
    let id = u32::try_from(answer["ids"][0].as_u64().expect("one shape")).unwrap();
    (s, id)
}

fn words(s: &Session, id: u32) -> String {
    text_view(doc(s), 1, id).unwrap().chars
}

/// What the ribbon shows of the characters `start..end`.
fn look(s: &mut Session, id: u32, start: usize, end: usize) -> Value {
    run(s, "shape.formatting", json!({"ids": [id], "start": start, "end": end}))["shapes"][0].clone()
}

/// What the Text dialog shows of the paragraph of the character `at`.
fn settings(s: &mut Session, id: u32, at: usize) -> Value {
    run(s, "text.settings", json!({"ids": [id], "start": at}))["shapes"][0].clone()
}

/// The characters `start..end` of `rtf` have each of the properties of `want`.
fn assert_look(s: &mut Session, id: u32, range: (usize, usize), want: Value) {
    let seen = look(s, id, range.0, range.1);
    for (name, value) in want.as_object().unwrap() {
        assert_eq!(&seen[name], value, "{range:?} {name}: {seen}");
    }
}

// ---- rich text ----------------------------------------------------------------------------------------------------------------------------------

#[test]
fn rich_text_keeps_the_face_size_color_and_style_of_each_run() {
    let rtf = br"{\rtf1\ansi\deff0{\fonttbl{\f0\fnil Arial;}{\f1\fnil Courier New;}}{\colortbl;\red255\green0\blue0;}\pard\plain\f0\fs24 plain \b bold\b0  \i italic\i0  {\f1\fs36\cf1 big}}";
    let (mut s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "plain bold italic big");
    assert_look(&mut s, id, (0, 5), json!({"bold": false, "italic": false, "font": "Arial", "size": 12.0}));
    assert_look(&mut s, id, (6, 10), json!({"bold": true, "italic": false}));
    assert_look(&mut s, id, (11, 17), json!({"bold": false, "italic": true}));
    assert_look(&mut s, id, (18, 21), json!({"font": "Courier New", "size": 18.0, "color": "#ff0000"}));
}

#[test]
fn rich_text_keeps_lines_letter_case_and_raised_letters() {
    let rtf = br"{\rtf1 {\strike s}{\striked1 d}{\ul u}{\uldb w}{\caps c}{\scaps m}{\super r}{\sub l}n}";
    let (mut s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "sduwcmrln");
    assert_look(&mut s, id, (0, 1), json!({"strike": true, "double_strike": false, "underline": false}));
    assert_look(&mut s, id, (1, 2), json!({"double_strike": true}));
    assert_look(&mut s, id, (2, 3), json!({"underline": true, "double_underline": false}));
    assert_look(&mut s, id, (3, 4), json!({"double_underline": true}));
    assert_look(&mut s, id, (4, 5), json!({"case": "all_caps"}));
    assert_look(&mut s, id, (5, 6), json!({"case": "small_caps"}));
    assert_look(&mut s, id, (6, 7), json!({"position": "superscript"}));
    assert_look(&mut s, id, (7, 8), json!({"position": "subscript"}));
    assert_look(&mut s, id, (8, 9), json!({"case": "normal", "position": "normal", "strike": false, "underline": false}));
}

#[test]
fn rich_text_keeps_the_alignment_indents_and_spacing_of_each_paragraph() {
    let rtf = br"{\rtf1\pard\qr right\par\pard\qj\li720\ri360\fi-360\sb120\sa240\sl360\slmult1 body\par\pard\sl-360\slmult0 exact\par\pard\rtlpar\qr\ri720 rtl}";
    let (mut s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "right\nbody\nexact\nrtl");
    assert_look(&mut s, id, (0, 5), json!({"align": "right", "direction": "ltr"}));
    assert_look(&mut s, id, (6, 10), json!({"align": "justify"}));
    let body = settings(&mut s, id, 6);
    let number = |name: &str| body[name].as_f64().unwrap_or_else(|| panic!("{name}: {body}"));
    let got = ["ind_left", "ind_right", "ind_first", "space_before", "space_after", "line_spacing"].map(number);
    for (got, want) in got.into_iter().zip([0.5, 0.25, -0.25, 6.0, 12.0, 180.0]) {
        assert!((got - want).abs() < 1e-6, "{body}");
    }
    let exact = settings(&mut s, id, 11);
    assert!((exact["line_height"].as_f64().unwrap() - 18.0).abs() < 1e-6, "{exact}");
    // The end of a right-to-left line is its left, and `\qr` stands at the start, which is its right.
    assert_look(&mut s, id, (17, 20), json!({"direction": "rtl", "align": "left"}));
    assert!((settings(&mut s, id, 17)["ind_left"].as_f64().unwrap() - 0.5).abs() < 1e-6);
}

#[test]
fn a_bullet_of_a_list_comes_as_its_own_character_with_a_tab_and_the_paragraph_has_no_bullet() {
    let rtf = br"{\rtf1\ansi\deff0{\fonttbl{\f0 Calibri;}{\f3\froman\fcharset2 Symbol;}}{\*\listtable{\list\listtemplateid1}}{\listtext\pard\plain\f3\fs22 \'b7\tab}\pard\ls1 first\par{\listtext\pard\plain\f3\fs22 \u-3913?\tab}\pard\ls1 second}";
    let (mut s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "\u{2022}\tfirst\n\u{2022}\tsecond");
    for range in [(0, 2), (8, 10)] {
        let seen = look(&mut s, id, range.0, range.1);
        assert_eq!(seen["bullet"], 0, "{seen}");
        assert_ne!(seen["font"], "Symbol", "the mark is a character of the words' own face: {seen}");
    }
}

#[test]
fn a_paste_of_rich_text_is_one_step() {
    let (mut s, id) = pasted(Kind::Rtf, br"{\rtf1 {\b bold} and {\i italic}}");
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Paste"));
    assert_eq!(s.history().unwrap().undo_len(), 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(text_view(doc(&s), 1, id).is_none(), "one undo takes the whole paste away");
}

// ---- HTML ---------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn html_keeps_the_face_size_color_style_lines_and_raised_letters_of_each_run() {
    let html = "<p style=\"text-align:right;margin:0\"><b>B</b> <span style=\"font-size:18pt;color:#00ff00;font-family:'Courier New'\">x</span> \
                <i>i</i> <u>u</u> <s>s</s> <sup>2</sup><sub>3</sub></p>";
    let (mut s, id) = pasted(Kind::Html, html.as_bytes());
    assert_eq!(words(&s, id), "B x i u s 23");
    assert_look(&mut s, id, (0, 1), json!({"bold": true, "align": "right"}));
    assert_look(&mut s, id, (2, 3), json!({"size": 18.0, "color": "#00ff00", "font": "Courier New", "bold": false}));
    assert_look(&mut s, id, (4, 5), json!({"italic": true}));
    assert_look(&mut s, id, (6, 7), json!({"underline": true}));
    assert_look(&mut s, id, (8, 9), json!({"strike": true}));
    assert_look(&mut s, id, (10, 11), json!({"position": "superscript"}));
    assert_look(&mut s, id, (11, 12), json!({"position": "subscript"}));
}

#[test]
fn html_keeps_letter_case_double_lines_and_reading_direction() {
    let html = "<p dir=\"rtl\" style=\"margin:0\"><span style=\"text-transform:uppercase\">up</span><span style=\"font-variant:small-caps\">sc</span>\
                <span style=\"text-decoration:underline double\">du</span><span style=\"text-decoration:line-through double\">dt</span></p>";
    let (mut s, id) = pasted(Kind::Html, html.as_bytes());
    assert_eq!(words(&s, id), "upscdudt");
    assert_look(&mut s, id, (0, 2), json!({"case": "all_caps", "direction": "rtl"}));
    assert_look(&mut s, id, (2, 4), json!({"case": "small_caps"}));
    assert_look(&mut s, id, (4, 6), json!({"double_underline": true, "underline": false}));
    assert_look(&mut s, id, (6, 8), json!({"double_strike": true, "strike": false}));
}

#[test]
fn a_list_of_html_comes_as_its_own_character_with_a_tab() {
    for (style, mark) in
        [("", '\u{2022}'), (" style=\"list-style-type:square\"", '\u{25aa}'), (" style=\"list-style-type:'\\2192 \\a0 '\"", '\u{2192}')]
    {
        let html = format!("<ul{style}><li>one</li><li>two</li></ul>");
        let (s, id) = pasted(Kind::Html, html.as_bytes());
        assert_eq!(words(&s, id), format!("{mark}\tone\n{mark}\ttwo"), "{style}");
    }
}

/// A paragraph that holds the words of a list item keeps its alignment, as a web editor writes it.
#[test]
fn a_paragraph_in_a_list_item_is_centered() {
    let (mut s, id) = pasted(Kind::Html, b"<ul><li><p style=\"text-align:center\">one</p></li></ul>");
    assert_eq!(words(&s, id), "\u{2022}\tone");
    assert_look(&mut s, id, (2, 5), json!({"align": "center"}));
}

/// A paragraph that holds the words of a list item keeps its reading direction, as a web editor writes it.
#[test]
fn a_paragraph_in_a_list_item_reads_from_the_right() {
    let (mut s, id) = pasted(Kind::Html, b"<ul><li><p style=\"text-align:center\" dir=\"rtl\">one</p></li></ul>");
    assert_eq!(words(&s, id), "\u{2022}\tone");
    assert_look(&mut s, id, (2, 5), json!({"direction": "rtl"}));
    assert_look(&mut s, id, (2, 5), json!({"align": "center"}));
}

/// A `list-style-type` on one item holds for that item alone, not for the items after a nested list.
#[test]
fn a_list_item_style_holds_for_that_item_alone() {
    let html = "<ul><li>a</li><li style=\"list-style-type:none\"><ul><li>b</li></ul></li><li>c</li></ul>";
    let (s, id) = pasted(Kind::Html, html.as_bytes());
    assert_eq!(words(&s, id), "\u{2022}\ta\n\u{2022}\tb\n\u{2022}\tc");
}

#[test]
fn html_spacing_is_what_the_markup_says_and_no_default_of_a_browser() {
    let html = "<p>first</p><p style=\"margin:6pt 0 12pt 36pt;line-height:1.5\">second</p>";
    let (mut s, id) = pasted(Kind::Html, html.as_bytes());
    assert_eq!(words(&s, id), "first\nsecond");
    let first = settings(&mut s, id, 0);
    for name in ["space_before", "space_after", "ind_left"] {
        assert!(first[name].as_f64().unwrap().abs() < 1e-6, "{name}: {first}");
    }
    let second = settings(&mut s, id, 6);
    let number = |name: &str| second[name].as_f64().unwrap();
    assert!((number("space_before") - 6.0).abs() < 1e-6 && (number("space_after") - 12.0).abs() < 1e-6, "{second}");
    assert!((number("ind_left") - 0.5).abs() < 1e-6 && (number("line_spacing") - 150.0).abs() < 1e-6, "{second}");
}

// ---- our own copy, pasted back --------------------------------------------------------------------------------------------------------------------

/// A label with runs and paragraphs of every kind that a copy keeps, copied, and each of its forms pasted back.
#[test]
fn our_own_copy_of_a_label_pastes_back_with_its_format() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Bold red\nsecond line"}));
    let format = |s: &mut Session, start: usize, end: usize, props: Value| {
        let mut params = props;
        params["ids"] = json!([id]);
        params["start"] = json!(start);
        params["end"] = json!(end);
        run(s, "text.format", params);
    };
    format(&mut s, 0, 4, json!({"bold": true, "italic": true, "font": "Arial", "size": 14}));
    format(&mut s, 5, 8, json!({"color": "#CC0000", "underline": true, "strike": true, "case": "all_caps"}));
    format(&mut s, 9, 20, json!({"align": "right", "ind_left": 0.5, "space_before": 6, "position": "superscript"}));
    let made = copy_offers(doc(&s), 1, id, None, 0, 20).unwrap_or_else(|p| panic!("{}", p.message));
    for (kind, bytes) in [(Kind::Rtf, made.rtf.unwrap()), (Kind::Html, made.html.unwrap())] {
        let (mut back, new) = pasted(kind, bytes.as_bytes());
        assert_eq!(words(&back, new), "Bold red\nsecond line", "{kind:?}");
        assert_look(&mut back, new, (0, 4), json!({"bold": true, "italic": true, "font": "Arial", "size": 14.0}));
        assert_look(&mut back, new, (5, 8), json!({"color": "#cc0000", "underline": true, "strike": true, "case": "all_caps"}));
        assert_look(&mut back, new, (9, 20), json!({"align": "right", "position": "superscript", "bold": false}));
        let second = settings(&mut back, new, 9);
        assert!((second["ind_left"].as_f64().unwrap() - 0.5).abs() < 1e-6, "{kind:?} {second}");
        assert!((second["space_before"].as_f64().unwrap() - 6.0).abs() < 1e-6, "{kind:?} {second}");
    }
}

// ---- the vectors of the rule --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_word_processors_words_with_a_tab_keep_their_tab_stop_color_and_size() {
    let rtf = br"{\rtf1\ansi{\fonttbl{\f0 Arial;}}{\colortbl;\red200\green30\blue30;}\pard\tx1440\f0\fs24 Plain {\b bold} {\cf1 red} {\fs48 big}\tab end\par}";
    let (mut s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "Plain bold red big\tend");
    assert_look(&mut s, id, (0, 5), json!({"font": "Arial", "size": 12.0, "bold": false}));
    assert_look(&mut s, id, (6, 10), json!({"bold": true}));
    assert_look(&mut s, id, (11, 14), json!({"color": "#c81e1e"}));
    assert_look(&mut s, id, (15, 18), json!({"size": 24.0}));
    let tabs = settings(&mut s, id, 0)["tabs"].clone();
    assert_eq!(tabs.as_array().map(Vec::len), Some(1), "{tabs}");
    assert!((tabs[0]["position"].as_f64().unwrap() - 1.0).abs() < 1e-6, "{tabs}");
}

#[test]
fn a_list_of_a_word_processor_is_two_paragraphs_with_a_dot_a_tab_and_no_bullet() {
    let rtf = br"{\rtf1\ansi{\fonttbl{\f0 Arial;}{\f1\fcharset2 Symbol;}}\pard\fi-360\li720{\listtext\f1\'b7\tab}\f0 First\par\pard\fi-360\li720{\listtext\f1\'b7\tab}\f0 Second\par}";
    let (mut s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "\u{2022}\tFirst\n\u{2022}\tSecond");
    for at in [0, 8] {
        let paragraph = settings(&mut s, id, at);
        assert_eq!(paragraph["bullet"], 0, "{paragraph}");
        assert!((paragraph["ind_left"].as_f64().unwrap() - 0.5).abs() < 1e-6, "{paragraph}");
        assert!((paragraph["ind_first"].as_f64().unwrap() + 0.25).abs() < 1e-6, "{paragraph}");
    }
    let (s, id) = pasted(Kind::Html, b"<ul><li>First</li><li>Second</li></ul>");
    assert_eq!(words(&s, id), "\u{2022}\tFirst\n\u{2022}\tSecond", "HTML gives the same characters");
}

/// A label of ours with two bulleted paragraphs is read back as the two bullets it had, with no dot among the characters.
#[test]
fn our_own_list_is_read_back_as_bullets() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "First\nSecond"}));
    run(&mut s, "text.format", json!({"ids": [id], "start": 0, "end": 12, "bullet": 1}));
    let made = copy_offers(doc(&s), 1, id, None, 0, 12).unwrap_or_else(|p| panic!("{}", p.message));
    for (kind, bytes) in [(Kind::Rtf, made.rtf.clone().unwrap()), (Kind::Html, made.html.clone().unwrap())] {
        let (mut back, new) = pasted(kind, bytes.as_bytes());
        assert_eq!(words(&back, new), "First\nSecond", "{kind:?}");
        for at in [0, 6] {
            let paragraph = settings(&mut back, new, at);
            assert_eq!(paragraph["bullet"], 1, "{kind:?} {paragraph}");
            assert!((paragraph["ind_left"].as_f64().unwrap() - 0.25).abs() < 1e-6, "{kind:?} {paragraph}");
            assert!((paragraph["ind_first"].as_f64().unwrap() + 0.25).abs() < 1e-6, "{kind:?} {paragraph}");
        }
    }
}

/// A tab and two spaces together in a bulleted paragraph of ours are read back as they were, and a list of a web page has one space there, as a browser shows it.
#[test]
fn our_own_list_keeps_its_tabs_and_spaces() {
    const TEXT: &str = "alpha\tone  two\nbeta\tthree";
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": TEXT}));
    let end = TEXT.chars().count();
    run(&mut s, "text.format", json!({"ids": [id], "start": 0, "end": end, "bullet": 1}));
    let made = copy_offers(doc(&s), 1, id, None, 0, end).unwrap_or_else(|p| panic!("{}", p.message));
    for (kind, bytes) in [(Kind::Rtf, made.rtf.clone().unwrap()), (Kind::Html, made.html.clone().unwrap())] {
        let (mut back, new) = pasted(kind, bytes.as_bytes());
        assert_eq!(words(&back, new), TEXT, "{kind:?}");
        assert_eq!(settings(&mut back, new, 0)["bullet"], 1, "{kind:?}");
    }
    let (s, id) = pasted(Kind::Html, b"<ul><li>one  two</li></ul>");
    assert_eq!(words(&s, id), "\u{2022}\tone two");
}

#[test]
fn a_person_s_own_sign_is_read_back_with_the_bullet() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "one"}));
    run(&mut s, "text.format", json!({"ids": [id], "start": 0, "end": 3, "bullet": 1, "bullet_chars": "\u{2192}"}));
    let made = copy_offers(doc(&s), 1, id, None, 0, 3).unwrap_or_else(|p| panic!("{}", p.message));
    for (kind, bytes) in [(Kind::Rtf, made.rtf.clone().unwrap()), (Kind::Html, made.html.clone().unwrap())] {
        let (mut back, new) = pasted(kind, bytes.as_bytes());
        assert_eq!(words(&back, new), "one", "{kind:?}");
        let paragraph = settings(&mut back, new, 0);
        assert_eq!(paragraph["bullet_chars"], "\u{2192}", "{kind:?} {paragraph}");
    }
}

// ---- what is not kept ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn hidden_words_and_a_picture_among_words_are_left_out_and_said() {
    let rtf = br"{\rtf1 shown {\v hidden}{\pict 0123}{\field{\*\fldinst{HYPERLINK http://x.test/}}{\fldrslt link}}}";
    let content = read_of(Kind::Rtf, rtf);
    assert_eq!(content.notes, ["a picture or an address in the text was left out"]);
    let (s, id) = pasted(Kind::Rtf, rtf);
    assert_eq!(words(&s, id), "shown link");
}

#[test]
fn set_text_takes_paragraph_formats_beside_its_letter_formats_in_one_step() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(
        &mut s,
        "shape.set_text",
        json!({"id": id, "text": "one\ntwo", "formats": [{"start": 0, "end": 3, "bold": true}],
               "paragraph_formats": [{"start": 4, "end": 7, "align": "right", "bullet": 1}]}),
    );
    assert_look(&mut s, id, (0, 3), json!({"bold": true, "align": "center", "bullet": 0}));
    assert_look(&mut s, id, (4, 7), json!({"bold": false, "align": "right", "bullet": 1}));
    assert_eq!(s.history().unwrap().undo_len(), 2, "the drop, and the text with its formats");
}

// ---- a picture among the words ------------------------------------------------------------------------------------------------------------------

/// The words that a paste of each markup of `kind` puts on the page are those beside it.
fn assert_words(kind: Kind, cases: &[(&str, &str)]) {
    for (markup, want) in cases {
        let (s, id) = pasted(kind, markup.as_bytes());
        assert_eq!(words(&s, id), *want, "{markup}");
    }
}

#[test]
fn one_blank_stands_where_a_picture_among_words_of_rich_text_was() {
    assert_words(
        Kind::Rtf,
        &[
            (r"{\rtf1 one{\pict 0123}two}", "one two"),
            (r"{\rtf1 one{\object\objemb{\*\objdata 0123}{\result x}}two}", "one two"),
            // A word processor writes a picture twice, for newer readers and for older ones, or for the newer ones alone.
            (r"{\rtf1 one{\*\shppict{\pict 0123}}{\nonshppict{\pict 0123}}two}", "one two"),
            (r"{\rtf1 one{\*\shppict{\pict 0123}}two}", "one two"),
            (r"{\rtf1 one{\pict 01}{\pict 23}two}", "one two"),
            (r"{\rtf1 {\b one}{\pict 01}{\i two}{\pict 23}three}", "one two three"),
        ],
    );
}

#[test]
fn one_blank_stands_where_a_picture_among_words_of_html_was() {
    assert_words(
        Kind::Html,
        &[
            ("<p>one<img src=\"x.png\">two</p>", "one two"),
            ("<p>one<svg><rect/></svg>two</p>", "one two"),
            ("<p>one<object data=\"x\"></object>two</p>", "one two"),
            ("<p>one<img src=\"x.png\"><img src=\"y.png\">two</p>", "one two"),
            ("<p>one<b><img src=\"x.png\"></b>two</p>", "one two"),
            ("<p><b>one</b><img src=\"x.png\"><b>two</b><img src=\"y.png\"><b>three</b></p>", "one two three"),
        ],
    );
}

#[test]
fn a_picture_adds_no_blank_beside_a_blank_or_a_line_end_or_at_an_end_of_the_text() {
    assert_words(
        Kind::Rtf,
        &[
            (r"{\rtf1 one {\pict 01}two}", "one two"),
            (r"{\rtf1 one{\pict 01} two}", "one two"),
            (r"{\rtf1 one{\pict 01}\~two}", "one\u{a0}two"),
            (r"{\rtf1 one{\pict 01}\tab two}", "one\ttwo"),
            (r"{\rtf1 one{\pict 01}\par two}", "one\ntwo"),
            (r"{\rtf1 one\par{\pict 01}two}", "one\ntwo"),
            (r"{\rtf1 {\pict 01}two}", "two"),
            (r"{\rtf1 one{\pict 01}}", "one"),
            // A picture hidden with its words draws nothing, and an address that is left out is no picture.
            (r"{\rtf1 one{\v{\pict 01}}two}", "onetwo"),
            (r"{\rtf1 one{\field{\*\fldinst{HYPERLINK http://x.test/}}{\fldrslt two}}}", "onetwo"),
        ],
    );
    assert_words(
        Kind::Html,
        &[
            ("<p>one <img src=\"x.png\">two</p>", "one two"),
            ("<p>one<img src=\"x.png\"> two</p>", "one two"),
            ("<p>one&nbsp;<img src=\"x.png\">two</p>", "one\u{a0}two"),
            ("<p>one<img src=\"x.png\"><br>two</p>", "one\ntwo"),
            ("<p>one<br><img src=\"x.png\">two</p>", "one\ntwo"),
            ("<p>one<img src=\"x.png\"></p><p>two</p>", "one\ntwo"),
            ("<p>one</p><p><img src=\"x.png\">two</p>", "one\ntwo"),
            ("<pre>one <img src=\"x.png\"> two</pre>", "one  two"),
            ("<p><img src=\"x.png\">two</p>", "two"),
            ("<p>one<img src=\"x.png\"></p>", "one"),
        ],
    );
}
