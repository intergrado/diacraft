//! Shape Data from a stranger's file: it reaches rows of Shape Data and nothing else, and no more of them than a shape holds.

use diacraft_doc::{FormulaSlot, Lookup, Sheet};

use super::*;

/// The names of the rows of the section `section` of a sheet itself.
fn names(sheet: &Sheet, section: &str) -> Vec<String> {
    let rows = sheet.sections.iter().filter(|held| held.name.as_str() == section).flat_map(|held| held.rows.iter());
    rows.filter_map(|row| row.name.as_deref()).map(str::to_owned).collect()
}

fn task_with(rows: &[&str]) -> Opened {
    open(&process(&format!(r#"<bpmn:task id="t">{}</bpmn:task><bpmn:task id="plain"/>"#, own(rows))))
}

/// How many fields the shape of `of` has, which the window lists.
fn count(o: &mut Opened, of: &str) -> usize {
    let id = o.of(of);
    let told = run(&mut o.s, "shapedata.list", json!({"page": 1, "id": id, "hidden": true}));
    told["fields"].as_array().unwrap().len()
}

/// A shape holds 512 fields, those of its master counted, and one with more could not be listed at all.
#[test]
fn a_shape_gets_no_more_rows_than_it_can_hold() {
    let rows: Vec<String> = (0..513).map(|at| format!(r#"name="R{at}" value="{at}""#)).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut o = task_with(&rows);
    let of_master = count(&mut o, "plain");
    assert_eq!(count(&mut o, "t"), 512);
    let last = 512 - of_master - 1;
    assert_eq!(o.rows("t", [format!("R{last}").as_str(), format!("R{}", last + 1).as_str()]), [last.to_string(), String::new()]);
    // Another value can be set in it, as in any shape.
    let id = o.of("t");
    run(&mut o.s, "shapedata.set", json!({"id": id, "row": "R0", "value": "new"}));
    assert_eq!(o.data(id, "R0"), "new");
}

/// A name that is no name of a row, the row of a section that is not asked for, and a row that is there: none of them reaches another cell than its own.
#[test]
fn a_name_reaches_nothing_but_shape_data() {
    let o = task_with(&[
        r#"name="User.bpmn_settings" value="1""#,
        r#"name="Prop.Cost" value="2""#,
        r#"name="bpmn_settings" value="3""#,
        r#"name="BpmnResource_1_Settings" value="4""#,
        r#"name="a&#10;b" value="5""#,
        r#"name="a&#x200B;b" value="6""#,
        r#"name="1st" value="7""#,
        r#"name="Width" value="8""#,
        r#"name="bpmnid" value="9""#,
        r#"name="A;B" value="10""#,
    ]);
    let (t, plain) = (o.shape(o.of("t")), o.shape(o.of("plain")));
    assert_eq!(names(&t.sheet, "User"), names(&plain.sheet, "User"));
    let added: Vec<_> = names(&t.sheet, "Property").into_iter().filter(|name| !names(&plain.sheet, "Property").contains(name)).collect();
    assert_eq!(added, ["bpmn_settings", "BpmnResource_1_Settings", "Width"]);
    assert_eq!(o.user("t", "bpmn_settings"), "");
    assert_eq!(o.nums("t", ["Width"]), o.nums("plain", ["Width"]));
    assert_eq!(o.rows("t", ["BpmnId"]), ["t"]);
    // The names of the page and of the whole drawing are out of reach in the same way.
    assert!(names(&o.doc().pages.get(0).unwrap().sheet, "User").iter().all(|name| name != "bpmn_settings"));
}

/// A text that begins like a formula is a text.
#[test]
fn no_value_is_a_formula() {
    let o = task_with(&[
        r#"name="A" value="=1+1" label="=Width" prompt="=NOW()" format="=1""#,
        r#"name="B" type="number" value="=1+1""#,
        r#"name="BpmnCategories" value="=Sheet.1!Width""#,
    ]);
    assert_eq!(o.rows("t", ["A", "B", "BpmnCategories"]), ["=1+1", "", "=Sheet.1!Width"]);
    let sheet = &o.shape(o.of("t")).sheet;
    for (row, cell) in [("A", "Value"), ("A", "Label"), ("A", "Prompt"), ("A", "Format"), ("BpmnCategories", "Value")] {
        let Lookup::Found(cell) = sheet.lookup(&CellAddr::in_row("Property", None, RowKey::name(row), cell)) else { panic!("no {row}.{cell}") };
        assert_eq!(cell.formula, FormulaSlot::Absent, "{row}");
    }
    assert!(!names(sheet, "Property").contains(&"B".to_owned()), "a value that is no number makes no field of one");
}

/// Each row is judged by itself: what is wrong with one costs the others nothing.
#[test]
fn a_row_that_the_command_would_refuse_is_passed_over() {
    let long = "n".repeat(129);
    let long_name = format!(r#"name="{long}" value="x""#);
    let o = task_with(&[
        r#"name="First" value="1""#,
        r#"name="Kind" type="colour" value="red""#,
        r#"name="Day" type="date" value="the first of May""#,
        r#"name="Pick" type="fixed_list" value="C" format="A;B""#,
        r#"name="Lang" value="x" language="not a tag""#,
        r#"name="Calendar" type="date" calendar="14""#,
        r#"name="Label" label="a&#10;b" value="x""#,
        &long_name,
        // The name is free again, so the next row called so is taken.
        r#"name="Day" type="date" value="2026-05-01T00:00:00""#,
        // The first of two rows of one name stays.
        r#"name="first" value="2""#,
        r#"name="First" value="3""#,
        r#"name="BpmnCategories" value="Red""#,
        r#"name="BpmnCategories" value="Blue""#,
        r#"name="Last" value="4""#,
    ]);
    let plain = names(&o.shape(o.of("plain")).sheet, "Property");
    let added: Vec<_> = names(&o.shape(o.of("t")).sheet, "Property").into_iter().filter(|name| !plain.contains(name)).collect();
    assert_eq!(added, ["First", "Day", "BpmnCategories", "Last"]);
    assert_eq!(o.rows("t", ["First", "Day", "BpmnCategories", "Last"]), ["1", "2026-05-01T00:00:00", "Red", "4"]);
    assert_eq!(o.classes(), ["bpmn_layout_made"]);
}

/// Two lists in one element, and one behind what another program keeps there.
#[test]
fn rows_are_found_behind_another_programs() {
    let rows = r#"<bpmn:extensionElements><x:note xmlns:x="urn:x"><x:row/></x:note><diacraft:shapeData><diacraft:row name="A" value="1"/></diacraft:shapeData>
        <x:more xmlns:x="urn:x"/><diacraft:shapeData><diacraft:row name="B" value="2"/><diacraft:row name="A" value="3"/></diacraft:shapeData></bpmn:extensionElements>"#;
    let o = open(&process(&format!(r#"<bpmn:task id="t">{rows}</bpmn:task>"#)));
    assert_eq!(o.rows("t", ["A", "B"]), ["1", "2"]);
    o.assert_noted("bpmn_settings_kept", 1, &["urn:x"]);
}
