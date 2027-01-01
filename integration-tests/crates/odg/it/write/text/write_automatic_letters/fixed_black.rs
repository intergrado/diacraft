//! A save that replaces the generator keeps the black letters it prescribed.

use diacraft_doc::Value;
use diacraft_odg::Written;

use crate::read::styles::automatic_letters::{assert_fixed_black, default_graphic_text, diacraft_letters};
use crate::read::text::read_old_program_words::{flat, one_line, style};
use crate::support::drawing::{only, row_cell};
use crate::write::plan::write_core::{Open, move_by, open, open_bytes, part};
use crate::write::text::write_automatic_letters::save;

const GENERATOR: &str = "DiaCraft/0.3.0";
const BLACK: &str = r##"fo:color="#000000""##;
const GRAPHIC: &str = r#"<style:default-style style:family="graphic""#;

fn edit_and_save(o: &mut Open) -> Written {
    let id = crate::write::text::write_runs::id_of(&o.doc);
    move_by(&mut o.doc, 0, id, 1.0, 0.5);
    let saved = save(o);
    assert!(saved.edited);
    saved
}

fn assert_default_black(styles: &str) {
    let default = styles.split_once(GRAPHIC).and_then(|(_, rest)| rest.split_once("</style:default-style>")).map(|(style, _)| style);
    assert!(default.is_some_and(|style| style.contains(BLACK)), "{styles}");
    assert_eq!(styles.matches(BLACK).count(), 1, "{styles}");
}

#[test]
fn saving_diacraft_letters_without_an_edit_keeps_the_file_bytes() {
    let made = diacraft_letters(Some(GENERATOR), &default_graphic_text(""), r#"fo:font-weight="bold""#);
    for o in [open(&made), open_bytes(flat(&made, GENERATOR))] {
        let written = save(&o);
        assert!(!written.edited && written.bytes == o.bytes);
    }
}

#[test]
fn an_edited_save_states_black_once_for_diacraft_letters() {
    let default = default_graphic_text(r#"fo:font-size="12pt" loext:opacity="0%""#);
    let made = diacraft_letters(Some(GENERATOR), &default, r#"fo:font-weight="bold""#);
    let mut o = open(&made);
    let transparency =
        |o: &Open| row_cell(only(&o.doc), "Character", None, 1, "ColorTrans").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let saved = edit_and_save(&mut o);
    let styles = part(&saved.bytes, "styles.xml");
    assert_default_black(&styles);
    assert!(part(&saved.bytes, "meta.xml").contains(concat!("<meta:generator>DiaCraft/", env!("CARGO_PKG_VERSION"), "</meta:generator>")));
    let back = open_bytes(saved.bytes.clone());
    assert_fixed_black(&back.doc);
    assert_eq!((transparency(&o), transparency(&back)), (Some(1.0), Some(1.0)));
    o.bytes = saved.bytes;
    o.index = saved.index;
    let again = edit_and_save(&mut o);
    assert_eq!(part(&again.bytes, "styles.xml"), styles);
}

#[test]
fn an_edited_save_keeps_a_stated_colour_for_diacraft_letters() {
    for attrs in [r#"style:use-window-font-color="true""#, r##"fo:color="#202040""##] {
        let made = diacraft_letters(Some(GENERATOR), &default_graphic_text(attrs), r#"fo:font-weight="bold""#);
        let saved = edit_and_save(&mut open(&made));
        assert_eq!(part(&saved.bytes, "styles.xml"), made.styles_xml());
        let saved = edit_and_save(&mut open_bytes(flat(&made, GENERATOR)));
        let written = std::str::from_utf8(&saved.bytes).unwrap();
        assert!(written.contains(&default_graphic_text(attrs)) && !written.contains(BLACK), "{written}");
    }
}

#[test]
fn an_edited_save_supplies_a_default_style_for_diacraft_letters() {
    let mut made = diacraft_letters(Some(GENERATOR), "", r#"fo:font-weight="bold""#);
    made.common.push_str(r#"<style:style style:name="standard" style:family="graphic"/>"#);
    made.auto.push_str(&style(r#" style:parent-style-name="standard""#, ""));
    made.pages = made
        .pages
        .replace(r#"draw:name="x""#, r#"draw:name="x" draw:style-name="gr1""#)
        .replace("ab<", "Alpha beta gamma delta epsilon zeta eta theta iota <");
    let mut o = open(&made);
    assert!(one_line(&o.doc));
    let saved = edit_and_save(&mut o);
    assert_default_black(&part(&saved.bytes, "styles.xml"));
    let back = open_bytes(saved.bytes);
    assert_fixed_black(&back.doc);
    assert!(one_line(&back.doc));

    made.no_styles = true;
    let saved = edit_and_save(&mut open(&made));
    assert_default_black(&part(&saved.bytes, "styles.xml"));
    assert_fixed_black(&open_bytes(saved.bytes).doc);
}

#[test]
fn an_edited_flat_save_states_black_for_diacraft_letters() {
    for default_style in [default_graphic_text(""), String::new()] {
        let made = diacraft_letters(Some(GENERATOR), &default_style, r#"fo:font-weight="bold""#);
        let bytes = flat(&made, GENERATOR);
        let text = String::from_utf8(bytes).unwrap().replace("<office:styles></office:styles>", "");
        let saved = edit_and_save(&mut open_bytes(text.into_bytes()));
        assert_default_black(std::str::from_utf8(&saved.bytes).unwrap());
        assert_fixed_black(&open_bytes(saved.bytes).doc);
    }
}
