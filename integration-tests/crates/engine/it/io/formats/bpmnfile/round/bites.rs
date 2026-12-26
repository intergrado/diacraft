//! The comparison bites: one id, one lane, one row and one place that are changed by hand give four different answers, and so do one attribute, one text and one namespace of another program,
//! and one attribute, one text and one reference of the standard. What the exceptions let differ gives none, and neither does another way to write the same setting.

use std::sync::Arc;

use diacraft_container::xml::parse;
use diacraft_engine::drawiofile::written::{self, Written};
use diacraft_sheetxml::passthrough::raw_element;
use serde_json::json;

use super::exception::{EXCEPTIONS, LEADER, LINE, ROUND_ITS_LANES, is_free};
use super::journey::Journey;
use super::making::{add_rows, drop_in, middle, pool};
use super::said::Said;
use super::settings;
use super::told::Told;
use crate::io::formats::bpmnfile::details::V1;
use crate::io::formats::bpmnfile::settings::opening::FILE;
use crate::io::formats::bpmnfile::write::elements::{Drawing, id_at};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// A drawing of a pool with the lanes Sales and Stock, the task T in the first with a row of a person's own, U in the second, and the flow between them.
struct Made {
    d: Drawing,
    task: u32,
    lanes: [u32; 2],
}

impl Made {
    fn new() -> Made {
        let mut d = Drawing::new();
        let (_, lanes) = pool(&mut d, 1, "Shop", 5.0, &["Sales", "Stock"]);
        let lanes: [u32; 2] = lanes.try_into().unwrap();
        let [task, next] = [("T", 0), ("U", 1)].map(|(name, lane)| drop_in(&mut d, [1, lanes[lane]], "task", name, 0.0));
        d.say(1, task, "BpmnId", "Pick");
        add_rows(&mut d, 1, task, &[json!({"label": "Cost", "name": "Cost", "type": "number", "value": "12.5"})]);
        d.flow(1, "sequence-flow", "", [task, next]);
        Made { d, task, lanes }
    }
}

/// What differs after `change` was made in a drawing that was the same before it.
fn after(change: impl FnOnce(&mut Made)) -> Vec<String> {
    let mut made = Made::new();
    let before = Told::of(&mut made.d);
    assert_eq!(before.differences(&Told::of(&mut made.d)), [""; 0], "a drawing is what it is");
    change(&mut made);
    before.differences(&Told::of(&mut made.d))
}

/// The drawing of the BPMN file `file`.
fn drawing_of(file: &str) -> Drawing {
    let dir = Dir::new();
    Drawing::of(opened(&dir.write("a.bpmn", file.as_bytes())))
}

/// `file` with `new` in the place of `old`, which stands in it once.
#[track_caller]
fn changed(file: &str, old: &str, new: &str) -> String {
    assert_eq!(file.matches(old).count(), 1, "{old}");
    file.replace(old, new)
}

/// What differs between the drawings of the BPMN files `one` and `other`.
fn between(one: &str, other: &str) -> Vec<String> {
    Told::of_opened(&mut drawing_of(one)).differences(&Told::of_opened(&mut drawing_of(other)))
}

fn assert_says(differences: &[String], words: &str) {
    assert!(differences.iter().any(|said| said.contains(words)), "no {words:?} in {differences:#?}");
}

#[test]
fn a_changed_id_lane_row_and_place_give_four_different_answers() {
    let id = after(|made| made.d.say(1, made.task, "BpmnId", "Pack"));
    assert_says(&id, "task T (Pick) is gone");
    assert_says(&id, "task T (Pack) is new");
    let lane = after(|made| {
        let to = made.lanes[1];
        run(&mut made.d.s, "container.add_member", json!({"page": 1, "ids": [made.task], "container": to}));
    });
    assert_says(&lane, "task T (Pick): lane was ");
    let row = after(|made| made.d.set(1, made.task, "Cost", "13"));
    assert_eq!(row.len(), 1, "{row:#?}");
    assert_says(&row, "task T (Pick): row Cost was \"12.5 (");
    let place = after(|made| {
        let [x, _] = middle(&mut made.d, 1, made.task);
        let cell = json!({"page": 1, "id": made.task, "cell": "PinX", "formula": format!("{} in", x + 0.01)});
        run(&mut made.d.s, "sheet.set_cell", cell);
    });
    assert_says(&place, "task T (Pick): place was ");
    let answers = [id, lane, row, place];
    for (at, one) in answers.iter().enumerate() {
        assert!(answers.iter().skip(at + 1).all(|other| other != one), "{one:#?}");
    }
}

/// The file, changed by hand.
#[test]
fn a_changed_attribute_text_and_namespace_of_another_program_give_three_different_answers() {
    assert_eq!(between(FILE, FILE), [""; 0], "a file is what it is");
    let after = |old: &str, new: &str| between(FILE, &changed(FILE, old, new));
    let attribute = after(r#"acme:topic="pay""#, r#"acme:topic="ship""#);
    let text = after("s3cret", "0ther");
    let namespace = after("urn:example:beta", "urn:example:gamma");
    for (answer, things) in [(&attribute, vec!["Pay (T)"]), (&text, vec!["Pay (T)"]), (&namespace, vec!["(F)", "Pay (T)"])] {
        assert_eq!(answer.len(), things.len(), "{answer:#?}");
        things.into_iter().for_each(|thing| assert_says(answer, &format!("{thing}: settings was ")));
    }
    assert!(attribute != text && text != namespace && attribute != namespace);
    // A blank in a kept text is a part of it.
    assert_eq!(after("  two  ", " two ").len(), 1);
}

/// A prefix, the order of the attributes, the place of a declaration and CDATA are only ways to write one setting.
#[test]
fn another_way_to_write_a_setting_gives_no_answer_and_another_key() {
    let file = changed(FILE, r#"times="3""#, r#"times="3" after="9""#);
    let declared = changed(&file, r#" xmlns:beta="urn:example:beta""#, "");
    let declared = changed(&declared, "<beta:note ", r#"<beta:note xmlns:beta="urn:example:beta" "#);
    let declared = changed(&declared, "<beta:route ", r#"<beta:route xmlns:beta="urn:example:beta" "#);
    let ways = [
        file.replace("acme:", "a1:").replace("xmlns:acme=", "xmlns:a1="),
        changed(&file, r#"times="3" after="9""#, r#"after="9" times="3""#),
        changed(&declared, "<bpmndi:BPMNShape id=\"T_1\"", "<bpmndi:BPMNShape xmlns:beta=\"urn:example:beta\" id=\"T_1\""),
        changed(&file, "<![CDATA[a < b && c]]>", "a &lt; b &amp;&amp; c"),
    ];
    for way in &ways {
        assert_eq!(between(&file, way), [""; 0], "{way}");
    }
    let keys = |file: &str| settings::contents(drawing_of(file).doc()).into_keys().collect::<Vec<String>>();
    assert_ne!(keys(&file), keys(&ways[0]), "the key is made of the entry as it is written, so it is never what is compared");
}

/// A second message in the file with technical details, changed by hand.
#[test]
fn a_changed_attribute_text_and_reference_of_the_standard_give_three_different_answers() {
    let type_of_all = r#"<bpmn:itemDefinition id="Item" structureRef="ty:Order"/>"#;
    let file = changed(V1, type_of_all, &format!(r#"{type_of_all}<bpmn:message id="Late" name="Order late" itemRef="pay:Item"/>"#));
    assert_eq!(between(&file, &file), [""; 0], "a file is what it is");
    let after = |old: &str, new: &str| between(&file, &changed(&file, old, new));
    let attribute = after(r#"implementation="http://example.com/ship""#, r#"implementation="http://example.com/send""#);
    let text = after("2027-03-01T08:00:00Z", "2027-03-02T08:00:00Z");
    // What nothing names any more is the drawing's, and what is named now is not.
    let reference = after(r#"messageRef="pay:Msg""#, r#"messageRef="pay:Late""#);
    for (answer, things) in [(&attribute, vec!["Ship (T)"]), (&text, vec!["Wait (W)"]), (&reference, vec!["the drawing (drawing)", "Paid (S)"])] {
        assert_eq!(answer.len(), things.len(), "{answer:#?}");
        things.into_iter().for_each(|thing| assert_says(answer, &format!("{thing}: settings was ")));
    }
    assert!(attribute != text && text != reference && attribute != reference);
}

/// An entry names a root element by the key of its entry, and a key is no content. What the key leads to is, to the last entry.
#[test]
fn a_root_element_is_compared_by_what_it_holds_and_not_by_its_key() {
    let topic = |prefix: &str, value: &str| {
        let message = format!(r#"<bpmn:message xmlns:{prefix}="urn:example:acme" {prefix}:topic="{value}" id="Msg""#);
        changed(V1, r#"<bpmn:message id="Msg""#, &message)
    };
    let (one, other) = (topic("acme", "paid"), topic("a1", "paid"));
    let keys = |file: &str| settings::contents(drawing_of(file).doc()).into_keys().collect::<Vec<String>>();
    assert_ne!(keys(&one), keys(&other), "the message is written in another way, so its key is another and so is that of the event which names it");
    assert_eq!(between(&one, &other), [""; 0]);
    for (what, file) in [("the message", topic("a1", "late")), ("its type", changed(&one, "ty:Order", "ty:Bill"))] {
        let answer = between(&one, &file);
        assert_eq!(answer.len(), 1, "{what}: {answer:#?}");
        assert_says(&answer, "Paid (S): settings was ");
    }
}

/// Entries that lead to each other, or to none, are compared too.
#[test]
fn a_ring_of_entries_and_a_name_that_leads_to_none_are_compared() {
    let ring = |last: &str| {
        let entry = |key: &str, to: &str| format!(r#"<entry key="{key}"><part of="root"/><names id="M" entry="{to}"/></entry>"#);
        let mut d = Drawing::new();
        let held = parse(format!("<x>{}{}</x>", entry("a", "b"), entry("b", last)).as_bytes()).unwrap();
        d.by_hand(|doc| assert!(doc.set_diacraft_child_as_given(settings::ROW, Some(raw_element(&held).children))));
        settings::contents(d.doc())
    };
    let (ends, leads_on) = (ring("nowhere"), ring("a"));
    assert!(ends["a"].says_the_same_as(&leads_on["a"]), "the way ends where it would begin again");
    assert!(!leads_on["a"].says_the_same_as(&ends["b"]), "one entry further");
}

/// A key whose entry is lost is no setting that is the same.
#[test]
fn a_row_without_its_entry_is_not_the_same_as_one_that_has_it() {
    let mut d = drawing_of(FILE);
    let before = Told::of(&mut d);
    d.by_hand(|doc| assert!(doc.set_diacraft_child_as_given(settings::ROW, None)));
    let after = before.differences(&Told::of(&mut d));
    assert_eq!(after.len(), 4, "the drawing, its page, the task and the flow: {after:#?}");
    assert_says(&after, "\"an entry that is not there\"");
}

/// Every save says the direction of a gateway from its flows, so that the word that is kept may be another one, or none. What else the gateway keeps is compared.
#[test]
fn the_direction_that_a_gateway_keeps_is_not_compared_and_its_flows_are() {
    let gateway = r#" gatewayDirection="Diverging" default="F3">"#;
    let rich = changed(V1, gateway, &format!(r#"{gateway}<bpmn:documentation textFormat="text/html">Why</bpmn:documentation>"#));
    for file in [V1, rich.as_str()] {
        for word in ["Mixed", "Unspecified"] {
            assert_eq!(between(file, &changed(file, "Diverging", word)), [""; 0], "{word}");
        }
    }
    assert_says(&between(V1, &rich), "settings was ");
}

/// A role that no row can say is written after the others, wherever it stood. What a role says is compared.
#[test]
fn the_order_of_the_kept_roles_is_not_compared_and_what_they_say_is() {
    let (of_row, of_none) = (
        r#"<bpmn:potentialOwner id="o1" name="team"><bpmn:resourceRef>r1</bpmn:resourceRef></bpmn:potentialOwner>"#,
        r#"<bpmn:humanPerformer id="o2"><bpmn:resourceAssignmentExpression><bpmn:formalExpression>group(1)</bpmn:formalExpression></bpmn:resourceAssignmentExpression></bpmn:humanPerformer>"#,
    );
    let file = |roles: [&str; 2]| {
        let resource = changed(V1, r#"<bpmn:process id="Proc""#, r#"<bpmn:resource id="r1" name="Clerk"/><bpmn:process id="Proc""#);
        // The schema has the roles behind the flows of a step.
        let flows = "<bpmn:incoming>F3</bpmn:incoming>\n      <bpmn:incoming>F4</bpmn:incoming>";
        changed(&resource, flows, &format!("{flows}{}{}", roles[0], roles[1]))
    };
    assert_eq!(between(&file([of_none, of_row]), &file([of_row, of_none])), [""; 0]);
    assert_says(&between(&file([of_none, of_row]), &file([of_row, &of_none.replace("group(1)", "group(2)")])), "group(2)");
    assert_eq!(Journey::of(&mut drawing_of(&file([of_none, of_row]))).faults(), [""; 0]);
}

/// The id of a data object is a file's own affair, and who shares one is the drawing's.
#[test]
fn who_shares_a_data_object_is_compared_and_not_its_id() {
    let told = |objects: [&str; 3]| {
        let mut d = Drawing::new();
        for (name, object) in ["One", "Two", "Three"].into_iter().zip(objects) {
            let id = d.drop(1, "data-object", name);
            d.keep(&json!({"page": 1, "id": id}), "bpmn_object_id", object);
        }
        Told::of(&mut d)
    };
    let before = told(["ob", "ob", "own"]);
    assert_eq!(before.differences(&told(["data_1_object", "data_1_object", "data_3_object"])), [""; 0]);
    let apart = before.differences(&told(["ob", "other", "own"]));
    assert_eq!(apart.len(), 2, "{apart:#?}");
    let moved = before.differences(&told(["ob", "own", "own"]));
    assert_eq!(moved.len(), 3, "{moved:#?}");
}

#[test]
fn places_are_the_same_within_a_thousandth_of_a_unit() {
    let at = |x: f64| Said::Numbers(vec![x, 20.0]);
    assert!(Said::are_same(Some(&at(10.0)), Some(&at(10.001))));
    assert!(!Said::are_same(Some(&at(10.0)), Some(&at(10.0011))));
    assert!(!Said::are_same(Some(&at(10.0)), None));
}

#[test]
fn an_id_that_a_file_made_is_the_one_that_is_kept() {
    let (made, kept, other) = (Said::Made("process_1".into()), Said::Words("process_1".into()), Said::Words("Proc".into()));
    assert!(Said::are_same(Some(&made), Some(&kept)));
    assert!(Said::are_same(Some(&made), None), "the file has no such thing");
    assert!(!Said::are_same(Some(&made), Some(&other)));
    assert!(!Said::are_same(Some(&kept), Some(&made)), "an id that was kept is kept again");
}

/// The first exception is what every summary says that the file lacks.
#[test]
fn the_exceptions_are_the_three_of_the_rule_and_free_nothing_else() {
    let written = Written::from_json(&Made::new().d.export().answer["written"]).unwrap();
    let summary = written::words(&written).join(" ");
    assert!(summary.contains(EXCEPTIONS[0].words), "{summary}");
    let freed: Vec<Vec<&str>> = EXCEPTIONS.iter().map(|exception| exception.frees.iter().map(|free| free.fact).collect()).collect();
    let of_the_summary = vec!["font", "line style", "effect", "theme", "layer", "comments", "links"];
    assert_eq!(freed, [of_the_summary, vec!["drawn as", "path"], vec!["there", "pool"]]);

    let [leader, line, round, pool] = [LEADER, LINE, ROUND_ITS_LANES, "pool_1_2"].map(|word| Said::Words(word.to_owned()));
    assert!(is_free("drawn as", Some(&leader), Some(&line)) && !is_free("drawn as", Some(&line), Some(&leader)));
    assert!(is_free("pool", None, Some(&round)) && !is_free("pool", None, Some(&pool)) && !is_free("pool", Some(&pool), None));
    for fact in ["place", "id", "text", "kind", "lane", "row Cost", "documentation"] {
        assert!(!is_free(fact, None, Some(&line)), "{fact}");
    }
}

/// The third exception: lanes that stand in no pool come back in one, with what they hold. The strip of the pool stands before them, so that nothing has another place.
#[test]
fn lanes_without_a_pool_come_back_in_one() {
    let mut made = Made::new();
    let frame = id_at(&run(&mut made.d.s, "bpmn.graph", json!({"page": 1}))["pools"][0], "shape");
    let lists: Vec<u32> = {
        let told = run(&mut made.d.s, "swimlane.info", json!({"page": 1}));
        told["structures"].as_array().unwrap().iter().map(|structure| id_at(structure, "lane_list")).collect()
    };
    made.d.by_hand(|doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.shapes = page.shapes.iter().filter(|shape| shape.id != frame && !lists.contains(&shape.id)).cloned().collect();
    });
    let there = Journey::of(&mut made.d);
    assert_eq!([&there.lost, &there.told, &there.differences], [&Vec::<String>::new(); 3]);
    // From then on it is a pool like any other.
    Journey::of(&mut made.d.export().opened()).assert_whole("the lanes in their pool");
}
