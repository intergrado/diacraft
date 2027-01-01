//! Entries whose details were made to do harm, in a drawing that is saved as BPMN: the file has what is a detail of its element, and no element of the model comes from
//! one.

use super::whole;
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::{V1, left, written};
use crate::io::formats::bpmnfile::settings::{SECRET, keys};
use crate::io::formats::bpmnfile::settings_round::hostile::{WORDS, five_tasks};
use crate::io::formats::bpmnfile::settings_round::{drawing_of, exported, hold};
use crate::support::native_common::{Dir, opened};

const MODEL: &str = r#"xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL""#;

/// What the details of a part hold that no part has as a detail: steps, flows, lanes, pools and processes, what a diagram and DiaCraft write, attributes that nothing has, and what is no element.
fn of_the_model() -> String {
    let elements = [
        r#"<bpmn:task SPACES id="evil" name="s3cret"/>"#,
        r#"<bpmn:startEvent SPACES id="evil1" name="s3cret"/>"#,
        r#"<bpmn:sequenceFlow SPACES id="evil2" sourceRef="S" targetRef="T"/>"#,
        r#"<bpmn:laneSet SPACES id="evil3"><bpmn:lane id="evil4" name="s3cret"/></bpmn:laneSet>"#,
        r#"<bpmn:participant SPACES id="evil5" name="s3cret"/>"#,
        r#"<bpmn:process SPACES id="evil6" name="s3cret"/>"#,
        r#"<bpmn:definitions SPACES id="evil7"/>"#,
        r#"<bpmndi:BPMNShape xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" id="evil8" bpmnElement="T"/>"#,
        r#"<diacraft:shapeData xmlns:diacraft="urn:app.diacraft:extension"><diacraft:row name="Evil" value="s3cret"/></diacraft:shapeData>"#,
        r#"<acme:x xmlns:acme="urn:example:acme">s3cret</acme:x>"#,
    ];
    let elements = elements.concat().replace("SPACES", MODEL);
    format!(
        r#"<details {MODEL} evil="s3cret" bpmn:id="evil" sourceRef="S" processRef="evil">s3cret{elements}<!-- s3cret --><?evil s3cret?></details>"#
    )
}

fn entry(key: &str, inside: &str) -> String {
    format!(r#"<entry xmlns="urn:app.diacraft:extension" key="{key}">{inside}</entry>"#)
}

/// The file of the drawing whose task T has the entry `inside`, beside `more` entries, and the count of the holders and the details that its summary tells.
fn of_a_task(inside: &str, more: &str) -> (String, Option<u64>, u64) {
    let dir = Dir::new();
    let entries = [entry("a", inside).as_str(), &entry("c", ""), &entry("ab", ""), more].concat();
    let mut s = opened(&dir.write("a.vsdx", &five_tasks(&entries)));
    let (file, answer) = exported(&mut s);
    assert!(!answer.to_string().contains(SECRET) && !answer.to_string().contains("evil"), "{answer}");
    assert_eq!(file.matches("<bpmn:task ").count(), 5, "{file}");
    // The file is one that opens.
    drawing_of(&file);
    (file, left(&answer).map(|(count, _)| count), written(&answer))
}

#[test]
fn bpmndet_v18_of_a_step_and_a_lane_in_the_details_of_a_task_nothing_is_written() {
    let (without, ..) = of_a_task("", "");
    let evil = format!(r#"<bpmn:task {MODEL} id="evil" name="{SECRET}"/><bpmn:laneSet {MODEL} id="evil2"/>"#);
    let (file, left, written) = of_a_task(&format!(r#"<part of="element"><details name="x" startQuantity="3">{evil}</details></part>"#), "");
    assert_eq!((left, written), (Some(1), 1));
    assert_eq!(file.matches(r#" startQuantity="3""#).count(), 1, "{file}");
    assert_eq!(file.replace(r#" startQuantity="3""#, ""), without);
}

#[test]
fn bpmndet_v18_a_ring_a_name_that_leads_nowhere_and_an_id_with_a_quote_end_and_write_nothing() {
    let (without, ..) = of_a_task("", "");
    let root = |key: &str, id: &str, next: &str| {
        entry(
            key,
            &format!(r#"<part of="root"><details><bpmn:message {MODEL} id="{id}" name="{id}"/></details></part><names id="Next" entry="{next}"/>"#),
        )
    };
    let ring = [root("one", "One", "two"), root("two", "Two", "one")].concat();
    let names = concat!(
        r#"<names id="One" entry="one"/><names id="Two" entry="two"/><names id="Gone" entry="nowhere"/>"#,
        r#"<names id="x&quot; y=&quot;" entry="one"/><names/><names id="T" entry="a"/>"#
    );
    // The word that says what the element was is a mebibyte, and nobody knows the word of the second part.
    let long = SECRET.repeat((1 << 20) / SECRET.len());
    let inside = format!(
        r#"<part of="element" was="{long}"><details implementation="{SECRET}"/></part><part of="nobody"><details startQuantity="9"/></part>{names}"#
    );
    let (file, left, written) = of_a_task(&inside, &ring);
    assert_eq!((file, left, written), (without, Some(1), 0));

    // What the task says of a message in the ring is written, and the message once.
    let operation = format!(
        r#"<part of="root"><details><bpmn:interface {MODEL} id="If" name="i"><bpmn:operation id="Op" name="o"><bpmn:inMessageRef>One</bpmn:inMessageRef></bpmn:operation></bpmn:interface></details></part>"#
    );
    let interface = entry("if", &format!(r#"{operation}<names id="One" entry="one"/>"#));
    let inside = r#"<part of="element"><details><bpmn:property xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" id="Pr" itemSubjectRef="Ty"/></details></part><names id="Ty" entry="ty"/>"#;
    let kind =
        entry("ty", &format!(r#"<part of="root"><details><bpmn:itemDefinition {MODEL} id="Ty"/></details></part><names id="If" entry="if"/>"#));
    let (file, left, written) = of_a_task(inside, &[ring, interface, kind].concat());
    assert_eq!((left, written), (None, 2));
    assert_eq!(["<bpmn:itemDefinition ", "<bpmn:message ", "<bpmn:interface "].map(|root| file.matches(root).count()), [1, 0, 0], "{file}");
}

/// Whatever part of an entry holds an element of the model as a detail, on whatever holder, the file is the one without the entries, byte for byte.
#[test]
fn no_detail_of_any_part_adds_an_element_of_the_model_to_the_file() {
    let mut s = drawing_of(V1);
    let keys = keys(doc(&s));
    assert_eq!(keys.len(), 9, "seven holders and two root elements");
    hold(&mut s, "");
    let without = whole(&mut s);

    let parts: String = WORDS.iter().map(|word| format!(r#"<part of="{word}">{}</part>"#, of_the_model())).collect();
    let entries: String = keys.iter().map(|key| entry(key, &format!(r#"{parts}<names id="evil" entry="{key}"/>"#))).collect();
    hold(&mut s, &entries);
    let (file, answer) = exported(&mut s);
    assert_eq!(file, without);
    assert_eq!((left(&answer).map(|(count, _)| count), written(&answer)), (Some(7), 0));
    assert!(!answer.to_string().contains(SECRET) && !answer.to_string().contains("evil"), "{answer}");
}
