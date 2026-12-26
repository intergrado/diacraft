use diacraft_testkit_base::rng::SplitMix;

use super::*;
use crate::names::{BOUNDS, MODEL};

#[test]
fn a_prefix_of_the_writer_stands_for_its_own_namespace_alone() {
    let mut prefixes = Prefixes::new();
    assert!(prefixes.bind("dc", BOUNDS) && prefixes.bind("bpmn", MODEL) && prefixes.bind("xml", XML));
    assert!(!prefixes.bind("dc", "urn:x") && !prefixes.bind("xml", "urn:x") && !prefixes.bind("a", ""));
    // The simulation's stands for nothing at the root, and no setting may say otherwise.
    assert!(!prefixes.bind("bpsim", "urn:x") && !prefixes.has("bpsim", ""));
    assert!(prefixes.into_added().is_empty());
}

#[test]
fn an_attribute_keeps_its_prefix_or_gets_the_first_free_one_of_its_namespace() {
    let mut prefixes = Prefixes::new();
    assert_eq!(prefixes.for_attribute("acme", "urn:acme").as_deref(), Some("acme"));
    assert!(prefixes.bind("ns1", "urn:one"));
    assert_eq!(prefixes.for_attribute("dc", "urn:two").as_deref(), Some("ns2"));
    assert_eq!(prefixes.for_attribute("acme", "urn:two").as_deref(), Some("ns2"));
    assert_eq!(prefixes.for_attribute("dc", "urn:one").as_deref(), Some("ns1"));
    let added = [("acme", "urn:acme"), ("ns1", "urn:one"), ("ns2", "urn:two")];
    assert_eq!(prefixes.into_added(), added.map(|(prefix, uri)| (prefix.to_owned(), uri.to_owned())));
}

#[test]
fn past_48_prefixes_an_attribute_gets_one_of_seven_more() {
    let mut prefixes = Prefixes::new();
    for number in 0..MOST_KEPT {
        assert!(prefixes.bind(&format!("p{number}"), &format!("urn:{number}")));
    }
    assert!(!prefixes.bind("q", "urn:q"));
    let names: Vec<String> = (0..=MOST_MADE).filter_map(|number| prefixes.for_attribute("q", &format!("urn:q:{number}"))).collect();
    assert_eq!(names, ["ns1", "ns2", "ns3", "ns4", "ns5", "ns6", "ns7"]);
    // With the writer's own, its default namespace and the simulation's, they are as many as the reader takes.
    assert_eq!(prefixes.count() + SPACES.len() + 2, crate::limits::MAX_DECLARATIONS_EACH);
}

#[test]
fn what_did_not_fit_leaves_no_prefix_behind() {
    let mut prefixes = Prefixes::new();
    prefixes.bind("a", "urn:a");
    let before = prefixes.count();
    prefixes.bind("b", "urn:b");
    prefixes.for_attribute("dc", "urn:c");
    assert_eq!(prefixes.since(before).len(), 2);
    prefixes.back_to(before);
    assert!(prefixes.since(before).is_empty() && !prefixes.has("b", "urn:b") && prefixes.bind("b", "urn:other") && prefixes.bind("ns1", "urn:d"));
}

#[test]
fn whatever_is_asked_for_a_prefix_stands_for_one_namespace_and_the_root_has_room() {
    let mut rng = SplitMix(31);
    let names = ["dc", "bpmn", "bpsim", "xml", "ns1", "ns2", "ns7", "ns8", "ns10", "ns", "a", "b", "c"];
    for _ in 0..200 {
        let mut prefixes = Prefixes::new();
        let mut said: HashMap<String, String> = HashMap::new();
        for _ in 0..100 {
            let prefix = if rng.below(3) == 0 { format!("p{}", rng.below(60)) } else { names[rng.below(names.len())].to_owned() };
            let uri = format!("urn:{}", rng.below(12));
            let got = if rng.below(2) == 0 { prefixes.for_attribute(&prefix, &uri) } else { prefixes.bind(&prefix, &uri).then_some(prefix) };
            if let Some(got) = got {
                assert!(prefixes.has(&got, &uri), "{got}");
                assert_eq!(said.entry(got).or_insert_with(|| uri.clone()), &uri);
            }
        }
        assert!(prefixes.count() <= MOST_KEPT + MOST_MADE);
        assert_eq!(prefixes.count(), prefixes.into_added().into_iter().collect::<HashMap<_, _>>().len());
    }
}

#[test]
fn an_element_declares_a_prefix_itself_that_stands_for_something_else_outside() {
    let mut prefixes = Prefixes::new();
    prefixes.enter(2);
    assert_eq!(prefixes.declare(2, "ty", "urn:one"), Some(Declared::Outside));
    prefixes.enter(3);
    assert_eq!(prefixes.declare(3, "ty", "urn:two"), Some(Declared::Here));
    assert!(prefixes.has("ty", "urn:two") && !prefixes.has("ty", "urn:one") && !prefixes.bind("ty", "urn:one"));
    // The same again needs nothing more, and one element has one meaning for it.
    assert_eq!([prefixes.declare(3, "ty", "urn:two"), prefixes.declare(3, "ty", "urn:one")], [Some(Declared::Outside), None]);
    prefixes.enter(4);
    assert_eq!([prefixes.declare(4, "ty", "urn:two"), prefixes.declare(4, "ty", "urn:one")], [Some(Declared::Outside), Some(Declared::Here)]);
    // The next element beside them is in none of them.
    prefixes.enter(3);
    assert!(prefixes.has("ty", "urn:one"));
    assert_eq!(prefixes.into_added(), [("ty".to_owned(), "urn:one".to_owned())]);
}

#[test]
fn no_element_gives_a_prefix_of_the_writer_another_meaning() {
    let mut prefixes = Prefixes::new();
    prefixes.enter(2);
    assert_eq!(["bpmn", "dc", "xml", ""].map(|prefix| prefixes.declare(2, prefix, "urn:x")), [None; 4]);
    assert_eq!([prefixes.declare(2, "bpmn", MODEL), prefixes.declare(2, "a", "")], [Some(Declared::Outside), None]);
    let before = prefixes.count_inside();
    prefixes.declare(2, "a", "urn:a");
    assert_eq!(prefixes.declare(2, "bpsim", "urn:x"), Some(Declared::Here));
    prefixes.back_inside(before);
    assert!(!prefixes.has("bpsim", "urn:x"));
}

#[test]
fn a_prefix_that_is_made_for_a_namespace_is_the_same_each_time() {
    let mut prefixes = Prefixes::new();
    assert_eq!(["urn:a", "urn:b", "urn:a"].map(|uri| prefixes.made(uri)), ["ns1", "ns2", "ns1"].map(|prefix| Some(prefix.to_owned())));
}
