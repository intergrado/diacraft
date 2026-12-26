use std::sync::Arc;

use super::{Align, Form, Label, Names, read, read_name, read_record};
use crate::graph::Value;
use crate::limits::MAX_LABEL_CHARS;
use Align::{Centre, Left, Right};

const NODE: Names<'static> = Names { graph: "G", node: "n1", tail: "", head: "", operator: "" };
const EDGE: Names<'static> = Names { graph: "G", node: "", tail: "n1", head: "n2", operator: "->" };

fn plain(text: &str, names: &Names<'_>) -> Label {
    read(&Value { text: Arc::from(text), html: false }, names)
}

fn record(text: &str) -> Label {
    read_record(&Value { text: Arc::from(text), html: false }, &NODE)
}

fn html(text: &str) -> Label {
    read(&Value { text: Arc::from(text), html: true }, &NODE)
}

fn shown(label: &Label) -> Vec<(Align, &str)> {
    label.paragraphs.iter().map(|paragraph| (paragraph.align, paragraph.text.as_str())).collect()
}

#[test]
fn escapes_stand_for_names_and_end_lines() {
    assert_eq!(shown(&plain(r"\N in \G\lsecond\rthird", &NODE)), [(Left, "n1 in G"), (Right, "second"), (Centre, "third")]);
    assert_eq!(shown(&plain(r"\E: \T to \H", &EDGE)), [(Centre, "n1->n2: n1 to n2")]);
    assert_eq!(shown(&plain(r"a\\b \q end\l", &NODE)), [(Left, r"a\b q end")]);
    assert_eq!(shown(&plain(r"\L", &NODE)), []);
    assert_eq!(shown(&plain(r"\E\T\H", &NODE)), [], "a node has no edge");
    assert_eq!(shown(&plain(r"a\\nb", &NODE)), [(Centre, r"a\nb")], "an escaped backslash ends nothing");
}

/// The name of a node as its label has the line ends of a label and keeps every other character.
#[test]
fn a_name_shown_as_a_label_ends_its_lines_and_keeps_the_rest() {
    assert_eq!(shown(&read_name(r"Read the\nfile\lnow\r")), [(Centre, "Read the"), (Left, "file"), (Right, "now")]);
    assert_eq!(shown(&read_name("one\ntwo")), [(Centre, "one"), (Centre, "two")]);
    assert_eq!(shown(&read_name(r"\N \G \q C:\\new \")), [(Centre, r"\N \G \q C:\\new \")]);
    let named = Names { node: r"a\nb", ..NODE };
    assert_eq!(shown(&plain(r"\N!", &named)), [(Centre, r"a\nb!")], "a name inside a written label keeps its characters");
}

#[test]
fn a_line_end_of_the_file_is_one_and_an_empty_line_stays() {
    assert_eq!(shown(&plain("a\r\nb\rc\nd", &NODE)), [(Centre, "a"), (Centre, "b"), (Centre, "c"), (Centre, "d")]);
    assert_eq!(shown(&plain(r"a\n\nb", &NODE)), [(Centre, "a"), (Centre, ""), (Centre, "b")]);
}

#[test]
fn character_references_are_read_in_every_label() {
    assert_eq!(shown(&plain("&lt;a&gt; &#946;&#x3b2; &amp;amp; &beta; a&b;c & d", &NODE)), [(Centre, "<a> \u{3b2}\u{3b2} &amp; \u{3b2} a&b;c & d")]);
    let named = Names { node: "x&amp;y", ..NODE };
    assert_eq!(shown(&plain(r"\N", &named)), [(Centre, "x&y")], "references are read after the escapes");
    assert_eq!(shown(&plain("a\u{1}b&#2;c&#0;", &NODE)), [(Centre, "abc")], "what a file cannot hold is left out");
    let far = format!("&{};", "a".repeat(100));
    assert_eq!(shown(&plain(&far, &NODE)), [(Centre, far.as_str())]);
}

#[test]
fn each_field_of_a_record_is_a_paragraph() {
    let label = record(r"<f0> left|<f1> mid\ dle|{ a | <p> b }");
    assert_eq!(label.form, Form::Record);
    assert_eq!(shown(&label), [(Centre, "left"), (Centre, "mid dle"), (Centre, "a"), (Centre, "b")]);
    assert_eq!(shown(&record(r"a\|b|c\{d\}|\<e\>|x   y||{}")), [(Centre, "a|b"), (Centre, "c{d}"), (Centre, "<e>"), (Centre, "x y")]);
    assert_eq!(shown(&record("{\n Name |\n  age\\l  born\\l\n}")), [(Centre, "Name"), (Left, "age"), (Left, " born")]);
    assert_eq!(shown(&record(r"\N|two")), [(Centre, "n1"), (Centre, "two")]);
}

#[test]
fn a_label_that_is_no_record_is_its_escaped_text() {
    for text in ["a|{b", "a}b", "a{b}", "{a}b", "a<p", "a>b", "a <p> b"] {
        let label = record(text);
        assert_eq!((shown(&label), label.form), (vec![(Centre, text)], Form::Record), "{text}");
    }
}

#[test]
fn the_ports_that_have_a_compass_points_name_are_kept() {
    assert_eq!(record("<n> up|<f0> x|<sw>").ports, ["n", "sw"]);
    assert_eq!(html(r#"<TABLE PORT="e"><TR><TD port="f">x</TD></TR></TABLE>"#).ports, ["e"]);
}

#[test]
fn an_html_like_label_is_its_text_by_lines_and_cells() {
    let label = html(r#"<B>Bold</B> &amp; <I>it</I><BR ALIGN="LEFT"/>next &#946;"#);
    assert_eq!((shown(&label), label.form), (vec![(Left, "Bold & it"), (Centre, "next \u{3b2}")], Form::Html));
    let table = "<TABLE>\n <TR> <TD>x</TD><TD>y</TD></TR><TR><TD></TD><TD>z<BR/>w</TD></TR></TABLE> ";
    assert_eq!(shown(&html(table)), [(Centre, "x"), (Centre, "y"), (Centre, "z"), (Centre, "w")]);
    assert_eq!(shown(&html("<!-- x > y --><B>go</B>")), [(Centre, "go")]);
    assert_eq!(shown(&html(r#"<TABLE><TR><TD TITLE="a>b">t</TD></TR></TABLE>"#)), [(Centre, "t")]);
    assert_eq!(shown(&html("a\n\tb  c")), [(Centre, "ab  c")], "spaces are kept and line ends are not");
}

#[test]
fn a_cell_gives_its_lines_their_side_and_nested_cells_keep_their_place() {
    let cell = r#"<table><tr><td balign="right">a<br/>b<br align="left"/>c</td></tr></table>"#;
    assert_eq!(shown(&html(cell)), [(Right, "a"), (Left, "b"), (Centre, "c")]);
    let nested = "<table><tr><td>1<table><tr><td>2</td></tr></table>3</td><td>4</td></tr></table>";
    assert_eq!(shown(&html(nested)).iter().map(|(_, text)| *text).collect::<Vec<_>>(), ["1", "2", "3", "4"]);
    assert_eq!(html(r#"<TABLE><TR><TD><IMG SRC="/etc/passwd"/></TD></TR></TABLE>"#).pictures, 1);
}

#[test]
fn a_label_that_is_not_well_formed_is_its_text_without_tags() {
    for (text, left) in [("<B>a</I>b", "ab"), ("<B>a", "a"), ("a</B>b", "ab"), ("x<BR>y", "xy"), ("<a b=c>d</a>", "d"), ("a < b", "a "), ("<>x", "x")]
    {
        let label = html(text);
        assert_eq!((shown(&label), label.form), (vec![(Centre, left)], Form::Html), "{text}");
    }
    let deep = |levels: usize| format!("{}x<BR/>y{}", "<B>".repeat(levels), "</B>".repeat(levels));
    assert_eq!(shown(&html(&deep(255))).len(), 2);
    assert_eq!(shown(&html(&deep(100_000))), [(Centre, "xy")]);
}

/// The comment that nothing closes is looked for once, however many there are.
#[test]
fn comments_that_nothing_closes_cost_no_more_than_the_label_is_long() {
    for unit in ["<!--", "<!--x", "<!-- >", "<", "<a <!--", "<b \"", "<!-->", "&"] {
        for repeats in [1_000, 100_000] {
            let text = unit.repeat(repeats);
            let looked = html(&text).looked;
            assert!(looked <= text.len() * 3, "{unit:?} x {repeats}: looked at {looked} bytes of {}", text.len());
        }
    }
}

#[test]
fn a_label_is_cut_where_it_is_full_and_never_built_longer() {
    let name = "x".repeat(10_000);
    let names = Names { node: &name, ..NODE };
    let label = plain(&r"\N".repeat(1_000), &names);
    assert!(label.cut);
    assert_eq!(label.paragraphs.len(), 1);
    assert_eq!(label.paragraphs[0].text, "x".repeat(MAX_LABEL_CHARS));
    assert!(label.paragraphs[0].text.capacity() < 4 * MAX_LABEL_CHARS);
    assert!(!plain(&"x".repeat(MAX_LABEL_CHARS), &NODE).cut, "a label that just fits");
    assert!(plain(&"x".repeat(MAX_LABEL_CHARS + 1), &NODE).cut);
    assert_eq!(plain(&"&amp;".repeat(MAX_LABEL_CHARS), &NODE).paragraphs[0].text.len(), MAX_LABEL_CHARS, "a reference is one character");
    let lines = plain(&r"\n".repeat(1 << 20), &NODE);
    assert!(lines.cut && lines.paragraphs.len() <= MAX_LABEL_CHARS + 1);
    assert!(record(&"x|".repeat(1 << 20)).cut && html(&"<b>x</b>".repeat(1 << 17)).cut);
}

/// A label leaves out every character that could make it read as another, whether plain, record or HTML.
#[test]
fn a_label_holds_nothing_that_turns_text_round() {
    assert_eq!(shown(&plain("a\u{202e}b\u{2066}c\u{fffe}d", &NODE)), [(Centre, "abcd")]);
    assert_eq!(shown(&read_name("a\u{202e}b\u{2066}c")), [(Centre, "abc")], "a name shown as its label too");
    assert_eq!(shown(&html("a\u{202e}b\u{2066}c")), [(Centre, "abc")]);
}
