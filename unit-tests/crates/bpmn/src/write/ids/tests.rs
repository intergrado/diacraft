use std::sync::Arc;

use diacraft_container::xml::{Node, parse};

use super::*;
use crate::model::{NamedRoot, Of, Part, Root, RootRef, Settings};
use crate::write::tests::make::{key, nodes, task, text};
use crate::write::tests::most::everything_at_its_limit;

#[test]
fn an_id_that_counts_as_taken_is_given_to_nothing_that_keeps_none() {
    let mut file = nodes(vec![task(1, ""), task(2, "")]);
    file.kept = vec![(key(2), text("T2"))];
    let ids = Ids::beside(&file, ["activity_1_1", "T2", "process_1_1"]);
    assert_eq!([ids.id(key(1)), ids.id(key(2)), ids.id(Key::PageProcess(1))], [Some("activity_1_1_1"), Some("T2"), Some("process_1")]);
    assert!(ids.replaced().is_empty() && ids.is_taken("process_1_1"));
}

#[test]
fn an_id_in_a_setting_counts_as_taken() {
    let mut file = nodes(vec![task(9, ""), task(10, ""), task(11, "")]);
    let attributes = vec![("xmlns:acme".to_owned(), "urn:acme".to_owned()), ("id".to_owned(), "activity_1_10".to_owned())];
    let content =
        br#"<acme:x xmlns:acme="urn:acme" id="activity_1_9" acme:id="process_1"><acme:y xml:id="activity_1_11"/><!--id="process_1"--></acme:x>"#;
    let part = Part { attributes, content: vec![Node::El(parse(content).unwrap())], ..Part::new(Of::Element) };
    let settings = Arc::new(Settings { parts: vec![part], ..Settings::default() });
    // Two that hold one id: it is the other program's, and both are written.
    file.pages[0].processes[0].content.nodes.iter_mut().for_each(|step| step.common.settings = Arc::clone(&settings));
    let ids = Ids::of(&file);
    assert_eq!([9, 10, 11].map(|shape| ids.id(key(shape)).unwrap()), ["activity_1_9_1", "activity_1_10_1", "activity_1_11_1"]);
    assert_eq!(ids.id(Key::PageProcess(1)), Some("process_1"));
    // One that a drawing keeps stays as it is.
    file.kept = vec![(key(9), text("activity_1_9"))];
    assert_eq!(Ids::of(&file).id(key(9)), Some("activity_1_9"));
}

/// A part whose details are `text`, and the root elements that they name.
fn details(of: Of, text: &str, names: &[(&str, usize)]) -> Settings {
    let part = Part { details: Some(parse(text.as_bytes()).unwrap()), ..Part::new(of) };
    let names = names.iter().map(|(id, place)| NamedRoot { id: crate::write::tests::make::text(id), root: RootRef::Place(*place) }).collect();
    Settings { parts: vec![part], names }
}

#[test]
fn an_id_in_the_details_is_kept_by_the_first_that_has_it() {
    let mut file = nodes(vec![task(1, ""), task(2, ""), task(3, "")]);
    let property = r#"<details><bpmn:property id="P"/><bpmn:property/><bpmn:ioSpecification id="Io"><acme:x id="P_2"/><bpmn:inputSet id="P"/></bpmn:ioSpecification></details>"#;
    for (step, shape) in file.pages[0].processes[0].content.nodes.iter_mut().zip(1..) {
        // The second task keeps `P` by its row, which the first one's details come before.
        step.common.settings = Arc::new(if shape == 2 { Settings::default() } else { details(Of::Element, property, &[]) });
    }
    file.kept = vec![(key(2), text("P")), (key(3), text("T3"))];
    let ids = Ids::of(&file);
    let inner = |shape: u32, child: usize| ids.inner((key(shape), Part::Itself), child).iter().map(ToString::to_string).collect::<Vec<_>>();
    use crate::write::part::Part;
    assert_eq!([inner(1, 0), inner(1, 1), inner(1, 2)], [vec!["P".to_owned()], Vec::new(), vec!["Io".to_owned(), "P_1".to_owned()]]);
    // `P_2` is the id of a setting, which nothing else gets.
    assert_eq!([inner(3, 0), inner(3, 2)], [vec!["P_3".to_owned()], vec!["Io_1".to_owned(), "P_4".to_owned()]]);
    assert_eq!((ids.replaced(), ids.id(key(3))), (&[key(2)][..], Some("T3")));
}

#[test]
fn of_two_root_elements_that_differ_the_later_gets_another_id_and_equal_ones_are_one() {
    let root = |text: &str| Root { id: crate::write::tests::make::text("Msg"), settings: details(Of::Root, text, &[]), is_of_document: false };
    let mut file = nodes(vec![task(1, ""), task(2, ""), task(3, "")]);
    let (sent, paid) = (r#"<details><bpmn:message id="Msg" name="Sent"/></details>"#, r#"<details><bpmn:message id="Msg" name="Paid"/></details>"#);
    file.roots = vec![root(paid), root(sent), root(sent)];
    for (step, place) in file.pages[0].processes[0].content.nodes.iter_mut().zip([1, 0, 2]) {
        step.common.settings = Arc::new(details(Of::Element, "<details/>", &[("Msg", place)]));
    }
    let ids = Ids::of(&file);
    let of =
        |place: usize| ids.inner((Key::Definitions, crate::write::part::Part::Root(place)), 0).iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!([ids.root(0), ids.root(1), ids.root(2)], [Some(0), Some(1), Some(1)]);
    // The first task leads to the one that was sent.
    assert_eq!([of(0), of(1), of(2)], [vec!["Msg_1".to_owned()], vec!["Msg".to_owned()], Vec::new()]);
}

#[test]
fn a_word_that_may_name_something_outside_is_given_to_nothing() {
    let mut file = nodes(vec![task(1, ""), task(2, "")]);
    file.pages[0].processes[0].content.nodes[0].common.settings = Arc::new(details(Of::Element, r#"<details calledElement="activity_1_2"/>"#, &[]));
    assert_eq!(Ids::of(&file).id(key(2)), Some("activity_1_2_1"));
}

/// How many ids are tried for `count` tasks that keep the ids of `kept`.
fn steps(count: u32, kept: impl Fn(u32) -> String) -> u64 {
    let mut file = nodes((1..=count).map(|shape| task(shape, "")).collect());
    file.kept = (1..=count).map(|shape| (key(shape), text(&kept(shape)))).collect();
    let ids = Ids::of(&file);
    // Each task and its shape, the process, the diagram, its plane and the root.
    assert_eq!(ids.taken.len(), 2 * usize::try_from(count).unwrap() + 4);
    ids.steps
}

#[test]
fn ids_that_are_all_alike_take_work_that_grows_with_their_number() {
    let alike = |_| "T1".to_owned();
    let (few, many) = (steps(500, alike), steps(5_000, alike));
    assert!(many <= 10 * few && many <= 3 * 5_000 + 10, "{few} and {many} steps");
    // The first asks for an id and for each that the others keep after it. No other does.
    let in_a_row = |shape| {
        if shape == 1 {
            "a:b".to_owned()
        } else if shape == 2 {
            "activity_1_1".to_owned()
        } else {
            format!("activity_1_1_{}", shape - 2)
        }
    };
    let (few, many) = (steps(500, in_a_row), steps(5_000, in_a_row));
    assert!(many <= 10 * few && many <= 4 * 5_000 + 10, "{few} and {many} steps");
}

/// A file with as much of everything as a file may hold at once costs at most 2.2 times what one with half of that does, in the ids that are tried and in the text that is made.
#[test]
fn twice_as_much_of_everything_is_twice_the_work() {
    let work = |part| {
        let file = everything_at_its_limit(part);
        let ids = Ids::of(&file);
        let written = crate::write::write(&file, &ids, None).unwrap();
        [ids.steps, u64::try_from(written.bytes.len()).unwrap()]
    };
    let (half, whole) = (work(2), work(1));
    // 5,000 shapes, 8,000 flows, 256 pools and 128 lanes, each with its place in the diagram.
    assert!(whole[0] >= 2 * 13_384, "{whole:?}");
    for (half, whole) in half.into_iter().zip(whole) {
        assert!(10 * whole <= 22 * half, "{half} and {whole}");
    }
}
