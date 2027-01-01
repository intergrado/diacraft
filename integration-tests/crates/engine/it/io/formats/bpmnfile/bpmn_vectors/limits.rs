//! Files that are wrong, hostile or large, and what the open says of them.

use super::*;

#[test]
fn v21_a_file_with_a_document_type_is_refused_and_nothing_is_expanded() {
    let entities = r#"<!DOCTYPE d [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;">]>"#;
    let words = "t.bpmn holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened.";
    for text in [
        format!(r#"<?xml version="1.0"?>{entities}{}"#, defs(V1).replace("Check", "&b;")),
        format!(r#"<!DOCTYPE d SYSTEM "http://example.invalid/x.dtd">{}"#, defs(V1)),
    ] {
        let said = refused(&text);
        assert!(said.contains(words), "{said}");
    }
}

#[test]
fn v23_another_file_the_model_names_is_counted_and_not_opened() {
    let import =
        r#"<bpmn:import location="http://example.invalid/other.bpmn" namespace="urn:o" importType="http://www.omg.org/spec/BPMN/20100524/MODEL"/>"#;
    let o = open(&defs(&format!("{import}{V1}")));
    assert_eq!(o.page_shapes(0).len(), 5);
    assert_eq!(o.noted("bpmn_import_ignored").0, 1);
}

#[test]
fn v24_an_id_means_its_first_element_and_a_lost_reference_draws_no_line() {
    let o = open(&process(
        r#"<bpmn:startEvent id="s"/><bpmn:task id="t" name="one"/><bpmn:task id="t" name="two"/><bpmn:sequenceFlow id="f" sourceRef="s" targetRef="t"/>"#,
    ));
    let tasks: Vec<_> = o.page_shapes(0).iter().filter(|shape| o.data(shape.id, "BpmnId") == "t").map(|shape| o.data(shape.id, "BpmnName")).collect();
    assert_eq!(tasks, ["one", "two"]);
    assert_eq!(o.ends("f"), o.whole("s", "t"));
    o.assert_noted("bpmn_id_repeated", 1, &["t"]);
    let o = open(&defs(&V1.replace(r#"targetRef="e""#, r#"targetRef="nope""#)));
    assert_eq!((o.page_shapes(0).len(), o.connectors()), (4, 1));
    o.assert_noted("bpmn_reference_unresolved", 1, &["f2: targetRef"]);
}

#[test]
fn v27_sub_processes_nested_past_a_limit_are_refused() {
    let nested = |levels: usize| {
        let open: String = (0..levels).map(|at| format!(r#"<bpmn:subProcess id="sp{at}">"#)).collect();
        process(&format!(r#"{open}<bpmn:task id="t"/>{}"#, "</bpmn:subProcess>".repeat(levels)))
    };
    let said = refused(&nested(70));
    assert!(said.contains("nested") && said.contains("deep"), "{said}");
    let o = open(&nested(16));
    assert_eq!(o.page_shapes(0).len(), 1);
    o.assert_noted("bpmn_subprocess_content_hidden", 1, &["sp0"]);
}

#[test]
fn v28_a_file_past_the_size_limit_is_refused_before_it_is_read_whole() {
    let mut text = defs(V1).into_bytes();
    text.extend(b"<!--");
    text.resize(65 << 20, b'x');
    text.extend(b"-->");
    let dir = Dir::new();
    let file = dir.write("t.bpmn", &text);
    drop(text);
    let mut s = Session::isolated();
    let said = s.execute("file.open", &json!({"path": file})).unwrap_err().to_string();
    assert!(said.contains("16777216"), "{said}");
    assert!(s.document().is_none());
}

#[test]
fn v29_a_model_of_a_thousand_tasks_opens_and_one_of_twenty_thousand_is_refused() {
    let tasks = |count: usize| (1..=count).map(|at| format!(r#"<bpmn:task id="t{at}"/>"#)).collect::<String>();
    let said = refused(&process(&tasks(20_001)));
    assert!(said.contains("shapes") && said.contains("5000"), "{said}");
    let flows: String = (1..1000).map(|at| format!(r#"<bpmn:sequenceFlow id="f{at}" sourceRef="t{at}" targetRef="t{}"/>"#, at + 1)).collect();
    let o = open(&process(&format!("{}{flows}", tasks(1000))));
    assert_eq!((o.page_shapes(0).len(), o.connectors()), (1999, 999));
}

#[test]
fn v30_a_text_past_the_limit_is_cut_and_counted() {
    let documentation = format!(r#"name="Check"><bpmn:documentation>{}</bpmn:documentation></bpmn:task>"#, "x".repeat(100_000));
    let o = open(&defs(&V1.replace(r#"name="Check"/>"#, &documentation)));
    let held = o.rows("t", ["BpmnDocumentation"]);
    assert!(held[0].len() == 32_768 && held[0].bytes().all(|b| b == b'x'), "{}", held[0].len());
    o.assert_noted("bpmn_text_cut", 1, &["t"]);
}

#[test]
fn v31_a_file_that_is_no_model_is_refused_in_words() {
    let said = refused(r#"<definitions xmlns="urn:other"><process id="p"/></definitions>"#);
    assert!(said.contains("t.bpmn is not a BPMN 2.0 model: its root is not a BPMN definitions element."), "{said}");
    let said = refused(&format!(r#"<?xml version="1.0" encoding="UTF-7"?>{}"#, defs(V1)));
    assert!(said.contains("t.bpmn is not a BPMN file DiaCraft can read: "), "{said}");
}

/// A model that declares `ISO-8859-1` has the shapes of the same model that declares nothing.
#[test]
fn v32_a_model_that_declares_iso_8859_1_opens_as_v1_does() {
    let declared = open(&format!(r#"<?xml version="1.0" encoding="ISO-8859-1"?>{}"#, defs(V1)));
    let plain = open(&defs(V1));
    assert_eq!((declared.page_shapes(0).len(), declared.connectors()), (plain.page_shapes(0).len(), plain.connectors()));
    assert_eq!(["s", "t", "e"].map(|of| declared.text(of)), ["s", "t", "e"].map(|of| plain.text(of)));
    for of in ["s", "t", "e"] {
        assert_eq!(declared.nums(of, ["PinX", "PinY", "Width", "Height"]), plain.nums(of, ["PinX", "PinY", "Width", "Height"]), "{of}");
    }
}

#[test]
fn v33_a_model_opens_as_a_new_drawing_with_its_name() {
    let dir = Dir::new();
    let text = defs(V1);
    let file = dir.write("order.bpmn", text.as_bytes());
    let mut s = Session::isolated();
    let told = run(&mut s, "file.open", json!({"path": file}));
    assert_eq!(told["file"]["variant"], "bpmn");
    assert_eq!(s.document().unwrap().title.as_ref(), "order");
    assert!(s.path().is_none() && !s.is_dirty() && s.history().unwrap().undo_len() == 0);
    assert_eq!(dir.read("order.bpmn"), text.as_bytes());
}

#[test]
fn v36_a_process_with_too_many_lanes_is_refused() {
    let lanes = |count: usize| {
        let lanes: String = (0..count).map(|at| format!(r#"<bpmn:lane id="L{at}" name="{at}"/>"#)).collect();
        defs(&format!(
            r#"<bpmn:collaboration id="c"><bpmn:participant id="P" name="Shop" processRef="p"/></bpmn:collaboration>
            <bpmn:process id="p"><bpmn:laneSet>{lanes}</bpmn:laneSet></bpmn:process>"#
        ))
    };
    let said = refused(&lanes(300));
    assert!(said.contains("lanes") && said.contains("128"), "{said}");
    let mut o = open(&lanes(64));
    assert_eq!(super::lanes(&o.pools()[0]).len(), 64);
}
