//! What a detail says of its type with `xsi:type`: the prefix stands for the same in the drawing, where each detail stands alone, and in the file.

use std::collections::BTreeSet;

use super::law::SEEDS;
use super::maker::Maker;
use super::places::{Holder, places, put, whole};
use super::*;

const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The prefixes of the names in `el` and of the types it says that neither it nor `declared`, those declared round it, declares.
fn undeclared(el: &El, declared: &[&str], found: &mut BTreeSet<String>) {
    let own = el.attrs.iter().filter_map(|(name, _)| name.strip_prefix("xmlns:"));
    let declared: Vec<&str> = declared.iter().copied().chain(own).collect();
    let names = el.attrs.iter().map(|(name, _)| name.as_str()).filter(|name| !name.starts_with("xmlns"));
    let used = names.chain([el.name.as_str()]).chain(el.attr("xsi:type"));
    let prefixes = used.filter_map(|name| name.split_once(':')).map(|(prefix, _)| prefix);
    found.extend(prefixes.filter(|prefix| !declared.contains(prefix)).map(str::to_owned));
    el.elements().for_each(|child| undeclared(child, &declared, found));
}

/// Every type that `el` or an element in it says it is of.
fn types(el: &El) -> Vec<String> {
    let own = el.attr("xsi:type").map(str::to_owned).into_iter();
    own.chain(el.elements().flat_map(types)).collect()
}

#[test]
fn every_detail_that_the_tests_make_declares_each_prefix_it_has() {
    let file = whole();
    let plain = root(&file);
    let mut said = BTreeSet::new();
    for seed in 0..SEEDS {
        let mut maker = Maker::new(seed);
        let roots = maker.roots();
        let mut made: Vec<El> = roots.iter().map(|root| root.settings.parts[0].details.clone().unwrap()).collect();
        made.extend(places(&plain, &file).into_iter().map(|place| maker.details(place.el, true)));
        for details in &made {
            let mut found = BTreeSet::new();
            // An attribute counts on what the holder of the details declares, and a child stands alone.
            undeclared(&El { children: Vec::new(), ..details.clone() }, &[], &mut found);
            details.elements().for_each(|child| undeclared(child, &[], &mut found));
            assert!(found.is_empty(), "seed {seed}: {found:?} in {details:?}");
            said.extend(types(details));
        }
    }
    let every = ["bpmn:tExpression", "bpmn:tFormalExpression", "bpmn:tProperty"];
    assert_eq!(said, BTreeSet::from(every.map(str::to_owned)));
}

#[test]
fn each_type_that_a_detail_says_is_in_a_file_that_declares_the_prefix_once() {
    let date = r#"<bpmn:timeDate xmlns:xsi="INSTANCE" xsi:type="bpmn:tFormalExpression">2027-01-01</bpmn:timeDate>"#;
    let desk = r#"<bpmn:partitionElement xmlns:xsi="INSTANCE" xsi:type="bpmn:tProperty" id="Desk" name="desk"/>"#;
    let cases = [
        (key(61), Of::Definition { n: 1, kind: Trigger::Timer }, format!("<details>{date}</details>"), "bpmn:tFormalExpression"),
        (key(42), Of::Condition, r#"<details xmlns:xsi="INSTANCE" xsi:type="bpmn:tExpression"/>"#.to_owned(), "bpmn:tExpression"),
        (key(4), Of::Element, format!("<details>{desk}</details>"), "bpmn:tProperty"),
    ];
    for (at, of, text, says) in cases {
        // A drawing may hold one without the declaration too: every file has it.
        for text in [text.replace("INSTANCE", INSTANCE), text.replace(" xmlns:xsi=\"INSTANCE\"", "")] {
            let Ok(parsed) = parse(text.as_bytes()) else { panic!("{text}") };
            let part = Part { details: Some(parsed), ..Part::new(of) };
            let (text, told) = kept(&put(&whole(), vec![(Holder::Of(at), part)]));
            assert!(told.left_out.is_empty() && told.written == 1, "{says}: {told:?}\n{text}");
            assert_eq!(text.matches("xmlns:xsi=").count(), 1, "{says}: {text}");
            let written = parse(text.as_bytes()).unwrap();
            assert_eq!(written.attr("xmlns:xsi"), Some(INSTANCE));
            let mut found = BTreeSet::new();
            undeclared(&written, &[], &mut found);
            assert!(found.is_empty() && types(&written).iter().any(|said| said == says), "{says}: {found:?}\n{text}");
        }
    }
}
