//! A yes-or-no value written as words: through a picture of numbers it is 1 or 0, through any other it is TRUE or FALSE. The places that
//! write it: a field of a shape's text, a data callout, a data graphic, a report, and a field of a file that is opened.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SectionKey, Shape, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::stencil::synthetic::reports;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, shown_words};
use crate::stencil::store::stencil_extras::shown_text;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The two truths as `shapedata.set` takes them, each with what a picture of numbers and what a picture of text show.
const TRUTHS: [(&str, &str, &str); 2] = [("yes", "1", "TRUE"), ("no", "0", "FALSE")];

/// A rectangle with one Shape Data row, Pass, of the type Boolean, holding `value`.
fn passed(s: &mut Session, value: &str) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 3.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Pass", "name": "Pass", "type": "boolean", "value": value}]}));
    id
}

fn judge(s: &mut Session, id: u32, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": "Pass", "value": value}));
}

/// The answer of `text.insert_field` for the row Pass through `format`, or through the default one for none.
fn insert(s: &mut Session, id: u32, format: Option<&str>) -> Json {
    let mut params = json!({"id": id, "category": "shape_data", "field": "Pass"});
    if let (Some(map), Some(format)) = (params.as_object_mut(), format) {
        map.insert("format".to_owned(), json!(format));
    }
    run(s, "text.insert_field", params)
}

#[test]
fn a_field_of_a_boolean_row_reads_1_or_0_through_a_picture_of_numbers_and_true_or_false_through_any_other() {
    let mut s = blank_session();
    for (value, number, word) in TRUTHS {
        for (format, expected) in [(Some("esc(0)"), number), (Some("0"), number), (Some("@"), word), (None, word)] {
            let id = passed(&mut s, value);
            let made = insert(&mut s, id, format);
            assert_eq!(made["shown"], expected, "{value} through {format:?}");
            assert_eq!(shown_words(&s, id), expected, "{value} through {format:?}");
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn a_field_of_a_boolean_row_keeps_its_words_through_a_change_of_the_data_update_fields_and_a_move() {
    for (format, column) in [("esc(0)", 1usize), ("@", 2)] {
        let mut s = blank_session();
        let id = passed(&mut s, "yes");
        insert(&mut s, id, Some(format));
        for (value, number, word) in [TRUTHS[1], TRUTHS[0]] {
            let expected = if column == 1 { number } else { word };
            judge(&mut s, id, value);
            assert_eq!(shown_words(&s, id), expected, "{format}: after the change");
            run(&mut s, "text.update_fields", json!({"id": id}));
            assert_eq!(shown_words(&s, id), expected, "{format}: after Update Fields");
            run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
            assert_eq!(shown_words(&s, id), expected, "{format}: after a move");
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_custom_formula_that_gives_yes_or_no_reads_as_a_boolean_row_does() {
    let mut s = blank_session();
    for (formula, number, word) in [("Width>0 in", "1", "TRUE"), ("Width<0 in", "0", "FALSE")] {
        for (format, expected) in [(Some("esc(0)"), number), (None, word)] {
            let id = drop_shape(&mut s, "rectangle", 3.0, 3.0);
            let mut params = json!({"id": id, "category": "custom", "formula": formula});
            if let (Some(map), Some(format)) = (params.as_object_mut(), format) {
                map.insert("format".to_owned(), json!(format));
            }
            run(&mut s, "text.insert_field", params);
            assert_eq!(shown_words(&s, id), expected, "{formula} through {format:?}");
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn a_data_callout_shows_true_or_false_of_a_boolean_row() {
    let mut s = blank_session();
    let id = passed(&mut s, "yes");
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    let made = run(&mut s, "shape.drop", json!({"master": "callouts.custom-callout-1", "page": page, "x": 6.0, "y": 6.0}));
    let callout = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "callout.attach", json!({"id": callout, "target": id}));
    run(&mut s, "callout.fields", json!({"id": callout, "rows": ["Pass"]}));
    assert_eq!(shown_text(&s, callout), "Pass: TRUE");
    judge(&mut s, id, "no");
    assert_eq!(shown_text(&s, callout), "Pass: FALSE");
    run(&mut s, "callout.fields", json!({"id": callout, "rows": ["Pass"], "labels": false}));
    assert_eq!(shown_text(&s, callout), "FALSE");
    check_session(&s).unwrap();
}

/// The words of every shape that stands in shape `id`, which its data graphic draws.
fn graphic_words(s: &Session, id: u32) -> String {
    fn gather(shape: &Shape, out: &mut String) {
        for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
            match part {
                TextPart::Chars(c) => out.push_str(c),
                TextPart::Fld { text, .. } => out.push_str(text),
                _ => {}
            }
        }
        shape.children.iter().for_each(|c| gather(c, out));
    }
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let mut out = String::new();
    doc(s).shape(&at).unwrap().children.iter().for_each(|c| gather(c, &mut out));
    out
}

#[test]
fn a_text_item_of_a_data_graphic_shows_true_or_false_of_a_boolean_row() {
    let mut s = blank_session();
    let id = passed(&mut s, "yes");
    run(&mut s, "data_graphic.define", json!({"name": "Said", "items": [{"type": "text", "field": "{Pass}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Said", "ids": [id]}));
    let said = graphic_words(&s, id);
    assert!(said.contains("TRUE") && !said.contains("FALSE"), "{said:?}");
    judge(&mut s, id, "no");
    let said = graphic_words(&s, id);
    assert!(said.contains("FALSE") && !said.contains("TRUE"), "{said:?}");
    check_session(&s).unwrap();
}

/// The icon that the data graphic of shape `id` shows: the Display Icon row of its drawing.
fn icon_of(s: &Session, id: u32) -> String {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let host = doc(s).shape(&at).unwrap();
    host.children
        .iter()
        .flat_map(|member| member.children.iter())
        .find_map(|c| {
            let row = c.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name("DisplayIcon"))?;
            row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_owned())
        })
        .expect("a drawing with a Display Icon row")
}

fn fill_of(s: &Session, id: u32) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct("FillForegnd"))
        .and_then(|r| r.value.cell.and_then(|c| c.value.clone()))
        .map(|v| v.text().to_ascii_lowercase())
        .unwrap_or_default()
}

#[test]
fn the_conditions_of_a_data_graphic_take_a_boolean_row_as_true_or_false() {
    let mut s = blank_session();
    let id = passed(&mut s, "yes");
    let unused = json!({"operator": "not_used"});
    let equals = |value: bool| json!({"operator": "equals", "operands": [value]});
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Judged", "items": [
            {"type": "icon_set", "field": "{Pass}", "style": "Status icons", "rules": [equals(true), equals(false), unused, unused, unused]},
            {"type": "color_by_value", "field": "{Pass}", "assignments": [{"value": true, "fill": "#00ff00"}, {"value": false, "fill": "#ff0000"}]}
        ]}),
    );
    run(&mut s, "data_graphic.apply", json!({"graphic": "Judged", "ids": [id]}));
    assert_eq!((icon_of(&s, id), fill_of(&s, id)), ("1".to_owned(), "#00ff00".to_owned()));
    judge(&mut s, id, "no");
    assert_eq!((icon_of(&s, id), fill_of(&s, id)), ("2".to_owned(), "#ff0000".to_owned()));
    check_session(&s).unwrap();
}

#[test]
fn a_report_shows_true_or_false_of_a_boolean_row() {
    let _held = reports::install();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    let made = run(&mut s, "shape.drop", json!({"master": reports::DOOR, "page": page, "x": 2.0, "y": 2.0}));
    let door = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "sheet.set_cell", json!({"id": door, "cell": "Prop.FireRating.Type", "formula": "3"}));
    for (formula, word) in [("TRUE", "TRUE"), ("FALSE", "FALSE")] {
        run(&mut s, "sheet.set_cell", json!({"id": door, "cell": "Prop.FireRating", "formula": formula}));
        let answer = run(&mut s, "report.run", json!({"report": "door-schedule"}));
        let column = answer["columns"].as_array().unwrap().iter().position(|c| c["key"] == "fire_rating").unwrap();
        assert_eq!(answer["rows"][0][column], word, "{answer}");
    }
}

/// A file of another program: a Boolean row that holds TRUE, and a field of it through a picture of numbers, one through a picture of text, and one that
/// was saved showing nothing.
fn file() -> Vec<u8> {
    let field = |ix: u32, format: &str| {
        format!(r#"<Row IX="{ix}"><Cell N="Value" V="1" U="BOOL" F="Prop.Pass"/><Cell N="Format" V="{format}" U="STR"/><Cell N="Type" V="0"/></Row>"#)
    };
    let inner = format!(
        r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Section N="Property"><Row N="Pass"><Cell N="Label" V="Pass" U="STR"/><Cell N="Type" V="3"/><Cell N="Value" V="1" U="BOOL"/></Row></Section><Section N="Field">{}{}{}</Section><Text><fld IX="0">1</fld>|<fld IX="1">TRUE</fld>|<fld IX="2"></fld>|</Text>"#,
        field(0, "esc(0)"),
        field(1, "@"),
        field(2, "esc(0)")
    );
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape_with(1, r#" Type="Shape""#, &inner))).build()
}

#[test]
fn a_field_of_an_opened_file_keeps_its_words_and_one_that_stands_empty_takes_its_value() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("truths.vsdx", &file())}));
    assert_eq!(shown_words(&s, 1), "1|TRUE||", "opening changes no text");
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(shown_words(&s, 1), "1|TRUE|1|", "after Update Fields");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 0.5, "dy": 0.0}));
    assert_eq!(shown_words(&s, 1), "1|TRUE|1|", "after a move");
    check_session(&s).unwrap();
}

/// A file of a master whose field was saved showing 1 for TRUE, an instance that holds FALSE in the field's row of its own, and one that holds no row.
fn inherited() -> Vec<u8> {
    let row = |value: &str| {
        format!(
            r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="{value}" U="BOOL"/><Cell N="Format" V="esc(0)" U="STR"/><Cell N="Type" V="0"/></Row></Section>"#
        )
    };
    let master = format!(
        r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>{}<Text><fld IX="0">1</fld></Text>"#,
        row("1")
    );
    let own = format!(r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="5"/>{}"#, row("0"));
    let instances = format!(
        "{}{}",
        shape_with(1, r#" Type="Shape" Master="2""#, &own),
        shape_with(2, r#" Type="Shape" Master="2""#, r#"<Cell N="PinX" V="6"/>"#)
    );
    VsdxBuilder::new()
        .master(MasterSpec::new(2, "Judged").shapes(&shape_with(5, r#" Type="Shape""#, &master)))
        .page(PageSpec::new(1, "P").shapes(&instances))
        .build()
}

#[test]
fn an_inherited_text_shows_the_truth_its_instance_holds() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("inherited.vsdx", &inherited())}));
    assert_eq!((shown_words(&s, 1), shown_words(&s, 2)), ("0".to_owned(), "1".to_owned()));
}
