//! **The Time Picker** (`WT` and `MT` M10): its two rows hold a time, so the field shows 12 hours with AM or PM and the menu's 24 HR Format shows 24; a time that a person
//! enters into the row goes to the day the row holds.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::behaviour::{member_name, text_of};
use super::{blank, drop, page, run};

const MASTERS: [(&str, &str); 2] =
    [("wireframe-web-controls", "wireframe-web-controls.time-picker"), ("wireframe-mobile-controls", "wireframe-mobile-controls.time-picker")];

/// A dropped Time Picker.
struct Picker {
    s: Session,
    page: u32,
    id: u32,
}

impl Picker {
    fn dropped((stencil, master): (&str, &str), units: &str) -> Picker {
        let mut s = blank(units);
        let id = drop(&mut s, stencil, master, 3.0, 3.0);
        let page = page(&s);
        Picker { s, page, id }
    }

    fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    /// What the field shows.
    fn field(&self) -> String {
        let doc = self.doc();
        let at = doc.find_shape(diacraft_doc::Owner::Page(self.page), self.id).unwrap();
        let group = doc.shape(&at).unwrap();
        let time = group.children.iter().find(|m| member_name(doc, group, m) == "Time").unwrap();
        text_of(doc, self.page, time.id)
    }

    /// The row `name` as `shapedata.list` says it.
    fn row(&mut self, name: &str) -> Value {
        let listed = run(&mut self.s, "shapedata.list", json!({"id": self.id, "page": self.page}));
        listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == name).unwrap_or_else(|| panic!("no row {name}: {listed}")).clone()
    }

    /// What `formula` gives on the shape.
    fn evaluated(&mut self, formula: &str) -> Value {
        run(&mut self.s, "sheet.evaluate", json!({"id": self.id, "page": self.page, "formula": formula}))["value"].clone()
    }

    /// The value, unit and shown text of the first row.
    fn held(&mut self) -> (String, String, String) {
        let row = self.row("Format1");
        let text = |key: &str| row[key].as_str().unwrap_or("").to_owned();
        (text("value"), text("unit"), text("shown"))
    }

    /// Enters `value` into the first row, as the Shape Data window does.
    fn enter(&mut self, value: &str) {
        run(&mut self.s, "shapedata.set", json!({"id": self.id, "page": self.page, "row": "Format1", "value": value}));
    }

    fn hour_24(&mut self) {
        run(&mut self.s, "shape.run_action", json!({"id": self.id, "page": self.page, "row": "Is24HrFormat"}));
    }
}

#[test]
fn a_dropped_time_picker_shows_the_time_with_am_and_holds_it_as_a_time() {
    for master in MASTERS {
        for units in ["us", "metric"] {
            let mut picker = Picker::dropped(master, units);
            assert_eq!(picker.field(), "10:10:10 AM", "{} {units}", master.1);
            assert_eq!(picker.held(), ("1899-12-30T10:10:10".into(), "DATE".into(), "10:10:10 AM".into()), "{} {units}", master.1);
            // The second row is hidden, so `shapedata.list` leaves it out: its value is a time, the serial number of 10:10:10, which its own format shows.
            let serial = picker.evaluated("Prop.Format2").as_f64().unwrap();
            assert!((serial - 36_610.0 / 86_400.0).abs() < 1e-9, "{}: {serial}", master.1);
            assert_eq!(picker.evaluated("FORMAT(Prop.Format2,Prop.Format2.Format)"), json!("10:10:10"), "{}", master.1);
            picker.hour_24();
            assert_eq!(picker.field(), "10:10:10", "{} {units}: 24 hours", master.1);
        }
    }
}

#[test]
fn a_time_alone_entered_into_the_row_is_taken_and_the_field_follows_in_both_formats() {
    for typed in ["11:30 PM", "23:30", "23:30:00", "11:30 pm"] {
        let mut picker = Picker::dropped(MASTERS[0], "metric");
        picker.enter(typed);
        assert_eq!(picker.held().0, "1899-12-30T23:30:00", "{typed}");
        assert_eq!(picker.field(), "11:30:00 PM", "{typed}");
        picker.hour_24();
        assert_eq!(picker.field(), "23:30:00", "{typed}: 24 hours");
    }
    // What the box shows is taken back.
    let mut picker = Picker::dropped(MASTERS[1], "metric");
    let shown = picker.held().2;
    picker.enter(&shown);
    assert_eq!(picker.held().0, "1899-12-30T10:10:10");
}

#[test]
fn a_time_goes_to_the_day_the_row_holds_and_a_cleared_row_takes_one_again() {
    let mut picker = Picker::dropped(MASTERS[0], "metric");
    picker.enter("3/4/2026 2:30 pm");
    picker.enter("3:30 pm");
    assert_eq!(picker.held().0, "2026-03-04T15:30:00", "the day stays");
    picker.enter("2027-01-02");
    assert_eq!(picker.held().0, "2027-01-02T00:00:00", "a date is taken as before");
    picker.enter("");
    assert_eq!(picker.held().0, "0", "cleared");
    picker.enter("9:15");
    assert_eq!(picker.held().0, "1899-12-30T09:15:00");
    assert_eq!(picker.field(), "9:15:00 AM");
}

#[test]
fn one_undo_step_brings_the_old_time_back() {
    let mut picker = Picker::dropped(MASTERS[0], "metric");
    let steps = picker.s.history().unwrap().undo_len();
    picker.enter("4:05 pm");
    assert_eq!(picker.s.history().unwrap().undo_len(), steps + 1);
    run(&mut picker.s, "edit.undo", json!({}));
    assert_eq!(picker.held().0, "1899-12-30T10:10:10");
    assert_eq!(picker.field(), "10:10:10 AM");
}

/// A drawing of 0.3.0 holds the text 10:10:10 in the row: it takes a new time, on the first day of the calendar.
#[test]
fn a_row_that_holds_the_time_as_text_takes_a_new_time() {
    let mut picker = Picker::dropped(MASTERS[0], "metric");
    let write = json!({"id": picker.id, "page": picker.page, "cell": "Prop.Format1.Value", "formula": "\"10:10:10\"", "force": true});
    run(&mut picker.s, "sheet.set_cell", write);
    assert_eq!(picker.field(), "10:10:10", "the text of 0.3.0");
    picker.enter("3:30 pm");
    assert_eq!(picker.held().0, "1899-12-30T15:30:00");
    assert_eq!(picker.field(), "3:30:00 PM");
}

/// A field that shows a date refuses a time alone, one that shows a date and a time too; one that shows a time takes it.
#[test]
fn only_a_field_that_shows_a_time_and_no_date_takes_a_time_alone() {
    let mut s = blank("metric");
    let page = page(&s);
    let id = drop(&mut s, "basic", "rectangle", 3.0, 3.0);
    let formats = [("Day", "{{M/d/yyyy}}"), ("Both", "{{M/d/yyyy h:mm am/pm}}"), ("None", ""), ("Clock", "{{HH:mm}}")];
    let fields: Vec<Value> = formats.iter().map(|(name, format)| json!({"name": name, "label": name, "type": "date", "format": format})).collect();
    run(&mut s, "shapedata.define", json!({"id": id, "page": page, "fields": fields}));
    for name in ["Day", "Both", "None"] {
        let refused = s.execute("shapedata.set", &json!({"id": id, "page": page, "row": name, "value": "11:30"})).unwrap_err().to_string();
        assert!(refused.contains("is not a date"), "{name}: {refused}");
    }
    run(&mut s, "shapedata.set", json!({"id": id, "page": page, "row": "Clock", "value": "11:30"}));
    let listed = run(&mut s, "shapedata.list", json!({"id": id, "page": page}));
    let clock = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == "Clock").unwrap();
    assert_eq!((clock["value"].clone(), clock["shown"].clone()), (json!("1899-12-30T11:30:00"), json!("11:30")));
}

/// Shape Data Sets show a time set for a time field through its format, and applying the set gives it to the shape.
#[test]
fn a_set_field_with_a_time_format_takes_a_time_alone() {
    let mut s = blank("metric");
    let page = page(&s);
    let id = drop(&mut s, "basic", "rectangle", 3.0, 3.0);
    run(&mut s, "shapedata.set_add", json!({"name": "Hours"}));
    let fields = json!([{"name": "Opens", "label": "Opens", "type": "date", "format": "{{h:mm am/pm}}", "value": "8:30 am"}]);
    run(&mut s, "shapedata.set_define", json!({"name": "Hours", "fields": fields}));
    let sets = run(&mut s, "shapedata.sets", json!({}));
    let held = sets["sets"].as_array().unwrap().iter().find(|set| set["name"] == "Hours").unwrap()["fields"][0].clone();
    assert_eq!(held["shown"], "8:30 AM", "{held}");
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Hours"], "ids": [id], "page": page}));
    let listed = run(&mut s, "shapedata.list", json!({"id": id, "page": page}));
    let row = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == "Opens").unwrap();
    assert_eq!((row["value"].clone(), row["shown"].clone()), (json!("1899-12-30T08:30:00"), json!("8:30 AM")), "{row}");
}
