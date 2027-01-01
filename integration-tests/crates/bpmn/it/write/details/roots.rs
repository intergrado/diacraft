//! The root elements that details name: each once, in the order of their use, and none that nothing names any more.

use super::*;

const SENT: &str = r#"<bpmn:message id="Msg" name="Sent" itemRef="Item"/>"#;
const PAID: &str = r#"<bpmn:message id="Msg" name="Paid" itemRef="Item"/>"#;
const ITEM: &str = r#"<bpmn:itemDefinition id="Item"/>"#;

/// An event that waits for the message at `place`.
fn waits(shape: u32, place: usize) -> Node {
    told(shape, Position::Intermediate, Trigger::Message, r#"<details messageRef="Msg"/>"#, &[("Msg", place)])
}

fn file_of(steps: Vec<Node>, roots: Vec<Root>) -> File {
    File { roots, ..nodes(steps) }
}

/// The ids and the names of the root elements of `file`, in its order, and what each message definition names.
fn found(file: &File) -> (Vec<String>, Vec<Option<String>>) {
    let root = root(file);
    let kinds = ["message", "itemDefinition", "error", "interface", "signal"];
    let roots = root.elements().filter(|el| kinds.contains(&el.local()));
    let words = roots.map(|el| format!("{} {} {}", el.local(), el.attr("id").unwrap_or_default(), el.attr("name").unwrap_or_default()));
    let named = all(&root, "bpmn:messageEventDefinition").iter().map(|el| el.attr("messageRef").map(str::to_owned)).collect();
    (words.map(|word| word.trim().to_owned()).collect(), named)
}

fn words(of: &[&str]) -> Vec<String> {
    of.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn of_two_messages_with_one_id_the_later_gets_another_and_each_event_names_its_own() {
    let named = |ids: [&str; 2]| ids.map(|id| Some(id.to_owned())).to_vec();
    let roots = vec![rooted(PAID, &[("Item", 2)]), rooted(SENT, &[("Item", 2)]), rooted(ITEM, &[])];
    let file = file_of(vec![waits(1, 1), waits(2, 0)], roots);
    assert_eq!(found(&file), (words(&["itemDefinition Item", "message Msg Sent", "message Msg_1 Paid"]), named(["Msg", "Msg_1"])));
    assert_eq!(kept(&file).1, Details { written: 5, left_out: Vec::new() });
    // When both files say the same of it, it is one, though each came with a data type of its own.
    let roots = vec![rooted(SENT, &[("Item", 2)]), rooted(SENT, &[("Item", 3)]), rooted(ITEM, &[]), rooted(ITEM, &[])];
    let file = file_of(vec![waits(1, 1), waits(2, 0)], roots);
    assert_eq!(found(&file), (words(&["itemDefinition Item", "message Msg Sent"]), named(["Msg", "Msg"])));
}

#[test]
fn a_root_element_that_nothing_names_any_more_is_not_written_but_those_of_the_document_are() {
    let roots = |of_file: bool| {
        let first = if of_file { rooted(SENT, &[]) } else { rooted(r#"<bpmn:message id="M1"/>"#, &[]) };
        vec![
            first,
            of_document(r#"<bpmn:message id="M2" itemRef="Item"/>"#, &[("Item", 3)]),
            of_document(r#"<bpmn:error id="E"/>"#, &[]),
            rooted(ITEM, &[]),
        ]
    };
    let (with_event, named) =
        found(&file_of(vec![told(1, Position::End, Trigger::Message, r#"<details messageRef="M1"/>"#, &[("M1", 0)])], roots(false)));
    assert_eq!(with_event, words(&["itemDefinition Item", "message M1", "message M2", "error E"]));
    assert_eq!(named, [Some("M1".to_owned())]);
    // The event is deleted.
    let without = file_of(vec![task(1, "")], roots(false));
    assert_eq!(found(&without).0, words(&["itemDefinition Item", "message M2", "error E"]));
    assert_eq!(kept(&without).1, Details { written: 3, left_out: Vec::new() });
}

#[test]
fn kept_root_elements_of_one_kind_stand_in_the_order_of_their_first_use() {
    let message = |id: &str| rooted(&format!("<bpmn:message id=\"{id}\"/>"), &[]);
    let waits =
        |shape, id: &str, place| told(shape, Position::Intermediate, Trigger::Message, &format!("<details messageRef=\"{id}\"/>"), &[(id, place)]);
    let last = Root { is_of_document: true, ..message("D") };
    let mut file =
        file_of(vec![waits(1, "C", 3), waits(2, "A", 1), waits(3, "C", 3), waits(4, "B", 2)], vec![last, message("A"), message("B"), message("C")]);
    assert_eq!(found(&file).0, words(&["message C", "message A", "message B", "message D"]));
    // One that a shape shows stands before them.
    file.messages = vec![make::common(key(9), "Drawn")];
    file.pages[0].diagram.shapes.push(shape(key(9), (0.0, 0.0, 20.0, 14.0)));
    assert_eq!(found(&file).0.first().map(String::as_str), Some("message message_1_9 Drawn"));
}

#[test]
fn a_message_that_a_shape_shows_too_is_written_from_the_drawing() {
    let mut file = file_of(vec![waits(1, 0)], vec![rooted(SENT, &[("Item", 1)]), rooted(ITEM, &[])]);
    file.messages = vec![make::common(key(9), "Bill")];
    file.messages[0].settings = held(vec![details(Of::Element, r#"<details itemRef="Item"/>"#)], &[("Item", 1)]);
    file.pages[0].diagram.shapes.push(shape(key(9), (0.0, 0.0, 20.0, 14.0)));
    file.kept = vec![(key(9), text("Msg"))];
    assert_eq!(found(&file), (words(&["itemDefinition Item", "message Msg Bill"]), vec![Some("Msg".to_owned())]));
    assert_eq!(kept(&file).1, Details { written: 3, left_out: Vec::new() });
}

#[test]
fn an_operation_leads_to_its_interface_which_is_written_once_with_what_it_names() {
    let operations: String =
        (0..100).map(|at| format!("<bpmn:operation id=\"O{at}\" name=\"o\"><bpmn:inMessageRef>Msg</bpmn:inMessageRef></bpmn:operation>")).collect();
    let service = |shape: u32| {
        let kind = make::activity(Work::Task { task: Task::Service, script: text("") });
        let id = format!("O{}", shape - 1);
        with(node(shape, "", kind), Of::Element, &format!("<details operationRef=\"{id}\"/>"), &[(&id, 0)])
    };
    let roots = vec![
        rooted(&format!("<bpmn:interface id=\"I\" name=\"i\">{operations}</bpmn:interface>"), &[("Msg", 1)]),
        rooted(SENT, &[("Item", 2)]),
        rooted(ITEM, &[]),
    ];
    let file = file_of((1..=100).map(service).collect(), roots);
    let root = root(&file);
    assert_eq!(["bpmn:interface", "bpmn:message", "bpmn:operation"].map(|name| all(&root, name).len()), [1, 1, 100]);
    let named: Vec<&str> = all(&root, "bpmn:serviceTask").iter().filter_map(|step| step.attr("operationRef")).collect();
    assert_eq!(named, (0..100).map(|at| format!("O{at}")).collect::<Vec<_>>());
    assert_eq!(kept(&file).1, Details { written: 103, left_out: Vec::new() });
}

#[test]
fn what_requires_a_root_element_that_is_left_out_goes_with_it() {
    // The message is of a kind that the schema does not know, so the operation lacks what it has to have, and so does the interface.
    let interface = r#"<bpmn:interface id="I" name="i"><bpmn:operation id="O" name="o"><bpmn:inMessageRef>Msg</bpmn:inMessageRef></bpmn:operation></bpmn:interface>"#;
    let kind = make::activity(Work::Task { task: Task::Service, script: text("") });
    let step = with(node(1, "", kind), Of::Element, r#"<details operationRef="O" startQuantity="2"/>"#, &[("O", 0)]);
    let bad = rooted(r#"<bpmn:message id="Msg" unknown="s3cret"/>"#, &[]);
    let file = file_of(vec![step], vec![rooted(interface, &[("Msg", 1)]), bad]);
    let (text, told) = kept(&file);
    assert!(!text.contains("interface") && !text.contains("operationRef") && text.contains("startQuantity=\"2\""));
    assert_eq!(told, Details { written: 1, left_out: vec![key(1)] });
}
