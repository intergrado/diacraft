//! What an opened BPMN file says and no shape shows is kept in `User` rows, for a later save as BPMN to say it again.

use diacraft_doc::{FormulaSlot, Lookup, Sheet};

use super::*;

const V23_PAGE: [&str; 5] = ["bpmn_process_id", "bpmn_diagram_id", "bpmn_resolution", "bpmn_origin_x", "bpmn_origin_y"];

/// The value of the `User` row `row` of the document.
fn document(o: &Opened, row: &str) -> String {
    value_of(o.doc(), &SheetRef::Document, &user_row(row))
}

fn page<const N: usize>(o: &Opened, rows: [&str; N]) -> [String; N] {
    rows.map(|row| o.page_cell(1, &user_row(row)))
}

/// The names of the `User` rows that begin with `bpmn_`, of a sheet itself.
fn named(sheet: &Sheet) -> Vec<String> {
    let rows = sheet.sections.iter().filter(|section| section.name.as_str() == "User").flat_map(|section| section.rows.iter());
    rows.filter_map(|row| row.name.as_deref()).filter(|name| name.starts_with("bpmn_")).map(str::to_owned).collect()
}

/// The file.
fn v23() -> String {
    let head = DEFS.replace(r#"targetNamespace="urn:t""#, r#"id="Defs" targetNamespace="http://example.com/a""#);
    let plane = diagram_of("Proc", r#"id="Dia" resolution="72""#, &shape("Tk", [300.0, 120.0, 72.0, 54.0]));
    format!(r#"{head}<bpmn:process id="Proc"><bpmn:task id="Tk"/></bpmn:process>{plane}</bpmn:definitions>"#)
}

/// The way in.
#[test]
fn v23_a_file_keeps_its_ids_its_namespace_its_units_and_its_corner() {
    let o = open(&v23());
    assert_eq!([document(&o, "bpmn_definitions_id"), document(&o, "bpmn_target_namespace")], ["Defs", "http://example.com/a"]);
    assert_eq!(page(&o, V23_PAGE), ["Proc", "Dia", "72", "264", "84"]);
    assert_all_near("the page", &[o.page("PageWidth"), o.page("PageHeight")], &[2.0, 1.75]);
    assert_all_near("Tk", &o.nums("Tk", ["PinX", "PinY", "Width", "Height"]), &[1.0, 0.875, 1.0, 0.75]);
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    assert_eq!(page(&o, ["bpmn_collaboration_id"]), [""]);
}

/// The file: the model and shapes, on a plane of `width` by `height` units.
fn v52(width: f64, height: f64) -> String {
    let body = [
        shape("s", [100.0, 100.0, 36.0, 36.0]),
        shape("t", [200.0, 78.0, 100.0, 80.0]),
        shape("e", [360.0, 200.0, 36.0, 36.0]),
        edge("f1", &[(136.0, 118.0), (200.0, 118.0)]),
        edge("f2", &[(300.0, 118.0), (330.0, 118.0), (330.0, 218.0), (360.0, 218.0)]),
    ]
    .concat();
    let plane = format!(
        r#"<bpmndi:BPMNDiagram><bpmndi:BPMNPlane bpmnElement="p" diacraft:pageX="0" diacraft:pageY="0" diacraft:pageWidth="{width}" diacraft:pageHeight="{height}">{body}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#
    );
    defs(&format!("{}{plane}", V1.replace("bpmn:task", "bpmn:userTask")))
}

/// A page that keeps the size of DiaCraft's gets the paper of that size and the way it is held, saved in a package too.
#[test]
fn v52_a_page_size_gives_its_paper_and_way() {
    let o = open(&v52(1123.0, 794.0));
    assert_all_near("the page", &[o.page("PageWidth"), o.page("PageHeight")], &[11.697_916_7, 8.270_833_3]);
    assert_eq!((o.own_page("PaperKind"), o.own_page("PrintPageOrientation")), (Some(9.0), Some(2.0)));
    for (width, height, kind, way) in [(794.0, 1123.0, 9.0, 1.0), (816.0, 1056.0, 1.0, 1.0)] {
        let o = open(&v52(width, height));
        assert_eq!((o.own_page("PaperKind"), o.own_page("PrintPageOrientation")), (Some(kind), Some(way)), "{width} by {height}");
    }
    let mut o = open(&v52(1123.0, 794.0));
    let dir = Dir::new();
    let path = dir.path("paper.vsdx");
    run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path": path}));
    let again = Opened { s, result, _dir: dir };
    assert_eq!((again.own_page("PaperKind"), again.own_page("PrintPageOrientation")), (Some(9.0), Some(2.0)));
}

/// The drawing's own format, and a package, hold the rows as they hold any other.
#[test]
fn what_is_kept_is_saved_with_the_drawing() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let mut o = open(&v23());
        let dir = Dir::new();
        let path = dir.path(&format!("kept.{extension}"));
        run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
        let mut s = Session::isolated();
        let result = run(&mut s, "file.open", json!({"path": path}));
        let again = Opened { s, result, _dir: dir };
        assert_eq!(document(&again, "bpmn_definitions_id"), "Defs", "{extension}");
        let id = again.doc().pages.get(0).unwrap().id;
        assert_eq!(V23_PAGE.map(|row| again.page_cell(id, &user_row(row))), page(&o, V23_PAGE), "{extension}");
    }
}

/// The page of the file with the start event of V24 an inch to the left of it.
#[test]
fn v24_a_file_with_the_page_of_diacraft_opens_with_it() {
    let shapes = format!("{}{}", shape("s", [0.0, 81.0, 30.0, 30.0]), shape("t", [351.0, 60.0, 96.0, 72.0]));
    let plane = r#"diacraft:pageX="111" diacraft:pageY="0" diacraft:pageWidth="816" diacraft:pageHeight="1056""#;
    let file = |plane: &str| {
        let diagram = format!(
            r#"<bpmndi:BPMNDiagram resolution="96"><bpmndi:BPMNPlane bpmnElement="p" {plane}>{shapes}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#
        );
        open(&defs(&format!(r#"<bpmn:process id="p"><bpmn:startEvent id="s"/><bpmn:task id="t"/></bpmn:process>{diagram}"#)))
    };
    let o = file(plane);
    assert_all_near("the page", &[o.page("PageWidth"), o.page("PageHeight")], &[8.5, 11.0]);
    assert_all_near("s", &o.nums("s", ["PinX", "PinY", "Width"]), &[-1.0, 10.0, 0.3125]);
    assert_all_near("t", &o.nums("t", ["PinX", "PinY"]), &[3.0, 10.0]);
    assert_eq!(page(&o, ["bpmn_resolution", "bpmn_origin_x", "bpmn_origin_y"]), ["96", "111", "0"]);
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    // A number of the four that is none: the page is fitted round the drawing.
    let o = file(&plane.replace("816", "NaN"));
    assert_all_near("the page", &[o.page("PageWidth"), o.page("PageHeight")], &[447.0 / 96.0 + 1.0, 1.75]);
    assert_eq!(page(&o, ["bpmn_origin_x", "bpmn_origin_y"]), ["-48", "12"]);
}

#[test]
fn a_page_of_pools_and_the_frame_of_each_keep_their_ids() {
    let body = r#"<bpmn:collaboration id="Col"><bpmn:participant id="P" name="Shop" processRef="in"/><bpmn:participant id="Q" name="Bank"/></bpmn:collaboration>
        <bpmn:process id="in"><bpmn:task id="a"/></bpmn:process><bpmn:process id="out"><bpmn:task id="b"/></bpmn:process>"#;
    let shapes = [
        shape("P", [0.0, 0.0, 400.0, 100.0]),
        shape("Q", [0.0, 150.0, 400.0, 100.0]),
        shape("a", [100.0, 20.0, 60.0, 50.0]),
        shape("b", [100.0, 300.0, 60.0, 50.0]),
    ];
    let o = open(&defs(&format!("{body}{}", diagram_of("Col", r#"id="Dia""#, &shapes.concat()))));
    assert_eq!(page(&o, ["bpmn_process_id", "bpmn_collaboration_id", "bpmn_diagram_id", "bpmn_resolution"]), ["out", "Col", "Dia", ""]);
    assert_eq!(["P", "Q"].map(|of| o.user(of, "bpmn_process_id")), ["in", ""]);
}

#[test]
fn a_data_shape_keeps_its_object_and_an_event_its_triggers() {
    let o = open(&defs(
        r#"<bpmn:dataStore id="st" name="CRM"/><bpmn:process id="p"><bpmn:dataObject id="ob" isCollection="true"/><bpmn:dataObjectReference id="r1" name="Order" dataObjectRef="ob"/>
        <bpmn:dataObjectReference id="r2" dataObjectRef="ob"/><bpmn:dataObjectReference id="r3"/><bpmn:dataStoreReference id="t" dataStoreRef="st"/>
        <bpmn:startEvent id="s1"><bpmn:timerEventDefinition/><bpmn:messageEventDefinition/></bpmn:startEvent>
        <bpmn:intermediateCatchEvent id="s2" parallelMultiple="true"><bpmn:conditionalEventDefinition/><bpmn:compensateEventDefinition/></bpmn:intermediateCatchEvent>
        <bpmn:startEvent id="s3"><bpmn:timerEventDefinition/></bpmn:startEvent></bpmn:process>"#,
    ));
    assert_eq!(["r1", "r2", "r3", "t"].map(|of| o.user(of, "bpmn_object_id")), ["ob", "ob", "", "st"]);
    assert_eq!(["s1", "s2", "s3"].map(|of| o.user(of, "bpmn_triggers")), ["Timer;Message", "Conditional;Compensation", ""]);
    assert_eq!(o.rows("s2", ["BpmnTriggerOrResult"]), ["Parallel Multiple"]);
}

/// A condition is kept as the file has it, with what it is written in, and the row still says how the flow is drawn.
#[test]
fn a_flow_keeps_the_text_of_its_condition() {
    let o = open(&process(
        r#"<bpmn:task id="a"/><bpmn:task id="b"/>
        <bpmn:sequenceFlow id="f1" sourceRef="a" targetRef="b"><bpmn:conditionExpression language="urn:feel">=amount &lt; 5&#10;or vip</bpmn:conditionExpression></bpmn:sequenceFlow>
        <bpmn:sequenceFlow id="f2" sourceRef="a" targetRef="b"><bpmn:conditionExpression/></bpmn:sequenceFlow>"#,
    ));
    assert_eq!([o.user("f1", "bpmn_condition"), o.user("f1", "bpmn_condition_language")], ["=amount < 5\nor vip", "urn:feel"]);
    assert_eq!(["f1", "f2"].map(|of| o.rows(of, ["BpmnConditionType"])[0].clone()), ["Expression", "Expression"]);
    // The text begins like a formula and is none.
    let shape = o.shape(o.of("f1"));
    let Lookup::Found(cell) = shape.sheet.lookup(&user_row("bpmn_condition")) else { panic!("no condition") };
    assert_eq!(cell.formula, FormulaSlot::Absent);
    assert!(named(&o.shape(o.of("f2")).sheet).is_empty());
}

/// A file that says none of this has none of the rows.
#[test]
fn a_file_that_says_nothing_of_itself_keeps_nothing() {
    let file = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process><task id="a"/><startEvent id="s"><timerEventDefinition/></startEvent></process></definitions>"#;
    let o = open(file);
    let page = o.doc().pages.get(0).unwrap();
    assert!(named(&o.doc().sheet).is_empty() && named(&page.sheet).is_empty());
    assert!(o.page_shapes(0).iter().all(|shape| named(&shape.sheet).is_empty()));
}
