//! A bulleted line that a save writes: its label placed by widths and its size in per cent, as LibreOffice Draw sets both, and a line of a list that a file
//! places by widths, edited.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, TextPart, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, part, real, shape_mut};
use crate::write::shapes::write_new::push_shape;
use crate::write::text::write_runs::{chars, id_of, set_parts, set_row, shape, the_shape};

/// A list as DiaCraft 0.3.0 wrote one: its indents said by its label alignment, and no widths.
const ALIGNED: &str = r#"<text:list-style style:name="L3"><text:list-level-style-bullet text:level="1" text:bullet-char="•"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:text-indent="-0.762cm" fo:margin-left="0.762cm"></style:list-level-label-alignment></style:list-level-properties></text:list-level-style-bullet></text:list-style>"#;

const STYLES: &str = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.5cm"/></style:style><text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•"><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/><style:text-properties fo:font-size="45%"/></text:list-level-style-bullet><text:list-level-style-bullet text:level="2" text:bullet-char="○"/></text:list-style>"#;

/// Three items of the list `L1`, each in the paragraph style with a margin.
const THREE: &str = r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="P1">one</text:p></text:list-item><text:list-item><text:p text:style-name="P1">two</text:p></text:list-item><text:list-item><text:p text:style-name="P1">three</text:p></text:list-item></text:list>"#;

/// The cells of a line that say where its bullet stands and how large it is, with the values of a row that says nothing: the bullet, the two indents, the gap (0 stands for the next stop) and the
/// size (-1 stands for the letters').
const CELLS: [(&str, f64); 5] = [("Bullet", 0.0), ("IndLeft", 0.0), ("IndFirst", 0.0), ("TextPosAfterBullet", 0.0), ("BulletFontSize", -1.0)];

fn opened(inner: &str) -> Open {
    open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)))
}

fn number(row: Option<&Row>, name: &str) -> Option<f64> {
    row?.cells.get(name)?.value.as_ref()?.number()
}

/// For each line of the shape's text, the row it is on.
fn rows_of_lines(shape: &Shape) -> Vec<u32> {
    let mut at = 0;
    let mut out = vec![None];
    for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Pp(ix) => {
                at = *ix;
                *out.last_mut().unwrap() = Some(at);
            }
            TextPart::Chars(c) => (0..c.matches('\n').count()).for_each(|_| out.push(Some(at))),
            _ => {}
        }
    }
    out.into_iter().map(Option::unwrap_or_default).collect()
}

/// The gap that the words of a first line have where the row states none: to the next stop right of the bullet's start, a multiple of the tab distance `tab` or `left`.
fn gap_of_the_stops(left: f64, first: f64, tab: f64) -> f64 {
    let start = left + first;
    let multiple = (((start + 1e-9) / tab).floor() + 1.0) * tab;
    let stop = if left > start + 1e-9 { multiple.min(left) } else { multiple };
    stop - start
}

/// Where each line's bullet stands, by its row's cells: a gap that the stops give stands for no cell.
fn places_of(shape: &Shape) -> Vec<[f64; 5]> {
    let tab = shape.sheet.cells.get("DefaultTabStop").and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(0.5);
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Paragraph");
    rows_of_lines(shape)
        .into_iter()
        .map(|ix| {
            let row = section.and_then(|s| s.rows.iter().find(|r| r.ix == Some(ix))).map(|r| &**r);
            let of_the_stops = gap_of_the_stops(number(row, "IndLeft").unwrap_or(0.0), number(row, "IndFirst").unwrap_or(0.0), tab);
            CELLS.map(|(name, default)| {
                let value = number(row, name).unwrap_or(default);
                if name == "TextPosAfterBullet" && value > 0.0 && (value - of_the_stops).abs() < 1e-6 { 0.0 } else { value }
            })
        })
        .collect()
}

#[track_caller]
fn assert_same_places(model: &[[f64; 5]], bytes: &[u8]) {
    let (doc, _) = read(bytes, &Limits::default()).unwrap();
    let again = places_of(the_shape(&doc));
    let content = part(bytes, "content.xml");
    assert_eq!(model.len(), again.len(), "{content}");
    for (at, (model, again)) in model.iter().zip(&again).enumerate() {
        for ((name, _), (a, b)) in CELLS.iter().zip(model.iter().zip(again)) {
            assert!((a - b).abs() < 1e-6, "line {at}, {name}: {a} in the drawing and {b} in the file: {content}");
        }
    }
}

/// Saves the drawing: an edit, and saved again no edit and the same bytes. Gives the content part and the file's lines.
#[track_caller]
fn saved(o: &Open) -> String {
    let first = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save was refused: {e}"));
    assert!(first.edited);
    let again = real(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("the second save was refused: {e}"));
    assert!(!again.edited && again.bytes == first.bytes, "the second save is no edit");
    assert_same_places(&places_of(the_shape(&o.doc)), &first.bytes);
    part(&first.bytes, "content.xml")
}

/// A shape of a file that gets a second line, on row 1 with the cells `cells` and the letters of `size` points when it is given.
fn typed(cells: &[(&str, f64)], size: Option<f64>) -> Open {
    let mut o = opened("<text:p>zero</text:p>");
    set_row(&mut o, "Paragraph", 1, cells);
    let mut parts = vec![chars("zero\n"), TextPart::Pp(1)];
    if let Some(points) = size {
        set_row(&mut o, "Character", 1, &[("Size", points / 72.0)]);
        parts.push(TextPart::Cp(1));
    }
    parts.push(chars("item"));
    set_parts(&mut o, parts);
    o
}

/// The list style that the item's list names, and the style of its paragraph.
#[track_caller]
fn styles_of_the_item(content: &str) -> (String, String) {
    let item = content.find("<text:list-item>").unwrap_or_else(|| panic!("no item: {content}"));
    let list = content[..item].rsplit("<text:list ").next().unwrap();
    let list_name = list.split("text:style-name=\"").nth(1).unwrap().split('"').next().unwrap().to_owned();
    let paragraph = content[item..].split("</text:p>").next().unwrap();
    let paragraph_name = paragraph.split("text:style-name=\"").nth(1).map_or_else(String::new, |s| s.split('"').next().unwrap().to_owned());
    let element = |open: &str, close: &str| {
        let from = content.find(open).unwrap_or_else(|| panic!("{open} is not in {content}"));
        let to = content[from..].find(close).unwrap() + from;
        content[from..to].to_owned()
    };
    let list_style = element(&format!("<text:list-style style:name=\"{list_name}\""), "</text:list-style>");
    let paragraph_style =
        if paragraph_name.is_empty() { String::new() } else { element(&format!("<style:style style:name=\"{paragraph_name}\""), "</style:style>") };
    (list_style, paragraph_style)
}

/// The paragraph style of the line whose words are `words`.
#[track_caller]
fn style_of_line<'c>(content: &'c str, words: &str) -> &'c str {
    let end = content.find(&format!(">{words}</text:p>")).unwrap_or_else(|| panic!("no line {words}: {content}"));
    let open = content[..end].rfind("<text:p ").unwrap();
    let name = content[open..end].split("text:style-name=\"").nth(1).unwrap().split('"').next().unwrap();
    let from = content.find(&format!("<style:style style:name=\"{name}\"")).unwrap();
    &content[from..from + content[from..].find("</style:style>").unwrap()]
}

#[track_caller]
fn holds(text: &str, wanted: &[&str]) {
    for wanted in wanted {
        assert!(text.contains(wanted), "{wanted} is not in {text}");
    }
}

#[test]
fn odg_bullets_v116_a_new_bullet_says_its_widths_its_indent_and_its_size() {
    let content = saved(&typed(&[("Bullet", 1.0)], None));
    let (list, paragraph) = styles_of_the_item(&content);
    holds(&list, &[r#"text:space-before="-1.27cm""#, r#"text:min-label-width="1.27cm""#, r#"fo:font-size="100%""#]);
    assert!(!list.contains("list-level-label-alignment"), "{list}");
    holds(&paragraph, &[r#"fo:text-indent="1.27cm""#]);
    assert!(!paragraph.contains("fo:margin-left"), "{paragraph}");
}

#[test]
fn odg_bullets_v116_hanging_indents_are_a_space_of_nothing_and_an_indent_of_nothing() {
    let content = saved(&typed(&[("Bullet", 1.0), ("IndLeft", 0.25), ("IndFirst", -0.25)], None));
    let (list, paragraph) = styles_of_the_item(&content);
    holds(&list, &[r#"text:space-before="0cm""#, r#"text:min-label-width="0.635cm""#]);
    holds(&paragraph, &[r#"fo:text-indent="0cm""#, r#"fo:margin-left="0cm""#]);
}

#[test]
fn odg_bullets_v116_a_size_is_a_percentage() {
    for (share, written) in [(-0.8, "80%"), (-1.0, "100%"), (-4.0, "400%"), (-0.25, "25%")] {
        let content = saved(&typed(&[("Bullet", 1.0), ("BulletFontSize", share)], None));
        let (list, _) = styles_of_the_item(&content);
        holds(&list, &[&format!("fo:font-size=\"{written}\"")]);
    }
}

#[test]
fn odg_bullets_v116_a_size_in_inches_is_its_share_of_the_letters_and_keeps_its_cell() {
    let content = saved(&typed(&[("Bullet", 1.0), ("BulletFontSize", 12.0 / 72.0)], Some(24.0)));
    holds(&styles_of_the_item(&content).0, &[r#"fo:font-size="50%""#]);
}

#[test]
fn odg_bullets_a_share_out_of_the_limits_is_written_as_the_limit_and_keeps_its_cell() {
    for (share, written) in [(-6.0, "400%"), (-0.1, "25%")] {
        let content = saved(&typed(&[("Bullet", 1.0), ("BulletFontSize", share)], None));
        holds(&styles_of_the_item(&content).0, &[&format!("fo:font-size=\"{written}\"")]);
    }
}

#[test]
fn odg_bullets_a_gap_widens_the_label_and_one_that_cannot_be_said_keeps_its_cells() {
    let content = saved(&typed(&[("Bullet", 1.0), ("IndLeft", 0.5), ("IndFirst", -0.5), ("TextPosAfterBullet", 0.5)], None));
    holds(&styles_of_the_item(&content).0, &[r#"text:min-label-width="1.27cm""#, r#"text:space-before="0cm""#]);
    // A first line that hangs by more than two gaps, away from the edge: the file says it as near as it can, and the cells come back.
    saved(&typed(&[("Bullet", 1.0), ("IndLeft", 1.0), ("IndFirst", -0.8)], None));
}

/// The drawing of a file with three items, the line numbered `line` on a row of its own with the cells `cells` changed over it.
fn changed(line: usize, cells: &[(&str, f64)]) -> Open {
    changed_of(opened(THREE), line, cells)
}

/// The drawing `o` of three items, the line numbered `line` on a row of its own with the cells `cells` changed over it.
fn changed_of(mut o: Open, line: usize, cells: &[(&str, f64)]) -> Open {
    let shape_id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, shape_id).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Paragraph").unwrap();
    let section: &mut Section = Arc::make_mut(section);
    let mut row = section.rows.iter().find(|r| r.ix == Some(0)).unwrap().as_ref().clone();
    row.ix = Some(1);
    for (name, value) in cells {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
    }
    section.rows.push(Arc::new(row));
    let parts = the_shape(&o.doc).text.as_ref().unwrap().parts.clone();
    let (mut seen, mut out) = (0, Vec::new());
    for part in parts {
        match part {
            TextPart::Pp(_) => {}
            TextPart::Chars(text) => {
                for (k, piece) in text.split('\n').enumerate() {
                    if k > 0 {
                        seen += 1;
                        out.push(chars("\n"));
                    }
                    out.push(TextPart::Pp(u32::from(seen == line)));
                    out.push(chars(piece));
                }
            }
            other => out.push(other),
        }
    }
    set_parts(&mut o, out);
    o
}

fn lists_in(content: &str) -> usize {
    content.matches("<text:list ").count()
}

#[test]
fn odg_bullets_an_indent_of_a_line_in_a_list_by_widths_is_the_paragraphs() {
    let o = changed(1, &[("IndLeft", 2.7 / 2.54)]);
    let content = saved(&o);
    assert_eq!(lists_in(&content), 1, "{content}");
    holds(&content, &[r#"fo:margin-left="1.5cm""#]);
}

#[test]
fn odg_bullets_another_gap_of_a_line_in_a_list_by_widths_is_a_list_of_its_own() {
    let o = changed(1, &[("TextPosAfterBullet", 0.5)]);
    let content = saved(&o);
    assert_eq!(lists_in(&content), 3, "{content}");
}

#[test]
fn odg_bullets_another_mark_or_size_of_a_line_in_a_list_by_widths_is_a_copy_of_the_list_style() {
    for cells in [&[("Bullet", 3.0)][..], &[("BulletFontSize", -0.8)][..]] {
        let o = changed(1, cells);
        let content = saved(&o);
        assert_eq!(lists_in(&content), 3, "{content}");
    }
}

/// A bullet given the letters' size in a list by widths says it: LibreOffice draws a level that states no size at 45 %.
#[test]
fn odg_bullets_the_letters_size_given_to_a_bullet_of_a_list_by_widths_is_said() {
    let content = saved(&changed(1, &[("BulletFontSize", -1.0)]));
    assert_eq!(lists_in(&content), 3, "{content}");
    holds(&content, &[r#"fo:font-size="100%""#]);
}

/// A changed bullet of a list placed by its label alignment is written by widths, at the letters' size: LibreOffice takes no indent from an alignment.
#[test]
fn odg_bullets_another_mark_of_a_line_in_a_list_by_alignment_is_written_by_widths() {
    let styles = format!("{STYLES}{ALIGNED}");
    let lines = THREE.replace("\"L1\"", "\"L3\"");
    let o = changed_of(open(&Drawing::a4().auto(&styles).page(&shape("x", "1cm", &lines))), 1, &[("Bullet", 3.0)]);
    let content = saved(&o);
    assert_eq!(lists_in(&content), 3, "{content}");
    let copy = content.split("<text:list-style ").find(|style| style.contains("\u{25AA}")).unwrap_or_else(|| panic!("no copy: {content}"));
    let copy = copy.split("</text:list-style>").next().unwrap();
    // The words hang at `IndLeft`, the first stop right of the bullet, so the label reaches it.
    holds(copy, &[r#"text:space-before="0cm""#, r#"text:min-label-width="0.762cm""#, r#"fo:font-size="100%""#]);
    assert!(!copy.contains("label-alignment") && !copy.contains("list-level-position-and-space-mode"), "{copy}");
}

#[test]
fn odg_bullets_a_line_without_edits_of_its_place_stays_as_the_file_has_it() {
    let o = changed(1, &[("HorzAlign", 2.0)]);
    let content = saved(&o);
    assert_eq!(lists_in(&content), 1, "{content}");
    holds(&content, &[r#"text:space-before="0.3cm" text:min-label-width="0.9cm""#]);
}

/// A copy of a shape is written from the drawing, and so is a line typed after it.
#[test]
fn odg_bullets_a_copy_of_a_shape_with_a_list_by_widths_stands_where_it_stood() {
    let o = opened(THREE);
    let mut doc = o.doc.clone();
    let mut copy = the_shape(&o.doc).clone();
    let used = doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).max().unwrap();
    copy.id = used.max(o.index.next_id(0).unwrap()) + 1;
    (copy.name, copy.name_u) = (Some(Arc::from("copy")), Some(Arc::from("copy")));
    let text = Arc::make_mut(copy.text.as_mut().unwrap());
    text.parts.push(chars("\nfour"));
    push_shape(&mut doc, copy.clone());

    let done = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save was refused: {e}"));
    let (again, _) = read(&done.bytes, &Limits::default()).unwrap();
    let written = again.pages.get(0).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some("copy")).unwrap();
    let content = part(&done.bytes, "content.xml");
    let (model, file) = (places_of(&copy), places_of(written));
    assert_eq!(model.len(), file.len(), "{content}");
    for (at, (model, file)) in model.iter().zip(&file).enumerate() {
        for ((name, _), (a, b)) in CELLS.iter().zip(model.iter().zip(file)) {
            assert!((a - b).abs() < 1e-6, "line {at}, {name}: {a} in the drawing and {b} in the file: {content}");
        }
    }
}

/// A drawing written with no file under it puts each line in a list placed by widths, and the line's paragraph says what the level of the list does not: here a first line that hangs by less than the gap.
#[test]
fn odg_bullets_a_list_by_widths_written_anew_keeps_the_place_of_each_line() {
    let o = changed(1, &[("IndLeft", 2.7 / 2.54), ("IndFirst", -0.5 / 2.54)]);
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save was refused: {e}"));
    assert_same_places(&places_of(the_shape(&o.doc)), &written.bytes);
    let content = part(&written.bytes, "content.xml");
    let indent = style_of_line(&content, "two").split("fo:text-indent=\"").nth(1).unwrap_or_else(|| panic!("no indent: {content}"));
    let indent = indent.split('"').next().unwrap();
    let centimetres: f64 = indent.strip_suffix("cm").unwrap_or_else(|| panic!("not in cm: {indent}")).parse().unwrap();
    assert!((centimetres - 0.4).abs() < 1e-3, "{indent}: {content}");
}

/// A new list whose row holds a share of the letters is written by widths, the only placing that says it. The row says its alignment and its line spacing, so that no data of DiaCraft's holds it.
#[test]
fn odg_bullets_a_new_bullet_with_a_share_keeps_its_size() {
    saved(&typed(&[("Bullet", 1.0), ("HorzAlign", 0.0), ("SpLine", -1.0), ("BulletFontSize", -0.8)], None));
}

/// What a list style does not give back rides in DiaCraft's data: a size that LibreOffice does not draw, and indents that no widths say.
#[test]
fn odg_bullets_what_no_list_gives_back_is_kept_for_the_drawing() {
    for [size, left, first] in [[-5.0, 0.0, 0.0], [-0.1, 0.0, 0.0], [-0.8, 0.0, -0.25], [-0.8, 2.0, -0.75]] {
        let row = [("Bullet", 1.0), ("HorzAlign", 0.0), ("SpLine", -1.0), ("BulletFontSize", size), ("IndLeft", left), ("IndFirst", first)];
        saved(&typed(&row, None));
    }
}

/// The number that the list style's attribute `name` gives, in centimetres.
#[track_caller]
fn centimetres(list: &str, name: &str) -> f64 {
    let value = list.split(&format!("{name}=\"")).nth(1).unwrap_or_else(|| panic!("no {name}: {list}"));
    let value = value.split('"').next().unwrap();
    value.strip_suffix("cm").unwrap_or_else(|| panic!("not in cm: {value}")).parse().unwrap()
}

/// The widths of a new list say the distance that the words of the first line really have, so that another program draws them where DiaCraft does.
#[test]
fn odg_bullets_bul_r4_the_widths_say_the_distance_the_words_have() {
    // `IndFirst`, `IndLeft`, `DefaultTabStop`, `TextPosAfterBullet` and the distance from the bullet's start to the words.
    let rows: [(f64, f64, f64, Option<f64>, f64); 11] = [
        (0.0, 0.0, 0.5, None, 0.5),
        (0.0, 0.0, 0.3, None, 0.3),
        (0.1, 0.0, 0.5, None, 0.4),
        (-0.1, 0.5, 0.5, None, 0.1),
        (-0.4, 0.5, 0.5, None, 0.4),
        (0.0, 0.3, 0.5, None, 0.2),
        (-0.25, 0.25, 0.5, None, 0.25),
        (0.0, 0.0, 0.5, Some(-0.3), 0.5),
        (0.0, 0.0, 0.5, Some(0.25), 0.25),
        (0.0, 0.0, 0.5, Some(0.1), 0.1),
        (0.0, 0.0, 0.5, Some(0.5), 0.5),
    ];
    for (first, left, tab, after, gap) in rows {
        let mut cells = vec![("Bullet", 1.0), ("IndLeft", left), ("IndFirst", first)];
        cells.extend(after.map(|value| ("TextPosAfterBullet", value)));
        let mut o = typed(&cells, None);
        let id = id_of(&o.doc);
        let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
        sheet.cells.insert(CellName::new("DefaultTabStop"), Cell::constant(Value::from_number(tab).unwrap()));
        let (list, _) = styles_of_the_item(&saved(&o));
        let width = centimetres(&list, "text:min-label-width");
        assert!((width - gap * 2.54).abs() < 1e-3, "({first}, {left}, {tab}, {after:?}): {width} cm, wanted {} cm: {list}", gap * 2.54);
    }
}
