use super::{element, element_first, process, resource};
use crate::test_support::{Draft, task};
use crate::{Gateway, Kind};

fn named(name: &str, kind: Kind) -> (String, String) {
    let mut draft = Draft::new();
    draft.node(name, kind);
    (element(&draft.model.nodes[0]), element_first(&draft.model.nodes[0]))
}

#[test]
fn an_element_has_its_name_or_its_kind() {
    assert_eq!(named("check order", task()), ("check order".into(), "check order".into()));
    assert_eq!(named("", task()), ("an activity without a name".into(), "An activity without a name".into()));
    assert_eq!(named(" \n\t", Kind::Gateway(Gateway::Parallel)).1, "A parallel gateway without a name");
}

#[test]
fn a_name_stands_in_one_line() {
    assert_eq!(resource("  Clerk of\r\n the\u{0} office "), "Clerk of the office");
    assert_eq!(resource("\u{7}"), "a resource without a name");
}

#[test]
fn a_process_without_a_name_is_the_process() {
    assert_eq!((process("Orders\n"), process(" ")), ("Orders".to_owned(), "the process".to_owned()));
}

/// A letter with an accent is two bytes here, and an emoji four.
#[test]
fn a_long_name_is_cut_between_characters() {
    let (fits, long) = ("é".repeat(64), "🙂".repeat(65));
    assert_eq!(resource(&fits), fits);
    assert_eq!(resource(&long), format!("{}…", "🙂".repeat(63)));
    let words = format!("{} {}", "a".repeat(40), "b".repeat(40));
    assert_eq!(resource(&words), format!("{} {}…", "a".repeat(40), "b".repeat(22)));
    let gap = format!("{} b", "a".repeat(63));
    assert_eq!(resource(&gap), format!("{}…", "a".repeat(63)));
    for name in [&fits, &long, &words, &gap] {
        assert!(resource(name).chars().count() <= 64, "{name}");
    }
}
