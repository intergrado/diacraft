//! What a copy of label text keeps of a paragraph's bullet, indents, spacing and tab stops, and of a run's line through it, letter case and place against
//! the baseline, as words of Rich Text Format and of HTML (in `docs/commands/clipboard.md`).

use diacraft_engine::Session;
use diacraft_engine::formatting::TextOffers;
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::draw::text::text_copy::{format, offers, shape_with};
use crate::run;

/// The style of every span of [`plain_shape`]'s text before what a test adds.
const SPAN: &str = "font-family:'Arial';font-size:10pt;color:#000000";

/// The control words of every run of [`plain_shape`]'s text before what a test adds.
const RUN: &str = r"{\f0\fs20\cf1";

/// The offers of the whole text of shape `id`.
fn whole(s: &Session, id: u32) -> TextOffers {
    let characters = diacraft_engine::draw::text_view(doc(s), 1, id).unwrap().chars.chars().count();
    offers(s, id, 0, characters)
}

/// `text` in a rectangle, all of it in Arial 10 point black.
fn plain_shape(text: &str) -> (Session, u32) {
    let (mut s, id) = shape_with(text);
    format(&mut s, id, 0, text.chars().count(), json!({"font": "Arial", "size": 10, "color": "#000000"}));
    (s, id)
}

fn rtf(made: &TextOffers) -> String {
    made.rtf.clone().expect("rich text")
}

fn html(made: &TextOffers) -> String {
    made.html.clone().expect("HTML")
}

// ---- bullets and lists --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_bulleted_paragraph_is_a_list_item_in_both_forms() {
    let (mut s, id) = plain_shape("one\ntwo");
    format(&mut s, id, 0, 7, json!({"bullet": 1}));
    let made = whole(&s, id);
    let rtf = rtf(&made);
    assert!(
        rtf.contains(r"{\*\listtable{\list\listtemplateid1\listsimple1{\listlevel\levelnfc23\levelnfcn23\leveljc0\leveljcn0\levelfollow0\levelstartat1{\leveltext\'01\u8226?;}{\levelnumbers;}\f0\fs20\cf1\fi-360\li360}{\listname ;}\listid1}}{\*\listoverridetable{\listoverride\listid1\listoverridecount0\ls1}}"),
        "{rtf}"
    );
    let item = |words: &str| format!(r"{{\listtext\pard\plain\f0\fs20\cf1 \u8226?\tab}}\pard\plain\qc\li360\fi-360\ls1\ilvl0{RUN} {words}}}");
    assert!(rtf.contains(&item("one")) && rtf.contains(&format!(r"\par{}", item("two"))), "{rtf}");
    let li = |words: &str| {
        format!("<li data-diacraft-first=\"-18\" style=\"margin:0 0 0 18pt;text-align:center;{SPAN}\"><span style=\"{SPAN}\">{words}</span></li>")
    };
    assert_eq!(
        html(&made),
        format!("<ul data-diacraft-list=\"1\" style=\"margin:0;padding-left:0;list-style-type:disc\">{}{}</ul>", li("one"), li("two"))
    );
}

#[test]
fn the_marks_of_the_table_are_the_marks_of_the_other_program() {
    for (bullet, kind, code) in [
        (2, "circle", r"o"),
        (3, "square", r"\u9642?"),
        (4, r"'\25a1 \a0 '", r"\u9633?"),
        (5, r"'\2756 \a0 '", r"\u10070?"),
        (6, r"'\27a2 \a0 '", r"\u10146?"),
        (7, r"'\2713 \a0 '", r"\u10003?"),
    ] {
        let (mut s, id) = plain_shape("one");
        format(&mut s, id, 0, 3, json!({"bullet": bullet}));
        let made = whole(&s, id);
        let ul = format!("<ul data-diacraft-list=\"{bullet}\" style=\"margin:0;padding-left:0;list-style-type:{kind}\">");
        assert!(html(&made).starts_with(&ul), "{bullet}: {}", html(&made));
        let rtf = rtf(&made);
        assert!(rtf.contains(&format!(r"\leveltext\'01{code};}}")), "{bullet}: {rtf}");
        assert!(rtf.contains(&format!(r" {code}\tab}}")), "{bullet}: {rtf}");
    }
}

#[test]
fn a_bullet_of_the_persons_own_sign_is_kept() {
    let (mut s, id) = plain_shape("one");
    format(&mut s, id, 0, 3, json!({"bullet": 1, "bullet_chars": "\u{2192}"}));
    let made = whole(&s, id);
    let ul = r#"<ul data-diacraft-list="1" data-diacraft-sign="&#8594;" style="margin:0;padding-left:0;list-style-type:'\2192 \a0 '">"#;
    assert!(html(&made).starts_with(ul), "{}", html(&made));
    assert!(rtf(&made).contains(r"{\leveltext\'01\u8594?;}"), "{}", rtf(&made));
    assert!(rtf(&made).contains(r" \u8594?\tab}"), "{}", rtf(&made));
}

#[test]
fn a_hostile_sign_cannot_leave_its_quotation_marks_or_its_group() {
    let (mut s, id) = plain_shape("one");
    format(&mut s, id, 0, 3, json!({"bullet": 1, "bullet_chars": "<\"';}"}));
    let made = whole(&s, id);
    let ul = r#"<ul data-diacraft-list="1" data-diacraft-sign="&#60;&#34;&#39;&#59;&#125;" style="margin:0;padding-left:0;list-style-type:'\3c \22 \27 \3b \7d \a0 '">"#;
    assert!(html(&made).starts_with(ul), "{}", html(&made));
    assert!(rtf(&made).contains(r#"{\leveltext\'05<"';\};}"#), "{}", rtf(&made));
}

#[test]
fn a_bullet_takes_the_size_its_row_gives_and_the_words_keep_theirs() {
    let (mut s, id) = plain_shape("one");
    format(&mut s, id, 0, 3, json!({"bullet": 1, "bullet_points": 20}));
    let made = whole(&s, id);
    let span = format!("<span style=\"{SPAN}\">one</span>");
    assert!(
        html(&made)
            .contains(&format!("<li data-diacraft-first=\"-18\" style=\"margin:0 0 0 18pt;text-align:center;font-family:'Arial';font-size:20pt;color:#000000\">{span}</li>")),
        "{}",
        html(&made)
    );
    let rtf = rtf(&made);
    assert!(rtf.contains(r"{\levelnumbers;}\f0\fs40\cf1"), "{rtf}");
    assert!(rtf.contains(r"{\listtext\pard\plain\f0\fs40\cf1 \u8226?\tab}"), "{rtf}");
    assert!(rtf.contains(&format!(r"{RUN} one}}")), "{rtf}");
}

/// The size of a bullet is written on its list, which a paste reads: a bullet of another size is in a list of its own.
#[test]
fn a_bullet_of_another_size_begins_a_list() {
    let (mut s, id) = plain_shape("a\nb\nc");
    format(&mut s, id, 0, 5, json!({"bullet": 1}));
    format(&mut s, id, 2, 3, json!({"bullet_size": 200}));
    let made = whole(&s, id);
    let html = html(&made);
    assert_eq!(html.matches("<ul ").count(), 3, "{html}");
    assert_eq!(html.matches("data-diacraft-size=\"percent:200\"").count(), 1, "{html}");
}

#[test]
fn a_list_ends_at_a_plain_paragraph_and_begins_again() {
    let (mut s, id) = plain_shape("a\nb\nplain\nc");
    format(&mut s, id, 0, 3, json!({"bullet": 1}));
    format(&mut s, id, 10, 11, json!({"bullet": 1}));
    let made = whole(&s, id);
    let html = html(&made);
    assert_eq!(html.matches("<ul ").count(), 2, "{html}");
    assert_eq!(html.matches("</ul>").count(), 2, "{html}");
    assert_eq!(html.matches("<li ").count(), 3, "{html}");
    let plain = html.find("plain</span></p>").expect("a paragraph between the lists");
    assert!(html.find("</ul>").unwrap() < plain && plain < html.rfind("<ul ").unwrap(), "{html}");
    let rtf = rtf(&made);
    assert_eq!(rtf.matches(r"\ls1\ilvl0").count(), 3, "{rtf}");
    assert_eq!(rtf.matches(r"{\list\listtemplateid").count(), 1, "one list for the same mark: {rtf}");
    assert!(rtf.contains(&format!(r"\par\pard\plain\qc{RUN} plain}}")), "no list on the plain paragraph: {rtf}");
}

#[test]
fn an_empty_bulleted_paragraph_is_an_item() {
    let (mut s, id) = plain_shape("a\n\nb");
    format(&mut s, id, 0, 4, json!({"bullet": 1}));
    let made = whole(&s, id);
    assert_eq!(html(&made).matches("<li ").count(), 3, "{}", html(&made));
    assert!(html(&made).contains("\"><br></li>"), "{}", html(&made));
    assert_eq!(rtf(&made).matches(r"\ls1\ilvl0").count(), 3, "{}", rtf(&made));
}

// ---- indents, spacing, tab stops ------------------------------------------------------------------------------------------------------------

#[test]
fn the_indents_of_a_paragraph_are_written() {
    let (mut s, id) = plain_shape("one");
    format(&mut s, id, 0, 3, json!({"ind_left": 0.5, "ind_right": 0.25, "ind_first": -0.25}));
    let made = whole(&s, id);
    assert!(rtf(&made).contains(&format!(r"\pard\plain\qc\li720\ri360\fi-360{RUN} one}}")), "{}", rtf(&made));
    assert!(html(&made).starts_with(r#"<p style="margin:0 18pt 0 36pt;text-align:center;text-indent:-18pt">"#), "{}", html(&made));
}

#[test]
fn the_space_around_and_between_the_lines_is_written() {
    let (mut s, id) = plain_shape("one\ntwo");
    format(&mut s, id, 0, 7, json!({"space_before": 6, "space_after": 12, "line_spacing": 150}));
    let made = whole(&s, id);
    assert!(rtf(&made).contains(&format!(r"\pard\plain\qc\sb120\sa240\sl300\slmult1{RUN} one}}")), "{}", rtf(&made));
    assert!(html(&made).starts_with(r#"<p style="margin:6pt 0 12pt 0;text-align:center;line-height:1.5">"#), "{}", html(&made));
    assert_eq!(html(&made).matches("line-height:1.5").count(), 2, "both paragraphs");

    format(&mut s, id, 0, 7, json!({"line_height": 18}));
    let made = whole(&s, id);
    assert!(rtf(&made).contains(r"\sl-360\slmult0"), "an exact height: {}", rtf(&made));
    assert!(html(&made).contains("line-height:18pt"), "{}", html(&made));
}

#[test]
fn the_tab_stops_and_the_default_distance_are_written() {
    let (mut s, id) = plain_shape("a\tb");
    run(
        &mut s,
        "text.format",
        json!({"ids": [id], "default_tab": 0.25, "tabs": [
            {"position": 1, "alignment": "left"}, {"position": 2, "alignment": "center"},
            {"position": 3, "alignment": "right"}, {"position": 4, "alignment": "decimal"}]}),
    );
    let made = whole(&s, id);
    let rtf = rtf(&made);
    assert!(rtf.contains(r"\deftab360"), "{rtf}");
    assert!(rtf.contains(r"\pard\plain\qc\tx1440\tqc\tx2880\tqr\tx4320\tqdec\tx5760{"), "{rtf}");
    assert!(
        html(&made).starts_with(
            r#"<pre style="margin:0;text-align:center;tab-stops:72pt center 144pt right 216pt decimal 288pt;tab-size:18pt;white-space:pre-wrap">"#
        ),
        "{}",
        html(&made)
    );
}

#[test]
fn a_right_to_left_paragraph_has_its_indents_mirrored() {
    let (mut s, id) = plain_shape("one");
    format(&mut s, id, 0, 3, json!({"direction": "rtl", "ind_left": 0.5, "ind_right": 0.25, "ind_first": 0.25}));
    let made = whole(&s, id);
    assert!(rtf(&made).contains(r"\pard\plain\rtlpar\qc\li360\ri720\fi360\lin720\rin360{"), "{}", rtf(&made));
    assert!(html(&made).starts_with(r#"<p dir="rtl" style="margin:0 36pt 0 18pt;text-align:center;text-indent:18pt">"#), "{}", html(&made));
}

#[test]
fn a_right_to_left_list_says_so() {
    let (mut s, id) = plain_shape("one");
    format(&mut s, id, 0, 3, json!({"direction": "rtl", "bullet": 1}));
    let made = whole(&s, id);
    assert!(
        html(&made).starts_with(r#"<ul dir="rtl" data-diacraft-list="1" style="margin:0;padding-right:0;list-style-type:disc"><li dir="rtl" data-diacraft-first="-18" style="margin:0 18pt 0 0;"#),
        "{}",
        html(&made)
    );
    assert!(rtf(&made).contains(r"\pard\plain\rtlpar\qc\ri360\fi-360\lin360\ls1\ilvl0{"), "{}", rtf(&made));
}

// ---- lines through, case, position --------------------------------------------------------------------------------------------------------

#[test]
fn a_line_through_single_or_double_is_written_with_its_underline() {
    let (mut s, id) = plain_shape("abcdefgh");
    format(&mut s, id, 0, 2, json!({"strike": true}));
    format(&mut s, id, 2, 4, json!({"double_strike": true}));
    format(&mut s, id, 4, 6, json!({"strike": true, "underline": true}));
    format(&mut s, id, 6, 8, json!({"strike": true, "double_underline": true}));
    let made = whole(&s, id);
    let rtf = rtf(&made);
    for piece in [r"\strike ab}", r"\striked1 cd}", r"\ul\strike ef}", r"\uldb\strike gh}"] {
        assert!(rtf.contains(piece), "{piece} in {rtf}");
    }
    let html = html(&made);
    for piece in [
        ";text-decoration:line-through\">ab</span>",
        ";text-decoration:line-through double;text-line-through:double\">cd</span>",
        ";text-decoration:underline line-through\">ef</span>",
        ";text-decoration:underline double\"><span style=\"text-decoration:line-through\">gh</span></span>",
    ] {
        assert!(html.contains(piece), "{piece} in {html}");
    }
}

#[test]
fn the_letter_case_is_a_word_of_each_form() {
    let (mut s, id) = plain_shape("Hello world");
    format(&mut s, id, 0, 5, json!({"case": "all_caps"}));
    format(&mut s, id, 6, 11, json!({"case": "small_caps"}));
    let made = whole(&s, id);
    let rtf = rtf(&made);
    assert!(rtf.contains(r"\caps Hello}") && rtf.contains(r"\scaps world}"), "{rtf}");
    let html = html(&made);
    assert!(html.contains(";text-transform:uppercase\">Hello</span>"), "{html}");
    assert!(html.contains(";font-variant:small-caps\">world</span>"), "{html}");
}

#[test]
fn initial_capitals_are_written_in_the_letters_of_rich_text_and_as_a_style_in_html() {
    let (mut s, id) = plain_shape("hello world's");
    format(&mut s, id, 0, 13, json!({"case": "initial_caps"}));
    // A word that runs across two runs is one word.
    format(&mut s, id, 0, 2, json!({"bold": true}));
    let made = whole(&s, id);
    let rtf = rtf(&made);
    assert!(rtf.contains(r"\b He}") && rtf.contains(r" llo World's}"), "{rtf}");
    let html = html(&made);
    assert!(html.contains("text-transform:capitalize\">he</span>") && html.contains("text-transform:capitalize\">llo world&#39;s</span>"), "{html}");
    assert_eq!(made.text, "hello world's", "the plain text holds the stored letters");
}

#[test]
fn raised_and_lowered_letters_are_marked() {
    let (mut s, id) = plain_shape("x2a1");
    format(&mut s, id, 1, 2, json!({"position": "superscript"}));
    format(&mut s, id, 3, 4, json!({"position": "subscript"}));
    let made = whole(&s, id);
    let rtf = rtf(&made);
    assert!(rtf.contains(r"\super 2}") && rtf.contains(r"\sub 1}"), "{rtf}");
    let html = html(&made);
    assert!(html.contains("\"><sup>2</sup></span>") && html.contains("\"><sub>1</sub></span>"), "{html}");
}

// ---- all of them ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_text_with_all_of_it_holds_each_word_in_both_forms() {
    let (mut s, id) = plain_shape("one\ttwo\nthree\nfour");
    format(&mut s, id, 0, 7, json!({"bold": true, "italic": true, "underline": true, "strike": true, "case": "all_caps", "position": "superscript"}));
    format(&mut s, id, 0, 13, json!({"bullet": 4, "space_before": 6, "space_after": 6, "line_spacing": 150}));
    format(&mut s, id, 14, 18, json!({"direction": "rtl", "ind_left": 0.5}));
    run(&mut s, "text.format", json!({"ids": [id], "tabs": [{"position": 2}]}));
    let made = whole(&s, id);
    let rtf = rtf(&made);
    for word in [r"\ls1\ilvl0", r"\b\i\ul\strike\caps\super", r"\sb120\sa120\sl300\slmult1", r"\tx2880", r"\rtlpar", r"\ri720"] {
        assert!(rtf.contains(word), "{word} in {rtf}");
    }
    let html = html(&made);
    for piece in [
        r"list-style-type:'\25a1 \a0 '",
        "font-weight:bold",
        "font-style:italic",
        "text-decoration:underline line-through",
        "text-transform:uppercase",
        "<sup>",
        "line-height:1.5",
        "tab-stops:144pt",
        "dir=\"rtl\"",
        "margin:6pt 0 6pt 18pt",
    ] {
        assert!(html.contains(piece), "{piece} in {html}");
    }
}

#[test]
fn a_field_in_a_bulleted_paragraph_is_in_its_item() {
    let (mut s, id) = shape_with("ab cd");
    run(&mut s, "text.insert_field", json!({"id": id, "category": "page", "field": "page_number", "at": 3}));
    format(&mut s, id, 0, 5, json!({"bullet": 1}));
    let made = offers(&s, id, 0, 5);
    assert_eq!(made.text, "ab 1cd");
    assert!(html(&made).contains("ab 1cd</span></li></ul>"), "{}", html(&made));
    assert!(rtf(&made).contains("ab 1cd}"), "{}", rtf(&made));
}
