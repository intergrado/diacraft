//! An HTML label that nobody changed goes back into the `.drawio` file as it was (M-KEEP, M-OUT-BACK, vector V156): the reader keeps the
//! label's own text beside the shape and the writer gives it back while reading it still gives what the shape holds. Every file is built in code and opened through `file.open`, as the
//! window does, and the edits are the ones a person makes by command.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::io::formats::drawiofile::drawio_save_labels::{all_shapes, doc_of, edge, file_on, label, open, said, vtx};
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell, diagrams, key_of, save};
use crate::run;
use crate::support::native_common::Dir;

/// A label with a heading, a line, a list and a block of fixed text: what a model of characters and paragraphs has no place for.
const RICH: &str = "<h1 style=\"margin-top:0px\">Plan</h1><hr><ul><li>one</li><li>two</li></ul><pre class=\"x\">a  b</pre>";

const STYLE: &str = "rounded=0;whiteSpace=wrap;html=1;fontSize=12;";

// ------------------------------------------------------------------------------------------------------------------------------------------------ the file

/// `value` as it stands in an attribute of the file. A line feed is a reference there: XML reads a raw one in an attribute as a space.
fn escaped(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\n', "&#10;")
}

/// A vertex `id` whose label is `value`, at `x` px from the left.
fn vertex(id: &str, value: &str, x: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{}\" style=\"{STYLE}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"100\" width=\"200\" height=\"200\" as=\"geometry\"/></mxCell>",
        escaped(value)
    )
}

/// The session with `cells` open.
fn opened_cells(cells: &str) -> (Session, Dir) {
    open(&file_on(cells))
}

/// The session with one shape whose label is `value`, and its `ID`.
fn one(value: &str) -> (Session, Dir, u32) {
    let (s, dir) = opened_cells(&vertex("a", value, 100.0));
    let id = all_shapes(doc_of(&s))[0].id;
    (s, dir, id)
}

/// The `ID` of the first shape whose letters have `part` in them.
fn having(s: &Session, part: &str) -> u32 {
    all_shapes(doc_of(s)).iter().find(|shape| said(shape).contains(part)).unwrap_or_else(|| panic!("no shape says {part}")).id
}

/// The letters of the shape `id`.
fn letters(s: &Session, id: u32) -> String {
    all_shapes(doc_of(s)).iter().find(|shape| shape.id == id).map(|shape| said(shape)).expect("the shape")
}

/// The character offset of `part` in the letters of the shape `id`.
fn at(s: &Session, id: u32, part: &str) -> usize {
    let text = letters(s, id);
    let bytes = text.find(part).unwrap_or_else(|| panic!("{part} is not in {text:?}"));
    text[..bytes].chars().count()
}

/// The saved file of the drawing.
fn saved(s: &Session) -> String {
    save(doc_of(s)).0
}

/// The `value` (or a wrapper's `label`) of the cell `s<id>` of `xml`.
fn value_of(xml: &str, id: u32) -> String {
    let element = cell(xml, &format!("s{id}"));
    let name = if element.starts_with("<UserObject") { "label" } else { "value" };
    attr(element, name).unwrap_or_else(|| panic!("no {name} in {element}"))
}

fn style_key(xml: &str, id: u32, name: &str) -> Option<String> {
    key_of(xml, &format!("s{id}"), name)
}

/// The label of the shape `id` is written anew: it has none of the markup that only the kept one has.
#[track_caller]
fn written_anew(xml: &str, id: u32) {
    let value = value_of(xml, id);
    for gone in ["<h1", "<hr", "class=", "<pre"] {
        assert!(!value.contains(gone), "{gone} is in {value}");
    }
}

fn format(s: &mut Session, id: u32, params: Json) {
    let mut params = params;
    params["ids"] = json!([id]);
    run(s, "text.format", params);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ nothing changed

#[test]
fn an_unchanged_html_label_is_saved_letter_for_letter() {
    let (s, _dir, id) = one(RICH);
    let xml = saved(&s);
    assert_eq!(value_of(&xml, id), RICH, "{xml}");
    assert_eq!(style_key(&xml, id, "fontSize").as_deref(), Some("12"), "{xml}");
    assert_eq!(style_key(&xml, id, "fontStyle"), None, "{xml}");
    assert_eq!(style_key(&xml, id, "html").as_deref(), Some("1"), "{xml}");
}

#[test]
fn a_line_feed_of_a_kept_label_is_saved_as_a_line_feed() {
    let value = "<h1>a</h1>\nb\n<hr>";
    let (s, _dir, id) = one(value);
    assert_eq!(value_of(&saved(&s), id), value);
}

#[test]
fn a_move_a_resize_and_a_new_fill_keep_the_label() {
    let (mut s, _dir, id) = one(RICH);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": -0.25}));
    assert_eq!(value_of(&saved(&s), id), RICH, "after a move");
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 6.0, "width": 3.0, "height": 2.5}));
    assert_eq!(value_of(&saved(&s), id), RICH, "after a resize");
    run(&mut s, "shape.format", json!({"ids": [id], "fill": "#FFCC00"}));
    assert_eq!(value_of(&saved(&s), id), RICH, "after a new fill");
}

#[test]
fn a_change_that_is_undone_leaves_the_label_as_it_was() {
    let (mut s, _dir, id) = one(RICH);
    let at = at(&s, id, "Plan") + 4;
    run(&mut s, "shape.set_text", json!({"id": id, "text": "s", "start": at, "end": at}));
    written_anew(&saved(&s), id);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(value_of(&saved(&s), id), RICH);
}

#[test]
fn a_label_written_anew_is_the_same_bytes_after_the_file_is_opened_again() {
    // A comment keeps the label from being kept, so the first save writes it anew and the second gives that one back.
    let (s, _dir, _id) = one("<span style=\"color: rgb(255, 0, 0)\">red</span> words<!---->");
    let first = saved(&s);
    let (again, _dir) = open(first.as_bytes());
    assert_eq!(saved(&again), first);
}

#[test]
fn a_copy_on_the_same_page_and_on_a_copied_page_keeps_the_label() {
    let (mut s, _dir, id) = one(RICH);
    run(&mut s, "shape.duplicate", json!({"ids": [id]}));
    let both = saved(&s);
    let ids: Vec<u32> = all_shapes(doc_of(&s)).iter().map(|shape| shape.id).collect();
    assert_eq!(ids.len(), 2, "the shape and its copy");
    for shape in ids {
        assert_eq!(value_of(&both, shape), RICH, "shape {shape}");
    }
    run(&mut s, "page.duplicate", json!({"id": 1}));
    let xml = saved(&s);
    let pages = diagrams(&xml);
    assert_eq!(pages.len(), 2);
    for page in pages {
        assert_eq!(page.matches(&escaped(RICH)).count(), 2, "{page}");
    }
}

#[test]
fn a_change_of_the_whole_shape_that_the_style_can_say_keeps_the_label() {
    let (mut s, _dir, id) = one(RICH);
    format(&mut s, id, json!({"bold": true}));
    let xml = saved(&s);
    assert_eq!(value_of(&xml, id), RICH, "{xml}");
    assert_eq!(style_key(&xml, id, "fontStyle").as_deref(), Some("1"), "{xml}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ changed

#[test]
fn one_changed_letter_writes_the_label_anew() {
    let (mut s, _dir, id) = one(RICH);
    let at = at(&s, id, "Plan") + 4;
    run(&mut s, "shape.set_text", json!({"id": id, "text": "s", "start": at, "end": at}));
    let xml = saved(&s);
    written_anew(&xml, id);
    assert!(value_of(&xml, id).contains("Plans"), "{xml}");
}

#[test]
fn one_word_made_red_writes_the_label_anew() {
    let (mut s, _dir, id) = one(RICH);
    let at = at(&s, id, "one");
    format(&mut s, id, json!({"start": at, "end": at + 3, "color": "#FF0000"}));
    let xml = saved(&s);
    written_anew(&xml, id);
    assert!(value_of(&xml, id).to_ascii_lowercase().contains("#ff0000"), "{xml}");
}

#[test]
fn the_first_paragraph_aligned_left_writes_the_label_anew() {
    let (mut s, _dir, id) = one(RICH);
    let end = at(&s, id, "Plan") + 4;
    format(&mut s, id, json!({"start": 0, "end": end, "align": "left"}));
    written_anew(&saved(&s), id);
}

#[test]
fn a_size_for_all_the_letters_over_a_size_in_the_label_writes_it_anew() {
    let value = "<span style=\"font-size:24px\">Big</span><hr>small";
    let (mut s, _dir, id) = one(value);
    assert_eq!(value_of(&saved(&s), id), value, "kept while nothing changed");
    format(&mut s, id, json!({"size": 15}));
    let xml = saved(&s);
    assert!(!value_of(&xml, id).contains("<hr"), "{xml}");
}

#[test]
fn a_change_of_one_of_two_shapes_leaves_the_other_as_it_was() {
    let cells = [vertex("a", RICH, 100.0), vertex("b", "<h2>Other</h2><hr>lines", 400.0)].concat();
    let (mut s, _dir) = opened_cells(&cells);
    let (first, second) = (having(&s, "Plan"), having(&s, "Other"));
    let at = at(&s, first, "Plan") + 4;
    run(&mut s, "shape.set_text", json!({"id": first, "text": "s", "start": at, "end": at}));
    let xml = saved(&s);
    written_anew(&xml, first);
    assert_eq!(value_of(&xml, second), "<h2>Other</h2><hr>lines", "{xml}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ through other files

/// Saves the drawing as `name`, opens that file again and gives the drawio file of what opened.
fn through(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    saved(&again)
}

#[test]
fn a_drawing_that_was_a_diacraft_file_keeps_the_label() {
    let (mut s, dir, id) = one(RICH);
    assert_eq!(value_of(&through(&mut s, &dir, "drawing.diacraft"), id), RICH);
}

#[test]
fn a_drawing_that_was_a_vsdx_file_keeps_the_label() {
    let (mut s, dir, id) = one(RICH);
    assert_eq!(value_of(&through(&mut s, &dir, "drawing.vsdx"), id), RICH);
}

#[test]
fn a_drawing_that_was_a_vsdx_file_keeps_a_label_whose_first_words_are_not_in_the_cells_look() {
    for value in ["<span style=\"font-size:24px\">Big</span> and small<hr>", "<div style=\"text-align:left\"><b>Head</b></div><div>body</div><hr>"] {
        let (mut s, dir, id) = one(value);
        assert_eq!(value_of(&through(&mut s, &dir, "drawing.vsdx"), id), value);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ connectors

#[test]
fn a_connector_and_its_label_cell_keep_their_labels() {
    let own = "<b>main</b><hr>line";
    let tied = "<h3>one</h3>";
    let cells = [
        vtx("p", "1", 100.0, 100.0),
        vtx("q", "1", 500.0, 300.0),
        format!(
            "<mxCell id=\"e\" value=\"{}\" style=\"html=1;exitX=1;exitY=0.5;entryX=0;entryY=0.5;\" edge=\"1\" parent=\"1\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
            escaped(own)
        ),
        label("a", &escaped(tied), "", -0.5, 10.0, (0.0, 0.0)),
    ]
    .concat();
    let (s, _dir) = opened_cells(&cells);
    let (main, one) = (having(&s, "main"), having(&s, "one"));
    let xml = saved(&s);
    assert_eq!(value_of(&xml, main), own, "{xml}");
    assert_eq!(value_of(&xml, one), tied, "{xml}");
}

#[test]
fn a_plain_connector_label_is_as_it_was() {
    let cells = [vtx("p", "1", 100.0, 100.0), vtx("q", "1", 500.0, 300.0), edge("1", "main")].concat();
    let (s, _dir) = opened_cells(&cells);
    let id = having(&s, "main");
    assert_eq!(value_of(&saved(&s), id), "main");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ safety

#[test]
fn a_row_that_somebody_made_cannot_say_what_the_drawing_does_not_show() {
    let (mut s, _dir, id) = one("A");
    run(&mut s, "sheet.add_row", json!({"id": id, "page": 1, "section": "User", "name": "drawio_label"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "User.drawio_label", "formula": "\"<b>Z</b>\""}));
    let xml = saved(&s);
    assert_eq!(value_of(&xml, id), "A", "{xml}");
    assert!(!xml.contains('Z'), "{xml}");
}

#[test]
fn a_made_up_row_that_reads_as_the_shape_is_looked_at_again_before_it_is_given_back() {
    for row in ["<a href=\"javascript:x()\">A</a><hr>", "<p onclick=\"x()\">A</p>", "A<script>x()</script>"] {
        let (mut s, _dir, id) = one("<div>A</div>");
        let formula = format!("\"{}\"", row.replace('"', "\"\""));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "User.drawio_label", "formula": formula}));
        let value = value_of(&saved(&s), id);
        for gone in ["<script", "javascript:", "onclick"] {
            assert!(!value.contains(gone), "{row}: {value}");
        }
    }
}

#[test]
fn a_label_that_could_run_something_is_written_anew() {
    for value in [
        "A <b>B</b><script>x()</script>",
        "<a href=\"javascript:x()\">A</a><hr>",
        "<p onclick=\"x()\">A</p>",
        "<div style=\"background:url(https://example.com/a.png)\">A</div>",
    ] {
        let (s, _dir, id) = one(value);
        let written = value_of(&saved(&s), id);
        for gone in ["<script", "javascript:", "onclick", "url("] {
            assert!(!written.contains(gone), "{value}: {written}");
        }
    }
}

#[test]
fn an_address_in_a_kept_label_is_the_shapes_own_link() {
    let value = "<a href=\"https://example.com/a\">site</a><hr>more";
    let (mut s, _dir, id) = one(value);
    assert_eq!(value_of(&saved(&s), id), value, "kept while the link is the shape's");
    run(&mut s, "hyperlink.set", json!({"id": id, "links": []}));
    let written = value_of(&saved(&s), id);
    assert!(!written.contains("example.com") && !written.contains("<hr"), "a removed link is not brought back: {written}");
}

#[test]
fn placeholders_cannot_write_into_the_tags_of_a_kept_label() {
    let object = |value: &str| {
        format!(
            "<object id=\"a\" label=\"{}\" placeholders=\"1\" x=\"background:url(a)\"><mxCell style=\"{STYLE}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"200\" height=\"200\" as=\"geometry\"/></mxCell></object>",
            escaped(value)
        )
    };
    let in_the_words = "<h2>%x%</h2><hr>end";
    let (s, _dir) = opened_cells(&object(in_the_words));
    let id = all_shapes(doc_of(&s))[0].id;
    assert_eq!(value_of(&saved(&s), id), in_the_words);
    // The field in the words has the cell written with placeholders on, so draw.io would fill the one in the tag too.
    let (s, _dir) = opened_cells(&object("<p style=\"%x%\">%x%</p><hr>end"));
    let id = all_shapes(doc_of(&s))[0].id;
    let written = value_of(&saved(&s), id);
    assert!(!written.contains("style=\"%x%\"") && !written.contains("<hr"), "{written}");
}

#[test]
fn the_markup_goes_into_a_diagram_and_nowhere_else() {
    let (mut s, dir, id) = one(RICH);
    let copied = run(&mut s, "edit.copy_drawio", json!({"ids": [id]}));
    let xml = copied["xml"].as_str().expect("the model");
    // A copy numbers its cells for itself, so the cell is found by its value.
    assert!(xml.contains(&format!("value=\"{}\"", escaped(RICH))), "{xml}");
    let picture = dir.path("page.svg");
    run(&mut s, "file.export", json!({ "path": picture }));
    let svg = String::from_utf8(dir.read("page.svg")).expect("a picture in UTF-8");
    assert!(!svg.contains("margin-top"), "{svg}");
}
