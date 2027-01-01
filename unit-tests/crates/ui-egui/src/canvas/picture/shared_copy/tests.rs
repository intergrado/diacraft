use super::*;
use diacraft_testkit::fixtures::blank_session;

fn holding(revision: u64) -> Pictures {
    let mut pictures = Pictures::new();
    let doc = blank_session().document().unwrap().clone();
    pictures.doc = Some((pictures.generation, revision, Arc::new(doc)));
    pictures
}

fn copy(pictures: &Pictures) -> Option<*const diacraft_engine::doc::Document> {
    pictures.doc.as_ref().map(|(.., doc)| Arc::as_ptr(doc))
}

#[test]
fn a_view_with_no_copy_takes_that_of_the_other() {
    let (mut one, mut other) = (holding(7), Pictures::new());
    other.generation = 4;
    one.share_copy(&mut other, 7);
    assert_eq!(copy(&one), copy(&other));
    assert_eq!(other.doc.as_ref().map(|(generation, at, _)| (*generation, *at)), Some((4, 7)), "it is of the taker's own generation");
    let mut third = Pictures::new();
    third.share_copy(&mut one, 7);
    assert_eq!(copy(&third), copy(&one), "whichever of the two has it");
}

#[test]
fn an_older_copy_serves_nobody() {
    let (mut one, mut other) = (holding(6), Pictures::new());
    one.share_copy(&mut other, 7);
    assert_eq!(copy(&other), None);
}
