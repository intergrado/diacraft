//! DiaCraft's own Shape Data comes back from a BPMN file onto the shapes, the pools, the flows and the page it was written for.

use super::*;

/// The fields of the shape of `of`, hidden ones too, as `shapedata.list` tells them.
fn fields(o: &mut Opened, of: &str) -> Vec<Value> {
    let id = o.of(of);
    let told = run(&mut o.s, "shapedata.list", json!({"page": 1, "id": id, "hidden": true}));
    told["fields"].as_array().unwrap().clone()
}

/// The field with the row `row`.
fn field(fields: &[Value], row: &str) -> Value {
    fields.iter().find(|field| field["row"] == row).unwrap_or_else(|| panic!("no field {row}: {fields:?}")).clone()
}

/// The value and what the window shows of it.
fn shown(field: &Value) -> [String; 2] {
    ["value", "shown"].map(|key| field[key].as_str().unwrap_or_else(|| panic!("no {key}: {field}")).to_owned())
}

/// The way in: the sub-process that a task with a page was written as still knows what type of task it was.
#[test]
fn v15_a_sub_process_keeps_the_type_of_the_task_it_was() {
    let rows = own(&[r#"name="BpmnTaskType" value="User""#]);
    let o = open(&process(&format!(r#"<bpmn:subProcess id="a" name="Pay">{rows}<bpmn:task id="x"/></bpmn:subProcess>"#)));
    assert_eq!(o.master(o.of("a")), "Sub-Process");
    assert_eq!(o.rows("a", ["BpmnActivityType", "BpmnIsCollapsed", "BpmnTaskType"]), ["Sub-Process", "1", "User"]);
    assert_eq!(o.text("a"), "Pay");
}

/// The way in.
#[test]
fn v20_the_rows_a_person_added_come_back_as_they_were() {
    let rows = own(&[
        r#"name="Cost" label="Cost" type="number" value="12.5""#,
        r#"name="Due" label="Due" type="date" value="2026-03-04T00:00:00""#,
        r#"name="Owner" label="Owner" type="fixed_list" value="B" format="A;B""#,
        r#"name="BpmnTaskType" value="User""#,
    ]);
    // Another program has made a service task of the plain one since.
    let mut o = open(&process(&format!(r#"<bpmn:serviceTask id="t" name="Pay">{rows}</bpmn:serviceTask>"#)));
    assert_eq!(o.rows("t", ["BpmnTaskType"]), ["Service"]);
    let fields = fields(&mut o, "t");
    let found = ["Cost", "Due", "Owner"].map(|row| shown(&field(&fields, row)));
    assert_eq!(found, [["12.5", "12.5"], ["2026-03-04T00:00:00", "3/4/2026"], ["B", "B"]]);
    assert_eq!(["Cost", "Due", "Owner"].map(|row| field(&fields, row)["type"].clone()), ["number", "date", "fixed_list"]);
    assert_eq!(field(&fields, "Owner")["format"], "A;B");
    assert_eq!(o.classes(), ["bpmn_layout_made"]);
    // They are fields like any other: a person can go on.
    let id = o.of("t");
    run(&mut o.s, "shapedata.set", json!({"id": id, "row": "Cost", "value": "13"}));
    assert_eq!(o.data(id, "Cost"), "13");
}

/// Each type of `shapedata.define`, and each cell of a row.
#[test]
fn a_row_of_each_type_comes_back_with_all_its_cells() {
    let rows = own(&[
        r#"name="Note" label="A note" type="string" value="see &quot;here&quot;&#10;and there" prompt="What to&#10;read" sort="07" hidden="true" ask="true" language="de-DE""#,
        r#"name="Long" type="number" value="25.4" unit="MM" format="0.00 u""#,
        r#"name="Is" type="boolean" value="true""#,
        r#"name="Not" type="boolean" value="false""#,
        r#"name="Pick" type="variable_list" value="C" format="A;B""#,
        r#"name="Day" type="date" value="2026-03-04T14:30:00" calendar="4""#,
        r#"name="Wait" type="duration" value="1.5" unit="EH""#,
        r#"name="Rest" type="duration" value="2""#,
        r#"name="Price" type="currency" value="12.5" unit="EUR""#,
        r#"name="Empty" type="number""#,
    ]);
    let mut o = open(&process(&format!(r#"<bpmn:task id="t">{rows}</bpmn:task>"#)));
    let fields = fields(&mut o, "t");
    let unit = |row: &str| {
        let at = o.doc().find_shape(Owner::Page(1), o.of("t")).unwrap();
        let found = Resolver::new(o.doc()).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Property", None, RowKey::name(row), "Value"));
        found.and_then(|found| found.value.cell.and_then(|cell| cell.unit.as_deref().map(str::to_owned))).unwrap_or_default()
    };
    for (row, value, code) in [
        ("Note", "see \"here\"\nand there", "STR"),
        ("Long", "1", "MM"),
        ("Is", "1", "BOOL"),
        ("Not", "0", "BOOL"),
        ("Pick", "C", "STR"),
        ("Day", "2026-03-04T14:30:00", "DATE"),
        // A duration is held in days, whatever it is shown in.
        ("Wait", "1.5", "EH"),
        ("Rest", "2", "ED"),
        ("Price", "12.5000EUR", "CY"),
        ("Empty", "", ""),
    ] {
        assert_eq!((o.data(o.of("t"), row).as_str(), unit(row).as_str()), (value, code), "{row}");
    }
    let note = field(&fields, "Note");
    let cells = ["label", "type", "prompt", "sort_key", "invisible", "ask", "lang_id"].map(|key| note[key].clone());
    assert_eq!(cells, [json!("A note"), json!("string"), json!("What to\nread"), json!("07"), json!(true), json!(true), json!("de-DE")]);
    assert_eq!((field(&fields, "Day")["calendar"].clone(), field(&fields, "Pick")["format"].clone()), (json!(4), json!("A;B;C")));
    assert_eq!((field(&fields, "Long")["format"].clone(), field(&fields, "Is")["label"].clone()), (json!("0.00 u"), json!("Is")));
}

/// A row that the master has says only what differs from it, and the rest stays the master's.
#[test]
fn a_row_of_the_master_takes_only_what_the_file_says() {
    let rows = own(&[
        r#"name="BpmnCategories" value="Red; Blue" prompt="By color""#,
        r#"name="BpmnName" value="pay-1""#,
        r#"name="BpmnScript" label="Code""#,
    ]);
    let mut o = open(&process(&format!(r#"<bpmn:task id="t" name="Pay">{rows}</bpmn:task><bpmn:task id="plain"/>"#)));
    let (held, plain) = (fields(&mut o, "t"), fields(&mut o, "plain"));
    assert_eq!(held.len(), plain.len(), "no row is added");
    let categories = field(&held, "BpmnCategories");
    assert_eq!([&categories["label"], &categories["value"], &categories["prompt"]], ["Categories", "Red; Blue", "By color"]);
    assert_eq!(categories["sort_key"], field(&plain, "BpmnCategories")["sort_key"]);
    let script = field(&held, "BpmnScript");
    assert_eq!([&script["label"], &script["value"]], ["Code", ""]);
    // The row of the name says something else than the shape shows only where a person made it do so.
    assert_eq!((o.text("t"), o.rows("t", ["BpmnName"])), ("Pay".to_owned(), strings(["pay-1"])));
}

#[test]
fn a_pool_a_lane_a_flow_and_the_page_have_their_rows_too() {
    let row = |name: &str| own(&[&format!(r#"name="{name}" value="of {name}""#)]);
    let page = r#"<bpmn:extensionElements><diacraft:pageData><diacraft:row name="BpmnVersion" label="Version" value="1.2"/><diacraft:row name="Cost" type="number" value="7"/></diacraft:pageData></bpmn:extensionElements>"#;
    let body = format!(
        r#"<bpmn:collaboration id="Col">{page}<bpmn:participant id="P" name="Shop" processRef="p">{}</bpmn:participant></bpmn:collaboration>
        <bpmn:process id="p"><bpmn:laneSet><bpmn:lane id="L1" name="One">{}<bpmn:flowNodeRef>a</bpmn:flowNodeRef></bpmn:lane><bpmn:lane id="L2" name="Two">{}</bpmn:lane></bpmn:laneSet>
        <bpmn:task id="a"/><bpmn:task id="b">{}</bpmn:task><bpmn:sequenceFlow id="f" sourceRef="a" targetRef="b">{}</bpmn:sequenceFlow></bpmn:process>"#,
        row("Frame"),
        row("First"),
        row("Second"),
        row("Task"),
        row("Flow"),
    );
    let shapes = [
        shape("P", [0.0, 0.0, 600.0, 200.0]),
        shape("L1", [30.0, 0.0, 570.0, 100.0]),
        shape("L2", [30.0, 100.0, 570.0, 100.0]),
        shape("a", [100.0, 20.0, 60.0, 50.0]),
        shape("b", [300.0, 120.0, 60.0, 50.0]),
        edge("f", &[(160.0, 45.0), (300.0, 145.0)]),
    ];
    let o = open(&defs(&format!("{body}{}", diagram_of("Col", "", &shapes.concat()))));
    let all = ["Frame", "First", "Second", "Task", "Flow"];
    for (of, name) in [("P", "Frame"), ("L1", "First"), ("L2", "Second"), ("b", "Task"), ("f", "Flow")] {
        let held: Vec<_> = all.iter().filter(|row| !o.rows(of, [**row])[0].is_empty()).collect();
        assert_eq!(held, [&name], "{of}");
        assert_eq!(o.rows(of, [name]), [format!("of {name}")], "{of}");
    }
    let of_page = |row: &str, cell: &str| o.page_cell(1, &CellAddr::in_row("Property", None, RowKey::name(row), cell));
    assert_eq!(
        [of_page("BpmnVersion", "Value"), of_page("BpmnVersion", "Label"), of_page("Cost", "Value"), of_page("Cost", "Type")],
        ["1.2", "Version", "7", "2"]
    );
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    o.doc().validate().unwrap();
}

/// The way in: BPMN gives an association no name, so its text stands on its edge.
#[test]
fn v11_the_text_of_an_association_comes_back() {
    let body = r#"<bpmn:task id="t"/><bpmn:textAnnotation id="n"><bpmn:text>Mind this</bpmn:text></bpmn:textAnnotation><bpmn:association id="h" sourceRef="n" targetRef="t"/>"#;
    let shapes = [
        shape("t", [0.0, 0.0, 96.0, 72.0]),
        shape("n", [200.0, 0.0, 96.0, 36.0]),
        edge_with("h", &[(200.0, 18.0), (96.0, 36.0)], r#"diacraft:name="see""#),
    ];
    let o = open(&defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>{}"#, diagram(&shapes.concat()))));
    assert_eq!((o.text("h"), o.rows("h", ["BpmnName"]), o.text("n")), ("see".to_owned(), strings(["see"]), "Mind this".to_owned()));
    assert_eq!(o.classes(), ["bpmn_units_used"]);
}
