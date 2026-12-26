use super::super::fixtures::{drawing, three_tasks};
use super::*;

#[test]
fn every_page_and_every_group_is_looked_through_and_an_activity_counts_once() {
    let doc = three_tasks();
    let usage = Usage::of(&doc).unwrap();
    assert_eq!(usage.activities.len(), 3);
    assert_eq!(usage.told(&List::read(&doc)), (vec![3, 1], vec![("Boss".to_owned(), 1)]));
    assert_eq!((usage.count("CLERK"), usage.count("Auditor")), (3, 0));
}

#[test]
fn a_drawing_without_activities_names_nobody() {
    let doc = drawing(&[("BpmnResource_1", "Clerk")]);
    assert_eq!(Usage::of(&doc).unwrap().told(&List::read(&doc)), (vec![0], Vec::new()));
}

#[test]
fn a_drawing_of_more_shapes_than_are_looked_through_is_refused_in_words() {
    let doc = three_tasks();
    assert!(Usage::within(&doc, 5).is_ok());
    let refused = Usage::within(&doc, 4).err().map(|problem| problem.message);
    assert_eq!(refused.as_deref(), Some("The drawing has too many shapes to look through for its resources."));
}
