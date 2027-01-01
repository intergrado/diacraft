//! A line of a list of the file whose row changed: what is the paragraph's own stays on its style and the line in its list, another
//! bullet puts it in a list of its own whose style is a copy of the file's, and a line with no bullet leaves its lists. The list is cut round it: what stood before stays, and what stood
//! after goes on in a second list of the same style at the same depth.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, TextPart, Value};
use diacraft_odg::{OriginalPackage, WriteError, WriteOptions, WriteWork, write_counted};
use diacraft_testkit_base::rng::SplitMix;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write::text::write_runs::{chars, id_of, set_parts, shape, the_shape};

/// `L1`: the marks ●, ○ and ■ at the places LibreOffice Draw states, by the space before a label and its least width. `Stated`: a level that states its indents. `Numbers`: two numbered levels.
const STYLES: &str = concat!(
    r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-right="1cm"/></style:style>"#,
    r#"<text:list-style style:name="L1">"#,
    r#"<text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/><style:text-properties fo:font-family="StarSymbol" fo:font-size="45%"/></text:list-level-style-bullet>"#,
    r#"<text:list-level-style-bullet text:level="2" text:bullet-char="○"><style:list-level-properties text:space-before="1.5cm" text:min-label-width="0.9cm"/></text:list-level-style-bullet>"#,
    r#"<text:list-level-style-bullet text:level="3" text:bullet-char="■"/></text:list-style>"#,
    r#"<text:list-style style:name="Stated"><text:list-level-style-bullet text:level="1" text:bullet-char="–"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:text-indent="-0.8cm" fo:margin-left="0.8cm"/></style:list-level-properties><style:text-properties fo:font-size="10pt"/></text:list-level-style-bullet></text:list-style>"#,
    r#"<text:list-style style:name="Numbers"><text:list-level-style-number text:level="1" style:num-format="1"/><text:list-level-style-number text:level="2" style:num-format="a"/></text:list-style>"#
);

const THREE: &str = r#"<text:list text:style-name="L1"><text:list-item><text:p>one</text:p></text:list-item><text:list-item><text:p>two</text:p></text:list-item><text:list-item><text:p>three</text:p></text:list-item></text:list>"#;

/// A line with a list of three under it, and a line after them.
const NESTED: &str = r#"<text:list text:style-name="L1"><text:list-item><text:p>A</text:p><text:list><text:list-item><text:p>A1</text:p></text:list-item><text:list-item><text:p>A2</text:p></text:list-item><text:list-item><text:p>A3</text:p></text:list-item></text:list></text:list-item><text:list-item><text:p>B</text:p></text:list-item></text:list>"#;

const NUMBERED: &str = r#"<text:list xml:id="n" text:style-name="Numbers"><text:list-item xml:id="i" text:start-value="5"><text:p>one</text:p></text:list-item><text:list-item><text:p>two</text:p></text:list-item><text:list-item><text:p>three</text:p></text:list-item></text:list>"#;

/// The marks of `Bullet` 1 to 7.
const MARKS: [&str; 7] = ["\u{25CF}", "\u{25CB}", "\u{25AA}", "\u{2751}", "\u{2756}", "\u{27A2}", "\u{2713}"];

/// DiaCraft's word on a level that its mark is a number, which it says at a size that is not the mark's own.
const SAID: &str = " xmlns:diacraft=\"urn:app.diacraft:extension\" diacraft:bullet-number=\"true\"";

/// A line of the text as it is shown: its characters, its mark, and the cells of its row that are not at the value of a row that says nothing.
#[derive(Debug, PartialEq)]
struct Line {
    text: String,
    mark: String,
    cells: Cells,
}

type Cells = BTreeMap<String, String>;

/// One edit of the lines of a text and the lists that the file then holds.
type Edit<'e> = (&'e [usize], &'e dyn Fn(&mut Row), &'e str);

fn opened(inner: &str) -> Open {
    open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)))
}

/// The rows of the lines of the text, in order.
fn rows_of(o: &Open) -> Vec<u32> {
    let mut row = 0u32;
    let mut out: Vec<Option<u32>> = vec![None];
    for part in the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Pp(ix) => {
                row = *ix;
                *out.last_mut().unwrap() = Some(row);
            }
            TextPart::Chars(c) => (0..c.matches('\n').count()).for_each(|_| out.push(Some(row))),
            _ => {}
        }
    }
    out.into_iter().map(Option::unwrap_or_default).collect()
}

/// Gives each line of the text its row of `rows`, every other part of the text as it is.
fn set_rows(o: &mut Open, rows: &[u32]) {
    let parts = the_shape(&o.doc).text.as_ref().unwrap().parts.clone();
    let mut line = 0usize;
    let mut out = vec![TextPart::Pp(rows[0])];
    for part in parts {
        match part {
            TextPart::Pp(_) => {}
            TextPart::Chars(c) => {
                for (k, piece) in c.split('\n').enumerate() {
                    if k > 0 {
                        out.push(chars("\n"));
                        line += 1;
                        out.push(TextPart::Pp(rows[line]));
                    }
                    if !piece.is_empty() {
                        out.push(chars(piece));
                    }
                }
            }
            other => out.push(other),
        }
    }
    set_parts(o, out);
}

/// The cells of the `Paragraph` row `ix`.
fn row(doc: &Document, ix: u32) -> Row {
    let sections = &the_shape(doc).sheet.sections;
    let rows = sections.iter().filter(|s| s.name.as_str() == "Paragraph").flat_map(|s| s.rows.iter());
    rows.filter(|r| r.ix == Some(ix)).map(|r| Row::clone(r)).next().unwrap_or_default()
}

/// A new row like the row `like`, with `change` made in it: gives its number.
fn row_like(o: &mut Open, like: u32, change: &dyn Fn(&mut Row)) -> u32 {
    let mut made = row(&o.doc, like);
    change(&mut made);
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    if !sheet.sections.iter().any(|s| s.name.as_str() == "Paragraph") {
        sheet.sections.push(Arc::new(Section::new("Paragraph", None)));
    }
    let section = Arc::make_mut(sheet.sections.iter_mut().find(|s| s.name.as_str() == "Paragraph").unwrap());
    let ix = section.rows.iter().filter_map(|r| r.ix).max().unwrap_or(0) + 1;
    made.ix = Some(ix);
    section.rows.push(Arc::new(made));
    ix
}

/// Changes the row of the lines `which`, each in a new row of its own cells.
fn change(o: &mut Open, which: &[usize], how: &dyn Fn(&mut Row)) {
    let mut rows = rows_of(o);
    for line in which {
        rows[*line] = row_like(o, rows[*line], how);
    }
    set_rows(o, &rows);
}

fn set(row: &mut Row, cell: &str, value: f64) {
    row.cells.insert(CellName::new(cell), Cell::constant(Value::from_number(value).unwrap()));
}

/// The bullet taken off, as the engine writes it.
fn off(row: &mut Row) {
    set(row, "Bullet", 0.0);
}

/// The mark ▪ of the menu, as the engine writes it: the file's own character and its face go.
fn square(row: &mut Row) {
    set(row, "Bullet", 3.0);
    for cell in ["BulletStr", "BulletFont"] {
        row.cells.remove(cell);
    }
}

fn centre(row: &mut Row) {
    set(row, "HorzAlign", 1.0);
}

/// The lines of the shape `x`, each as it is shown.
fn lines(doc: &Document) -> Vec<Line> {
    let mut rows = 0u32;
    let mut out = vec![(String::new(), 0u32)];
    for part in the_shape(doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Pp(ix) => {
                rows = *ix;
                out.last_mut().unwrap().1 = rows;
            }
            TextPart::Chars(c) => {
                for (k, piece) in c.split('\n').enumerate() {
                    if k > 0 {
                        out.push((String::new(), rows));
                    }
                    out.last_mut().unwrap().0.push_str(piece);
                }
            }
            _ => {}
        }
    }
    out.into_iter()
        .map(|(text, ix)| {
            let row = row(doc, ix);
            let number = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number);
            let word = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
            let kind = number("Bullet").unwrap_or(0.0);
            let own = word("BulletStr");
            let mark = if kind == 0.0 {
                String::new()
            } else if own.is_empty() {
                MARKS[kind as usize - 1].to_owned()
            } else {
                own
            };
            let mut cells = Cells::new();
            for cell in ["HorzAlign", "Flags", "IndLeft", "IndRight", "IndFirst", "SpBefore", "SpAfter", "SpLine"] {
                // What a paragraph shows when its row says nothing: the left, no indent, no space, and a single line.
                let unsaid = if cell == "SpLine" { -1.0 } else { 0.0 };
                if let Some(n) = number(cell).filter(|n| *n != unsaid) {
                    cells.insert(cell.to_owned(), format!("{n:.6}"));
                }
            }
            if !mark.is_empty() {
                if let Some(n) = number("BulletFontSize") {
                    cells.insert("BulletFontSize".to_owned(), format!("{n:.6}"));
                }
                if word("BulletFont").parse::<f64>().is_err() && !word("BulletFont").is_empty() {
                    cells.insert("BulletFont".to_owned(), word("BulletFont"));
                }
            }
            Line { text, mark, cells }
        })
        .collect()
}

/// Saves the drawing: the file reads as the model shows, and a second save is no edit. Gives the content part.
#[track_caller]
fn saved(o: &Open) -> String {
    let first = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save was refused: {e}"));
    assert!(first.edited, "the save is an edit");
    let content = part(&first.bytes, "content.xml");
    assert_eq!(lines(&open_bytes(first.bytes.clone()).doc), lines(&o.doc), "{content}");
    let again = real(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("the second save was refused: {e}"));
    assert!(!again.edited && again.bytes == first.bytes, "the second save is no edit: {content}");
    content
}

/// The text of the shape in `content` in short: a list is `{` with its style (`+` when it goes on with the numbers, `#` and its id), an item `( )` with `=` and its start value, a header `[ ]`, a
/// paragraph its characters and `;`, a soft page break `~` and an element of another program `*`.
fn sketch(content: &str) -> String {
    let from = content.find("<draw:custom-shape").unwrap();
    let text = &content[from..from + content[from..].find("<draw:enhanced-geometry").unwrap()];
    let mut rest = &text[text.find('>').unwrap() + 1..];
    let mut out = String::new();
    while let Some(at) = rest.find('<') {
        out.push_str(rest[..at].trim());
        let end = at + rest[at..].find('>').unwrap() + 1;
        let tag = &rest[at..end];
        let attr = |name: &str| tag.split_once(&format!(" {name}=\"")).map(|(_, value)| value[..value.find('"').unwrap()].to_owned());
        let id = attr("xml:id").map(|id| format!("#{id}")).unwrap_or_default();
        let name = tag.trim_start_matches(['<', '/']).split([' ', '>', '/']).next().unwrap();
        let (open, close) = match name {
            "text:list" => {
                let on = if attr("text:continue-numbering").is_some_and(|on| on == "true") { "+" } else { "" };
                (format!("{{{}{on}{id} ", attr("text:style-name").unwrap_or_default()), "}")
            }
            "text:list-item" => (format!("({}{id}", attr("text:start-value").map(|n| format!("={n} ")).unwrap_or_default()), ")"),
            "text:list-header" => (format!("[{id}"), "]"),
            "text:p" => (String::new(), ";"),
            "text:soft-page-break" => ("~".to_owned(), ""),
            "x:note" => ("*".to_owned(), ""),
            _ => (String::new(), ""),
        };
        if !tag.starts_with("</") {
            out.push_str(&open);
        }
        if tag.starts_with("</") || tag.ends_with("/>") {
            out.push_str(close);
        }
        rest = &rest[end..];
    }
    out
}

/// The list style `name` of `content`, whole.
fn style_of(content: &str, name: &str) -> String {
    let from = content.find(&format!("<text:list-style style:name=\"{name}\">")).unwrap_or_else(|| panic!("no list style {name}: {content}"));
    content[from..from + content[from..].find("</text:list-style>").unwrap()].to_owned()
}

#[track_caller]
fn each_edit(inner: &str, edits: &[Edit<'_>]) {
    for (which, how, wanted) in edits {
        let mut o = opened(inner);
        change(&mut o, which, how);
        let content = saved(&o);
        assert_eq!(sketch(&content), *wanted, "lines {which:?}: {content}");
    }
}

/// The text of a paragraph put in after the line `after` (before the first with `None`), with the row `row`.
fn put(o: &mut Open, at: usize, text: &str, row: u32) {
    let mut rows = rows_of(o);
    let old: String = lines(&o.doc).iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("\n");
    let mut texts: Vec<&str> = old.split('\n').collect();
    texts.insert(at, text);
    rows.insert(at, row);
    set_parts(o, vec![chars(&texts.join("\n"))]);
    set_rows(o, &rows);
}

/// Takes the lines `which` out.
fn take_out(o: &mut Open, which: &[usize]) {
    let (rows, lines) = (rows_of(o), lines(&o.doc));
    let kept = |k: &usize| !which.contains(k);
    let texts: Vec<&str> = lines.iter().enumerate().filter(|(k, _)| kept(k)).map(|(_, l)| l.text.as_str()).collect();
    let rows: Vec<u32> = rows.iter().enumerate().filter(|(k, _)| kept(k)).map(|(_, r)| *r).collect();
    set_parts(o, vec![chars(&texts.join("\n"))]);
    set_rows(o, &rows);
}

#[test]
fn a_line_whose_paragraph_is_formatted_stays_in_its_list() {
    let spaced = |row: &mut Row| {
        for (cell, value) in [("SpBefore", 0.1), ("SpAfter", 0.2), ("SpLine", -1.5), ("IndRight", 0.25), ("Flags", 1.0)] {
            set(row, cell, value);
        }
    };
    // The hanging indent stays the file's own 0.9 cm, with `IndLeft` at the next stop: the words keep the gap that the level gives, so the line stays in its list.
    let indented = |row: &mut Row| {
        set(row, "IndLeft", 0.5);
        set(row, "IndFirst", -0.9 / 2.54);
    };
    let same = "{L1 (one;)(two;)(three;)}";
    each_edit(THREE, &[(&[1], &centre, same), (&[0, 2], &spaced, same), (&[1], &indented, same), (&[0, 1, 2], &centre, same)]);
    each_edit(NESTED, &[(&[2], &centre, "{L1 (A;{ (A1;)(A2;)(A3;)})(B;)}"), (&[0], &indented, "{L1 (A;{ (A1;)(A2;)(A3;)})(B;)}")]);
    let numbers = "{Numbers#n (=5 #ione;)(two;)(three;)}";
    each_edit(NUMBERED, &[(&[1], &centre, numbers), (&[0], &indented, numbers)]);
}

/// The style of a line is made from the style it names: what no cell reads stays, and so does the right margin.
#[test]
fn a_formatted_line_keeps_what_its_style_says_besides() {
    let mut o = opened(&THREE.replacen("<text:p>", "<text:p text:style-name=\"P1\">", 1));
    change(&mut o, &[0], &centre);
    let content = saved(&o);
    assert_eq!(content.matches("fo:margin-right=\"1cm\"").count(), 1, "the one line that names the style has it changed where it stands: {content}");
    assert!(content.contains(r#"<style:paragraph-properties fo:margin-right="1cm" fo:text-align="center"/>"#), "{content}");
}

/// The indents of a line are its list's where the level states them: the line is in a list of its own, whose copy of the level places the label by widths, never by a label alignment, and the
/// paragraph's style says the margin and the first-line indent that go with them.
#[test]
fn an_indent_that_the_level_states_is_changed_in_a_copy_of_the_list_style() {
    let mut o = opened(&THREE.replace("\"L1\"", "\"Stated\""));
    change(&mut o, &[1], &|row| set(row, "IndLeft", 1.0 / 2.54));
    let content = saved(&o);
    assert_eq!(sketch(&content), "{Stated (one;)}{L2 (two;)}{Stated (three;)}", "{content}");
    assert_eq!(
        style_of(&content, "L2"),
        "<text:list-style style:name=\"L2\"><text:list-level-style-bullet text:level=\"1\" text:bullet-char=\"–\"><style:list-level-properties text:space-before=\"0.2cm\" text:min-label-width=\"0.8cm\"></style:list-level-properties><style:text-properties fo:font-size=\"83.333333333%\" style:font-size-asian=\"83.333333333%\" style:font-size-complex=\"83.333333333%\"/></text:list-level-style-bullet>"
    );
    let paragraph = content.split("two</text:p>").next().unwrap().rsplit("<text:p").next().unwrap();
    let name = paragraph
        .strip_prefix(" text:style-name=\"")
        .and_then(|p| p.strip_suffix("\">"))
        .unwrap_or_else(|| panic!("the paragraph names a style: {content}"));
    let style = content
        .split(&format!("<style:style style:name=\"{name}\""))
        .nth(1)
        .and_then(|s| s.split("</style:style>").next())
        .unwrap_or_else(|| panic!("no style {name}: {content}"));
    assert!(style.contains("fo:margin-left=\"0cm\"") && style.contains("fo:text-indent=\"0cm\""), "{style}");
}

/// The size and the face of the mark are the list's too.
#[test]
fn the_size_and_the_face_of_a_mark_are_changed_in_a_copy_of_the_list_style() {
    let mut o = opened(&THREE.replace("\"L1\"", "\"Stated\""));
    change(&mut o, &[1], &|row| {
        set(row, "BulletFontSize", 14.0 / 72.0);
        row.cells.insert(CellName::new("BulletFont"), Cell::constant(Value::from_text("Mark Sans")));
    });
    let content = saved(&o);
    assert_eq!(sketch(&content), "{Stated (one;)}{L2 (two;)}{Stated (three;)}", "{content}");
    let copy = style_of(&content, "L2");
    assert!(
        copy.contains("style:font-name=\"Mark Sans\"") && copy.contains("fo:font-size=\"116.666666667%\"") && !copy.contains("fo:font-size=\"10pt\""),
        "{copy}"
    );
    assert!(copy.contains("text:space-before=\"0cm\" text:min-label-width=\"0.8cm\"") && !copy.contains("label-alignment"), "{copy}");
    assert!(copy.contains("text:bullet-char=\"–\""), "{copy}");
}

#[test]
fn a_line_without_its_bullet_leaves_its_list_which_goes_on_after_it() {
    each_edit(
        THREE,
        &[
            (&[1], &off, "{L1 (one;)}two;{L1 (three;)}"),
            (&[0], &off, "one;{L1 (two;)(three;)}"),
            (&[2], &off, "{L1 (one;)(two;)}three;"),
            (&[0, 2], &off, "one;{L1 (two;)}three;"),
            (&[0, 1], &off, "one;two;{L1 (three;)}"),
            (&[0, 1, 2], &off, "one;two;three;"),
        ],
    );
    let five = THREE.replace(
        "</text:list>",
        "<text:list-item><text:p>four</text:p></text:list-item><text:list-item><text:p>five</text:p></text:list-item></text:list>",
    );
    each_edit(&five, &[(&[2], &off, "{L1 (one;)(two;)}three;{L1 (four;)(five;)}"), (&[1, 3], &off, "{L1 (one;)}two;{L1 (three;)}four;{L1 (five;)}")]);
}

#[test]
fn a_line_with_another_bullet_is_in_a_list_of_its_own_and_lines_changed_alike_are_one() {
    each_edit(
        THREE,
        &[
            (&[1], &square, "{L1 (one;)}{L2 (two;)}{L1 (three;)}"),
            (&[0, 1], &square, "{L2 (one;)(two;)}{L1 (three;)}"),
            (&[0, 2], &square, "{L2 (one;)}{L1 (two;)}{L2 (three;)}"),
            (&[0, 1, 2], &square, "{L2 (one;)(two;)(three;)}"),
        ],
    );
    let mut o = opened(THREE);
    change(&mut o, &[1], &square);
    let content = saved(&o);
    // The changed level alone takes the face of the new mark; its size stays, and at that size DiaCraft says that the mark is a number.
    let changed = style_of(&content, "L1")
        .replace("\"L1\"", "\"L2\"")
        .replacen('●', "▪", 1)
        .replacen("fo:font-family=\"StarSymbol\"", "fo:font-family=\"OpenSymbol\"", 1)
        .replacen("fo:font-size=\"45%\"", &format!("fo:font-size=\"45%\" style:font-charset=\"x-symbol\"{SAID}"), 1);
    assert_eq!(style_of(&content, "L2"), changed, "the levels and the place of the label are the file's");
}

/// A line of the second level: another bullet keeps its depth, and no bullet takes it out of both lists.
#[test]
fn a_line_of_a_list_in_a_list_is_cut_out_of_the_lists_round_it() {
    each_edit(
        NESTED,
        &[
            (&[2], &off, "{L1 (A;{ (A1;)})}A2;{L1 ({ (A3;)})(B;)}"),
            (&[2], &square, "{L1 (A;{ (A1;)}{L2 (A2;)}{ (A3;)})(B;)}"),
            (&[1, 2, 3], &square, "{L1 (A;{L2 (A1;)(A2;)(A3;)})(B;)}"),
            (&[1, 2, 3], &off, "{L1 (A;)}A1;A2;A3;{L1 (B;)}"),
            (&[0], &off, "A;{L1 ({ (A1;)(A2;)(A3;)})(B;)}"),
            (&[0], &square, "{L2 (A;)}{L1 ({ (A1;)(A2;)(A3;)})(B;)}"),
            (&[4], &off, "{L1 (A;{ (A1;)(A2;)(A3;)})}B;"),
        ],
    );
    let mut o = opened(NESTED);
    change(&mut o, &[2], &square);
    let content = saved(&o);
    // The changed level takes the face of its new mark; the first keeps the file's.
    let second = "text:space-before=\"1.5cm\" text:min-label-width=\"0.9cm\"/>";
    let faced = format!("{second}<style:text-properties fo:font-family=\"OpenSymbol\" style:font-charset=\"x-symbol\"{SAID}/>");
    let changed = style_of(&content, "L1").replace("\"L1\"", "\"L2\"").replacen('○', "▪", 1).replacen(second, &faced, 1);
    assert_eq!(style_of(&content, "L2"), changed, "the second level is changed, and it alone");
}

/// A numbered line reads with no bullet. Its paragraph is formatted in its list; a bullet put on it takes it out, and the numbers go on after it. The ids and the start value stay with the first.
#[test]
fn a_bullet_put_on_a_numbered_line_takes_it_out_and_the_numbers_go_on() {
    let bullet = |row: &mut Row| {
        set(row, "Bullet", 1.0);
        set(row, "IndLeft", 0.25);
        set(row, "IndFirst", -0.25);
    };
    each_edit(
        NUMBERED,
        &[
            (&[1], &bullet, "{Numbers#n (=5 #ione;)}{L2 (two;)}{Numbers+ (three;)}"),
            (&[2], &bullet, "{Numbers#n (=5 #ione;)(two;)}{L2 (three;)}"),
            (&[0], &bullet, "{L2 (one;)}{Numbers#n (two;)(three;)}"),
        ],
    );
    let two = NUMBERED.replace("<text:p>one</text:p>", "<text:p>one</text:p><text:p>on</text:p><text:p>off</text:p>");
    each_edit(&two, &[(&[1], &bullet, "{Numbers#n (=5 #ione;)}{L2 (on;)}{Numbers+ (off;)(two;)(three;)}")]);
}

#[test]
fn a_line_of_a_list_header_is_formatted_in_it_and_leaves_it_with_a_bullet() {
    let header = r#"<text:list text:style-name="L1"><text:list-header><text:p>head</text:p></text:list-header><text:list-item><text:p>one</text:p></text:list-item></text:list>"#;
    each_edit(header, &[(&[0], &centre, "{L1 [head;](one;)}"), (&[0], &square, "{L2 (head;)}{L1 (one;)}"), (&[1], &off, "{L1 [head;]}one;")]);
}

/// What stood between two lines stays at its place: a soft page break, an element of another program, an item that holds nothing.
#[test]
fn what_stands_between_two_lines_stays_between_them() {
    let between = |what: &str| THREE.replacen("</text:list-item>", &format!("</text:list-item>{what}"), 1).replacen("three", "end", 1);
    let marks = between(r#"<text:soft-page-break/><x:note xmlns:x="urn:example:notes" x:of="this"/>"#);
    each_edit(
        &marks,
        &[(&[1], &off, "{L1 (one;)~*}two;{L1 (end;)}"), (&[0], &off, "one;{L1 ~*(two;)(end;)}"), (&[1], &centre, "{L1 (one;)~*(two;)(end;)}")],
    );
    for (which, how) in [(vec![0, 1, 2], &off as &dyn Fn(&mut Row)), (vec![0, 1], &square)] {
        let mut o = opened(&marks);
        change(&mut o, &which, how);
        let short = sketch(&saved(&o));
        assert_eq!((short.matches('~').count(), short.matches('*').count()), (1, 1), "each is there once: {short}");
        let place = |what: &str| short.find(what).unwrap();
        assert!(place("one;") < place("~*") && place("~*") < place("two;"), "{short}");
    }
    // An item with no paragraph that holds an element of another program keeps its list round it.
    let held = between(r#"<text:list-item><x:note xmlns:x="urn:example:notes" x:of="this"/></text:list-item>"#);
    each_edit(
        &held,
        &[
            (&[1], &off, "{L1 (one;)(*)}two;{L1 (end;)}"),
            (&[0, 1, 2], &off, "one;{L1 (*)}two;end;"),
            (&[0, 1, 2], &square, "{L2 (one;)(*)(two;)(end;)}"),
        ],
    );
    each_edit(&between("<text:list-item/>"), &[(&[1], &off, "{L1 (one;)()}two;{L1 (end;)}"), (&[0], &off, "one;{L1 ()(two;)(end;)}")]);
}

/// A line put between two lines, with the row of neither.
#[test]
fn a_line_put_between_two_lines_of_a_list_cuts_it_unless_it_has_their_bullet() {
    for (how, wanted) in [
        (&off as &dyn Fn(&mut Row), "{L1 (one;)}new;{L1 (two;)(three;)}"),
        (&square, "{L1 (one;)}{L2 (new;)}{L1 (two;)(three;)}"),
        (&centre, "{L1 (one;)(new;)(two;)(three;)}"),
    ] {
        let mut o = opened(THREE);
        let like = rows_of(&o)[0];
        let row = row_like(&mut o, like, how);
        put(&mut o, 1, "new", row);
        let content = saved(&o);
        assert_eq!(sketch(&content), wanted, "{content}");
    }
}

/// Lines typed beside a line that is formatted in the same save go where that line goes.
#[test]
fn lines_put_beside_a_line_that_leaves_the_list_leave_it_too() {
    for (how, wanted) in [(&off as &dyn Fn(&mut Row), "{L1 (one;)}two;a;b;{L1 (three;)}"), (&square, "{L1 (one;)}{L2 (two;)(a;)(b;)}{L1 (three;)}")] {
        let mut o = opened(THREE);
        let like = rows_of(&o)[1];
        let row = row_like(&mut o, like, how);
        put(&mut o, 2, "b", row);
        put(&mut o, 2, "a", row);
        let mut rows = rows_of(&o);
        rows[1] = row;
        set_rows(&mut o, &rows);
        let content = saved(&o);
        assert_eq!(sketch(&content), wanted, "{content}");
    }
}

/// The link and the bookmark of a line go with it.
#[test]
fn a_line_that_leaves_its_list_takes_its_link_and_its_bookmark() {
    let inner = THREE.replace(
        "<text:p>two</text:p>",
        r#"<text:p>t<text:bookmark text:name="m"/>w <text:a xlink:href="https://example.org/" xlink:type="simple">link</text:a></text:p>"#,
    );
    for how in [&off as &dyn Fn(&mut Row), &square, &centre] {
        let mut o = opened(&inner);
        change(&mut o, &[1], how);
        let content = saved(&o);
        assert!(
            content.contains(
                r#">t<text:bookmark text:name="m"/>w <text:a xlink:href="https://example.org/" xlink:type="simple">link</text:a></text:p>"#
            ),
            "{content}"
        );
    }
}

/// The three texts whose first item holds more than one line, each with the lines of that item, by the row of its first.
#[test]
fn a_line_put_beside_the_lines_of_one_item_is_an_item_of_its_own() {
    let item = r#"<text:list text:style-name="L1"><text:list-item><text:p>a</text:p><text:p>b</text:p></text:list-item><text:list-item><text:p>c</text:p></text:list-item></text:list>"#;
    let header = item.replacen("text:list-item", "text:list-header", 2);
    let listed = NESTED.replace("A3", "C3");
    for (inner, at, wanted) in [
        (item, 0, "{L1 (X;)(a;b;)(c;)}"),
        (item, 1, "{L1 (a;)(X;b;)(c;)}"),
        (item, 2, "{L1 (a;b;)(X;)(c;)}"),
        // A header's lines have no bullet, and neither has a line of its row: it stands beside them in the header.
        (&header, 0, "{L1 [X;a;b;](c;)}"),
        (&header, 1, "{L1 [a;X;b;](c;)}"),
        (&header, 2, "{L1 [a;b;X;](c;)}"),
        (&listed, 0, "{L1 (X;)(A;{ (A1;)(A2;)(C3;)})(B;)}"),
        (&listed, 1, "{L1 (A;)(X;{ (A1;)(A2;)(C3;)})(B;)}"),
    ] {
        let mut o = opened(inner);
        let row = rows_of(&o)[0];
        put(&mut o, at, "X", row);
        let content = saved(&o);
        assert_eq!(sketch(&content), wanted, "at {at}: {content}");
    }
}

/// A line taken out takes its item only when nothing else is left in it.
#[test]
fn a_line_taken_out_of_an_item_takes_the_item_when_it_was_the_last() {
    let item = r#"<text:list text:style-name="L1"><text:list-item><text:p>a</text:p><text:p>b</text:p></text:list-item><text:list-item><text:p>c</text:p></text:list-item></text:list>"#;
    let header = item.replacen("text:list-item", "text:list-header", 2);
    for (inner, which, wanted) in [
        (item, &[0usize][..], "{L1 (b;)(c;)}"),
        (item, &[1], "{L1 (a;)(c;)}"),
        (item, &[0, 1], "{L1 (c;)}"),
        (&header, &[0], "{L1 [b;](c;)}"),
        (&header, &[1], "{L1 [a;](c;)}"),
        (&header, &[0, 1], "{L1 (c;)}"),
        (NESTED, &[0], "{L1 ({ (A1;)(A2;)(A3;)})(B;)}"),
        (NESTED, &[0, 1, 2, 3], "{L1 (B;)}"),
    ] {
        let mut o = opened(inner);
        take_out(&mut o, which);
        let content = saved(&o);
        assert_eq!(sketch(&content), wanted, "{which:?}: {content}");
    }
}

/// A prefix that the list declares is declared again on a paragraph that leaves it.
#[test]
fn a_line_that_leaves_a_list_keeps_the_prefixes_the_list_declares() {
    let uri = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
    let list = format!(
        r#"<t:list xmlns:t="{uri}" t:style-name="L1"><t:list-item><t:p>one</t:p></t:list-item><t:list-item><t:p>two<t:s t:c="2"/>words</t:p></t:list-item></t:list>"#
    );
    for (how, lists) in [(&off as &dyn Fn(&mut Row), 1), (&square, 2), (&centre, 1)] {
        let mut o = opened(&list);
        change(&mut o, &[1], how);
        let content = saved(&o);
        assert_eq!(content.matches("list xmlns:t=").count() + content.matches("<text:list ").count(), lists, "{content}");
    }
}

/// A list style of `styles.xml`, which the part of the shape does not hold: the line is formatted in its list, leaves it, and gets a list made from its row.
#[test]
fn a_line_of_a_list_on_a_common_list_style_is_formatted_too() {
    let common = r#"<text:list-style style:name="Common"><text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:text-indent="-0.5cm" fo:margin-left="0.5cm"/></style:list-level-properties></text:list-level-style-bullet></text:list-style>"#;
    let inner = THREE.replace("\"L1\"", "\"Common\"");
    for (how, wanted) in [
        (&centre as &dyn Fn(&mut Row), "{Common (one;)(two;)(three;)}"),
        (&off, "{Common (one;)}two;{Common (three;)}"),
        (&square, "{Common (one;)}{L2 (two;)}{Common (three;)}"),
    ] {
        let mut o = open(&Drawing::a4().auto(STYLES).common(common).page(&shape("x", "1cm", &inner)));
        change(&mut o, &[1], how);
        let content = saved(&o);
        assert_eq!(sketch(&content), wanted, "{content}");
    }
}

/// The white space that lays a file out is no text: a list written over several lines is cut as one written on one line is.
#[test]
fn a_list_laid_out_over_lines_is_cut_as_any_other() {
    let laid_out = THREE.replace('<', "\n  <").replace("\n  </text:p>", "</text:p>");
    each_edit(&laid_out, &[(&[1], &off, "{L1 (one;)}two;{L1 (three;)}"), (&[1], &square, "{L1 (one;)}{L2 (two;)}{L1 (three;)}")]);
}

fn counted(o: &Open) -> (WriteWork, String) {
    let mut work = WriteWork::default();
    let saved = write_counted(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default(), &mut work)
        .unwrap_or_else(|e| panic!("the save was refused: {e}"));
    (work, part(&saved.bytes, "content.xml"))
}

/// Every second line of a long list without its bullet: the work follows the lines, and one paragraph style serves them all.
#[test]
fn a_long_list_cut_at_every_second_line_is_written_in_linear_work() {
    let cut = |n: usize| {
        let items: String = (0..n).map(|k| format!("<text:list-item><text:p>item {k}</text:p></text:list-item>")).collect();
        let mut o = opened(&format!("<text:list text:style-name=\"L1\">{items}</text:list>"));
        let mut rows = rows_of(&o);
        let plain = row_like(&mut o, rows[0], &off);
        rows.iter_mut().skip(1).step_by(2).for_each(|row| *row = plain);
        set_rows(&mut o, &rows);
        let (work, content) = counted(&o);
        assert_eq!(content.matches("<text:list ").count(), n / 2);
        assert!(content.matches("style:family=\"paragraph\"").count() <= 3, "one style for the lines");
        [work.steps_used() + work.order_steps, work.attributes_written, work.bytes_copied, work.scan_bytes, work.attribute_bytes, work.edits]
    };
    let (small, large) = (cut(5_000), cut(20_000));
    for (small, large) in small.into_iter().zip(large) {
        assert!(large <= small * 9 / 2 + 2_000, "{small} then {large} for 4 times the lines");
    }
}

/// Lists as deep as a file that opens holds them (an element 200 deep is the last the reader takes): the innermost line leaves them all, and the line after it goes on at its depth.
#[test]
fn a_line_in_the_deepest_lists_a_file_holds_leaves_them_all() {
    const DEPTH: usize = 90;
    let style = format!(
        "<text:list-style style:name=\"Deep\"><text:list-level-style-bullet text:level=\"{DEPTH}\" text:bullet-char=\"●\"/></text:list-style>"
    );
    let open_lists = format!("<text:list text:style-name=\"Deep\"><text:list-item>{}", "<text:list><text:list-item>".repeat(DEPTH - 1));
    let inner = format!(
        "{open_lists}<text:p>one</text:p></text:list-item><text:list-item><text:p>two</text:p>{}",
        "</text:list-item></text:list>".repeat(DEPTH)
    );
    let mut o = open(&Drawing::a4().auto(STYLES).auto(&style).page(&shape("x", "1cm", &inner)));
    change(&mut o, &[0], &off);
    let short = sketch(&saved(&o));
    assert_eq!(short.matches("one;").count() + short.matches("two;").count(), 2);
    assert!(short.starts_with("one;{Deep ("), "{short}");
    assert_eq!(short.matches('{').count(), DEPTH, "{short}");
}

// ------------------------------------------------------------------------------------------------------------------------------------ random lists and edits

/// A list of random items, `next` numbering the lines, the bookmarks and the notes in it: lines, lists in items, headers, items with nothing in them, and what other programs put between.
fn random_list(rng: &mut SplitMix, depth: usize, next: &mut usize) -> String {
    let mut items = String::new();
    for _ in 0..=rng.below(3) {
        let header = rng.below(8) == 0;
        let mut inside = String::new();
        for _ in 0..rng.below(3) + usize::from(rng.below(6) > 0) {
            *next += 1;
            inside.push_str(&match rng.below(8) {
                0 | 1 if depth < 3 => random_list(rng, depth + 1, next),
                2 => format!(r#"<x:note xmlns:x="urn:example:notes" x:of="{next}"/>"#),
                3 => format!(r#"<text:p text:style-name="P1">line{next}<text:bookmark text:name="M{next}"/></text:p>"#),
                _ => format!("<text:p>line{next}</text:p>"),
            });
        }
        let kind = if header { "list-header" } else { "list-item" };
        items.push_str(&format!("<text:{kind}>{inside}</text:{kind}>"));
        if rng.below(6) == 0 {
            *next += 1;
            items.push_str(&format!(r#"<x:note xmlns:x="urn:example:notes" x:of="{next}"/>"#));
        }
    }
    let style =
        [" text:style-name=\"L1\"", " text:style-name=\"L1\"", " text:style-name=\"Stated\"", " text:style-name=\"Numbers\"", ""][rng.below(5)];
    let style = if depth == 1 && style.is_empty() { " text:style-name=\"L1\"" } else { style };
    format!("<text:list{style}>{items}</text:list>")
}

/// One to five random edits of a text of random lists and lines, made in one save: the file reads as the window shows it, line by line, what stood between the lines is in it once, and a second save is
/// no edit. Gives whether anything was saved.
fn random_edit(seed: u64) -> bool {
    let indented = |row: &mut Row| set(row, "IndLeft", 0.5);
    let round = |row: &mut Row| set(row, "Bullet", 1.0);
    let changes: [&dyn Fn(&mut Row); 5] = [&off, &square, &centre, &indented, &round];
    let rng = &mut SplitMix(seed);
    let mut next = 0;
    let parts = (0..=rng.below(3)).map(|k| if rng.below(3) == 0 { format!("<text:p>plain{k}</text:p>") } else { random_list(rng, 1, &mut next) });
    let inner = parts.collect::<Vec<String>>().concat();
    if !inner.contains("<text:p") {
        return false;
    }
    let mut o = opened(&inner);
    let mut said: Vec<String> = Vec::new();
    for n in 0..=rng.below(4) {
        let count = rows_of(&o).len();
        let line = rng.below(count);
        match rng.below(6) {
            0 => {
                let (row, at) = (rows_of(&o)[line], line + rng.below(2));
                put(&mut o, at, &format!("new{n}"), row);
                said.push(format!("put at {at} with the row of {line}"));
            }
            1 if count > 1 => {
                take_out(&mut o, &[line]);
                said.push(format!("take out {line}"));
            }
            _ => {
                let (which, last) = (rng.below(changes.len()), line + rng.below(3));
                let lines: Vec<usize> = (line..=last.min(count - 1)).collect();
                change(&mut o, &lines, changes[which]);
                said.push(format!("change {which} on {lines:?}"));
            }
        }
    }
    let told = || format!("seed {seed}: {inner}\n  {said:?}");
    let first = match real(&o.doc, &o.bytes, &o.index) {
        // The bookmark of a line taken out goes to the next, which is refused where one of the two names a style and the other none.
        Err(WriteError::Unsupported(words)) if words.starts_with("a zero-width element put in a paragraph where") => return false,
        saved => saved.unwrap_or_else(|e| panic!("{}: refused: {e}", told())),
    };
    let content = part(&first.bytes, "content.xml");
    assert_eq!(lines(&open_bytes(first.bytes.clone()).doc), lines(&o.doc), "{}\n{}", told(), sketch(&content));
    assert_eq!(content.matches("<x:note ").count(), inner.matches("<x:note ").count(), "{}\n{}", told(), sketch(&content));
    let again = real(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("{}: a second save: {e}", told()));
    assert!(!again.edited && again.bytes == first.bytes, "a second save is an edit: {}\n{}", told(), sketch(&content));
    first.edited
}

#[test]
fn a_random_edit_of_random_lists_reads_as_it_was_shown() {
    let made = (0..400).filter(|seed| random_edit(*seed)).count();
    assert!(made > 250, "{made} edits were saved");
}
