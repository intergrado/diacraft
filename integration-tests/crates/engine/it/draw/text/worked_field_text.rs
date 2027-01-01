//! Every reader of the text a shape inherits from its master shows what the picture shows: a field whose value
//! follows a call that answers for the shape is worked out for it, in the editor, Find, a report, Copy as Text and the commands that give the shape a text of its own. A field of the shape's own
//! text is read as saved. The drawings are built in code and the clock is the test's.

use diacraft_doc::{Document, Owner, RowKey, SectionKey, ShapeRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::{self, Worked};
use diacraft_engine::draw::{shown_parts_with, shown_text_view};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::shapeops::shapeops::made;
use crate::run;
use crate::stencil::store::stencil_open::{Dir, LOOK, box_cells};
use crate::support::gauge::{NOW_TEXT, core, gauge_file, gauge_ids, gauges_file, session};

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

/// The drawing `bytes`, written in `dir` and opened.
fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let path = dir.write("drawing.vsdx", bytes);
    let mut s = session();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The text the editors open on for shape `id` of page 1: its characters and then what each of its fields shows. The drawings here hold either characters or a field, not both.
fn editor_text(s: &Session, id: u32) -> String {
    let view = shown_text_view(doc(s), 1, id).unwrap();
    view.chars + &view.fields.iter().map(|f| f.text.as_str()).collect::<String>()
}

fn found(s: &mut Session, what: &str) -> usize {
    run(s, "edit.find", json!({"what": what, "page": 1}))["matches"].as_array().unwrap().len()
}

// ---- the gauge --------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_editor_opens_on_the_text_the_picture_shows() {
    let dir = Dir::new();
    let s = opened(&dir, &gauge_file(""));
    let [_, t, _] = gauge_ids(0);
    assert_eq!(editor_text(&s, t), "10.3", "the number of the day, and not the master's 0.2");
}

#[test]
fn find_finds_the_text_shown() {
    let dir = Dir::new();
    let mut s = opened(&dir, &gauge_file(""));
    assert_eq!(found(&mut s, "10.3"), 1);
    assert_eq!(found(&mut s, "0.2"), 0, "the master's text is shown nowhere");
}

#[test]
fn a_report_column_of_the_text_reads_it() {
    let dir = Dir::new();
    let asset = r#"<Section N="Property"><Row N="ShapeClass"><Cell N="Value" V="Asset" U="STR"/></Row></Section>"#;
    let mut s = opened(&dir, &gauges_file(1, "", asset));
    let answer = run(&mut s, "report.run", json!({"report": "asset-report"}));
    let text = answer["columns"].as_array().unwrap().iter().position(|c| c["key"] == "text").expect("a Text column");
    let shown: Vec<&Value> = answer["rows"].as_array().unwrap().iter().map(|row| &row[text]).collect();
    assert_eq!(shown, ["10.3"]);
}

#[test]
fn copy_as_text_reads_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, &gauge_file(""));
    let [_, t, _] = gauge_ids(0);
    assert_eq!(run(&mut s, "text.copy", json!({"page": 1, "id": t}))["text"], "10.3");
}

#[test]
fn update_fields_writes_the_row_of_a_field_the_picture_already_shows() {
    let dir = Dir::new();
    let mut s = opened(&dir, &gauge_file(""));
    let [_, t, _] = gauge_ids(0);
    assert_eq!(run(&mut s, "text.update_fields", json!({"id": t}))["updated"], 1);
    let shape = doc(&s).find_shape(Owner::Page(1), t).and_then(|at| doc(&s).shape(&at)).unwrap();
    let row = shape.sheet.section(&SectionKey::new("Field", None)).and_then(|field| field.row(&RowKey::Ix(0))).and_then(|row| row.cells.get("Value"));
    assert_eq!(
        row.and_then(|cell| cell.value.as_ref()).map(diacraft_doc::Value::text),
        Some("10.3"),
        "the instance's row holds what the field shows"
    );
}

#[test]
fn one_reader_works_a_field_out_once() {
    const COUNT: u32 = 200;
    let dir = Dir::new();
    let s = opened(&dir, &gauges_file(COUNT, "", ""));
    let texts: Vec<ShapeRef> = (0..COUNT).map(|n| doc(&s).find_shape(Owner::Page(1), gauge_ids(n)[1]).unwrap()).collect();
    worked::reset_counts();
    let worked = Worked::new(doc(&s));
    for at in &texts {
        let shown = shown_parts_with(&worked, at);
        assert!(shown.iter().any(|p| matches!(p, diacraft_doc::TextPart::Fld { text, .. } if &**text == "10.3")), "{shown:?}");
    }
    let counts = worked::counts();
    assert!(counts.worked_out > 0 && counts.worked_out <= u64::from(COUNT) && counts.evaluators == 1, "{counts:?}");
}

// ---- a date -----------------------------------------------------------------------------------------------------------------------------------------

/// A drawing last saved on the day of the clock whose master **Tag** (shape 5, 2 in by 1 in) holds one field of the last-save date with the picture `yyyy-MM-dd`, cached 2020-03-14, and
/// whose page holds its instance 1 at (2, 2) with no cell of the row, beside the plain square 2. **The field has no `Type`**: only the unit of its value says that it is a date.
fn dated_file() -> Vec<u8> {
    let field = r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="2020-03-14T00:00:00" F="DOCLASTSAVE()" U="DATE"/><Cell N="Format" V="{{yyyy-MM-dd}}" U="STR"/></Row></Section>
<Text><fld IX="0">2020-03-14</fld></Text>"#;
    let tag = shape_with(5, r#" Type="Shape""#, &format!("{LOOK}{}{field}", box_cells(2.0, 1.0)));
    let square = shape(
        2,
        r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="2.2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#,
    );
    let instance = shape_with(1, r#" Type="Shape" Master="1" MasterShape="5""#, r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>"#);
    VsdxBuilder::new()
        .core(&core(NOW_TEXT))
        .master(MasterSpec::new(1, "Tag").shapes(&tag))
        .page(
            PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&format!("{instance}{square}")),
        )
        .build()
}

#[test]
fn a_worked_date_keeps_its_picture() {
    let dir = Dir::new();
    let mut s = opened(&dir, &dated_file());
    assert_eq!(editor_text(&s, 1), "2030-04-05", "a date through its picture, and never a day number");
    assert_eq!(run(&mut s, "text.copy", json!({"page": 1, "id": 1}))["text"], "2030-04-05");
}

// ---- the commands that give the shape a text of its own -----------------------------------------------------------------------------------------------

#[test]
fn an_instance_made_a_plain_shape_keeps_the_text_the_picture_showed() {
    let dir = Dir::new();
    let mut s = opened(&dir, &dated_file());
    run(&mut s, "shape.convert_to_group", json!({"page": 1, "ids": [1], "break_master": true}));
    let shape = doc(&s).find_shape(Owner::Page(1), 1).and_then(|at| doc(&s).shape(&at)).unwrap();
    assert!(shape.master.is_none() && shape.text.is_some(), "the shape holds a text of its own");
    assert_eq!(editor_text(&s, 1), "2030-04-05");
}

#[test]
fn the_shape_a_union_makes_takes_the_text_the_picture_showed() {
    let dir = Dir::new();
    let mut s = opened(&dir, &dated_file());
    let id = made(&run(&mut s, "shape.union", json!({"page": 1, "ids": [1, 2]})));
    assert_eq!(editor_text(&s, id), "2030-04-05");
}

#[test]
fn an_odg_save_writes_the_text_the_picture_shows() {
    let dir = Dir::new();
    let mut s = opened(&dir, &dated_file());
    let path = dir.path("drawing.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = session();
    run(&mut back, "file.open", json!({"path": path}));
    let id = doc(&back).pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    assert_eq!(editor_text(&back, id), "2030-04-05");
}
