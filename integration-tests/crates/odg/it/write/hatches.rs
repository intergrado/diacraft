//! A hatch of another program, saved again: the file keeps its own hatch while the fill is as it was, and a change of the fill takes the place of the hatch.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, cell, formula, num, shape, text};
use crate::write::plan::write_core::{Open, open, open_bytes, part, set_num, shape_mut};

const COMMON: &str = r##"<draw:hatch draw:name="H1" draw:style="single" draw:color="#000000" draw:distance="0.2cm" draw:rotation="900"/><draw:hatch draw:name="H2" draw:style="double" draw:color="#c00000" draw:distance="0.2cm" draw:rotation="450"/>"##;

const AUTO: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" draw:fill="hatch" draw:fill-hatch-name="H1"/></style:style><style:style style:name="gr3" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:fill="hatch" draw:fill-color="#ffff00" draw:fill-hatch-name="H2" draw:fill-hatch-solid="true"/></style:style>"##;

fn drawing() -> Open {
    let body: String = [("gr1", "1cm"), ("gr3", "6cm")]
        .iter()
        .map(|(style, x)| format!(r#"<draw:rect draw:style-name="{style}" svg:width="4cm" svg:height="4cm" svg:x="{x}" svg:y="1cm"/>"#))
        .collect();
    open(&Drawing::a4().common(COMMON).auto(AUTO).page(&body))
}

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).expect("a save")
}

fn set_text(o: &mut Open, at: usize, name: &str, value: &str) {
    let id = shape(&o.doc, 0, at).id;
    let s = shape_mut(&mut o.doc, 0, id);
    Arc::make_mut(&mut s.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
}

fn number(o: &Open, at: usize, name: &str) -> f64 {
    num(cell(shape(&o.doc, 0, at), name))
}

fn colour<'a>(o: &'a Open, at: usize, name: &str) -> &'a str {
    text(cell(shape(&o.doc, 0, at), name))
}

#[test]
fn a_save_without_a_change_keeps_hatches_byte_for_byte() {
    let o = drawing();
    assert_eq!(save(&o).bytes, o.bytes);
}

#[test]
fn a_change_of_the_line_keeps_the_hatch() {
    let mut o = drawing();
    let id = shape(&o.doc, 0, 0).id;
    set_num(shape_mut(&mut o.doc, 0, id), "LineWeight", 0.05);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r#"draw:fill-hatch-name="H1""#) && !content.contains(r##"draw:fill-color="#000000""##), "{content}");
    let back = open_bytes(saved.bytes);
    assert_eq!((number(&back, 0, "FillPattern"), colour(&back, 0, "FillForegnd")), (7.0, "#000000"));
    assert_eq!(number(&back, 0, "FillBkgndTrans"), 1.0);
}

#[test]
fn a_new_colour_of_the_fill_takes_the_place_of_the_hatch() {
    let mut o = drawing();
    set_text(&mut o, 0, "FillForegnd", "#336699");
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r##"draw:fill-color="#336699""##), "{content}");
    assert!(!content.contains(r#"draw:fill-hatch-name="H1""#), "{content}");
    let back = open_bytes(saved.bytes);
    assert_eq!((number(&back, 0, "FillPattern"), colour(&back, 0, "FillForegnd")), (7.0, "#336699"));
    assert_eq!(number(&back, 0, "FillBkgndTrans"), 1.0);
}

/// A theme's colour that was never worked out holds the word for the theme's value, which no attribute says: the save goes through, with the cell in DiaCraft's data.
#[test]
fn a_colour_of_the_theme_with_no_value_takes_the_place_of_the_hatch() {
    let mut o = drawing();
    let id = shape(&o.doc, 0, 0).id;
    let themed = Cell::read(Some("THEMEVAL()"), Some("Themed"), None, None, &mut 1_000);
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).cells.insert(CellName::new("FillForegnd"), themed);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(!content.contains(r#"draw:fill-hatch-name="H1""#) && !content.contains(r#"draw:fill-color="Themed""#), "{content}");
    let back = open_bytes(saved.bytes);
    assert_eq!(formula(cell(shape(&back.doc, 0, 0), "FillForegnd")), Some("THEMEVAL()"));
}

#[test]
fn a_solid_or_an_empty_fill_takes_the_place_of_the_hatch() {
    for (pattern, fill) in [(1.0, "solid"), (0.0, "none")] {
        let mut o = drawing();
        let id = shape(&o.doc, 0, 1).id;
        set_num(shape_mut(&mut o.doc, 0, id), "FillPattern", pattern);
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        assert!(content.contains(&format!(r#"draw:fill="{fill}""#)), "{content}");
        assert!(!content.contains(r#"draw:fill-hatch-name="H2""#), "{content}");
        let back = open_bytes(saved.bytes);
        assert_eq!(number(&back, 1, "FillPattern"), pattern);
        assert_eq!(colour(&back, 1, "FillForegnd"), "#C00000");
    }
}

#[test]
fn a_new_file_from_the_drawing_writes_the_hatch_and_its_ground() {
    let o = drawing();
    let saved = write_with(&o.doc, None, &WriteOptions::default()).expect("a save");
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r#"draw:fill-hatch-name="H1""#) && content.contains(r#"draw:fill-hatch-name="H2""#), "{content}");
    assert!(content.contains(r##"draw:fill-color="#ffff00""##) && !content.contains(r##"draw:fill-color="#000000""##), "{content}");
    let styles = part(&saved.bytes, "styles.xml");
    assert!(styles.contains(r#"draw:name="H1""#) && styles.contains(r#"draw:name="H2""#), "{styles}");
    let back = open_bytes(saved.bytes);
    assert_eq!((number(&back, 0, "FillPattern"), colour(&back, 0, "FillForegnd")), (7.0, "#000000"));
    assert_eq!((number(&back, 1, "FillPattern"), colour(&back, 1, "FillForegnd"), colour(&back, 1, "FillBkgnd")), (4.0, "#C00000", "#FFFF00"));
}
