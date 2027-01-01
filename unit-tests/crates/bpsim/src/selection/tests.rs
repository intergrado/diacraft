use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

fn choice(name: &str, quantity: u32) -> Choice {
    Choice { name: name.to_owned(), quantity }
}

#[test]
fn the_form_is_read_with_blanks_between_its_parts() {
    let one = Selection { choices: vec![choice("r1", 2)], any: false };
    for text in ["getResource('r1',2)", " x:getResource ( \"r1\" ,\t2 ) \n", "getResource('r1',0002)"] {
        assert_eq!(Selection::read(text), Some(one.clone()), "{text}");
    }
    let two = Selection { choices: vec![choice("a, b", 0), choice("it's", 1)], any: true };
    assert_eq!(Selection::read("orResource( [ getResource('a, b',0) , getResource(\"it's\",1) ] )"), Some(two));
}

#[test]
fn every_other_expression_is_none() {
    let none = [
        "",
        "getResource",
        "getResource()",
        "getResource('r1')",
        "getResource('r1',)",
        "getResource('r1,1)",
        "getResource(r1,1)",
        "getResource('r1',1",
        "getResource('r1',1))",
        "getResource('r1',1)getResource('r1',1)",
        "orResource(getResource('r1',1))",
        "orResource([])",
        "orResource([getResource('r1',1),])",
        "orResource([getResource('r1',1)]",
        "orResource([orResource([getResource('r1',1)])])",
        ":getResource('r1',1)",
        "x:y:getResource('r1',1)",
        "getResource('r1',1.0)",
        "getResource('r1',+1)",
        "GetResource('r1',1)",
    ];
    for text in none {
        assert_eq!(Selection::read(text), None, "{text}");
    }
}

#[test]
fn only_a_prefix_that_is_bound_names_a_function() {
    let read = |text: &str| Selection::read_where(text, |prefix| prefix == "bpsim").is_some();
    assert!(read("bpsim:getResource('r1',1)") && read("getResource('r1',1)"));
    assert!(!read("x:getResource('r1',1)") && !read("bpsim:orResource([x:getResource('r1',1)])"));
}

#[test]
fn a_selection_is_written_so_that_it_can_be_read() {
    let long = "p".repeat(5_000);
    let selection = Selection { choices: vec![choice("r1", 1)], any: false };
    assert_eq!(selection.write("b").as_deref(), Some("b:getResource('r1',1)"));
    assert_eq!(selection.write(&long).as_deref(), Some("getResource('r1',1)"));
    let both = Selection { choices: vec![choice("'\"", 1)], any: false };
    assert_eq!(both.write("b"), None);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn a_selection_written_and_read_again_is_the_same(choices in proptest::collection::vec(("[a-z0-9' ,()]{0,8}", 0_u32..=1_000_000), 1..=32), any in any::<bool>()) {
        let choices: Vec<Choice> = choices.into_iter().map(|(name, quantity)| Choice { name, quantity }).collect();
        let selection = Selection { any: any || choices.len() > 1, choices };
        prop_assert_eq!(Selection::read(&selection.write("bpsim").unwrap()), Some(selection));
    }
}
