//! Which pages a run has, and pages that lead to each other.

use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;
use crate::solutions::process::simulation::fixtures::{CALL, COLLAPSED, EXPANDED, TASK, element, graph};

/// A page whose elements lead to the pages at `leads`.
fn leading(leads: &[usize]) -> Page {
    let count = leads.len();
    Page { graph: ProcessGraph::default(), holds: vec![false; count], content: leads.iter().copied().map(Some).collect() }
}

/// The ring among pages that each lead to those at `leads`.
fn ring_of(leads: &[&[usize]]) -> Option<Vec<usize>> {
    ring(&leads.iter().map(|leads| leading(leads)).collect::<Vec<_>>())
}

#[test]
fn a_ring_is_told_in_its_order_from_where_the_way_comes_back_to() {
    assert_eq!(ring_of(&[&[1], &[2], &[0]]), Some(vec![0, 1, 2]));
    assert_eq!(ring_of(&[&[1], &[2], &[1]]), Some(vec![1, 2]), "the page before the ring is no part of it");
    assert_eq!(ring_of(&[&[0]]), Some(vec![0]));
    assert_eq!(ring_of(&[&[1, 2], &[], &[3], &[2]]), Some(vec![2, 3]));
}

#[test]
fn a_page_used_twice_is_no_ring() {
    assert_eq!(ring_of(&[&[]]), None);
    assert_eq!(ring_of(&[&[1, 1], &[]]), None);
    assert_eq!(ring_of(&[&[1, 2], &[3], &[3], &[]]), None);
}

#[test]
fn a_long_way_of_pages_is_walked_and_the_ring_at_its_end_is_found() {
    let far = 20_000;
    let mut pages: Vec<Page> = (1..far).map(|next| leading(&[next])).collect();
    pages.push(leading(&[]));
    assert_eq!(ring(&pages), None);
    pages.pop();
    pages.push(leading(&[far - 2]));
    assert_eq!(ring(&pages), Some(vec![far - 2, far - 1]));
}

#[test]
fn names_are_joined_as_a_person_says_them() {
    let names = |all: &[&str]| all.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    assert_eq!(joined(&[], 0), "");
    assert_eq!(joined(&names(&["Pay"]), 1), "Pay");
    assert_eq!(joined(&names(&["Pay", "Check"]), 2), "Pay and Check");
    assert_eq!(joined(&names(&["Pay", "Check", "Pack"]), 3), "Pay, Check and Pack");
    assert_eq!(joined(&names(&["Pay", "Check"]), 3), "Pay, Check and 1 other");
    assert_eq!(joined(&names(&["Pay", "Check"]), 9), "Pay, Check and 7 others");
}

/// The page that an element of the kind `kind` which is linked to the page 2 has as its content. A task stands in it when `is_full`.
fn content_of(kind: ElementKind, is_full: bool) -> Option<u32> {
    let mut linked = element(1, kind, "A");
    linked.subprocess = SubProcessLink::Page(2);
    let mut inner = element(2, TASK, "B");
    inner.scope = is_full.then_some(0);
    let doc = DocBuilder::new().page(1, PageBuilder::new()).page(2, PageBuilder::new()).build();
    content_page(&graph(vec![linked, inner], Vec::new()), &mut Links::new(&doc), 0)
}

#[test]
fn a_page_is_the_content_of_a_sub_process_that_holds_nothing_itself_and_calls_no_other() {
    assert_eq!(content_of(COLLAPSED, false), Some(2));
    assert_eq!(content_of(EXPANDED, false), Some(2));
    assert_eq!(content_of(EXPANDED, true), None, "what stands in it is its content");
    assert_eq!(content_of(CALL, false), None);
    assert_eq!(content_of(TASK, false), None);
}
