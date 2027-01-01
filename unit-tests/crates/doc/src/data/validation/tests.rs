use super::*;
use crate::{Document, Format, Part, PartRole, RawAttrs, SharedVec};

fn rule(name: &str) -> Rule {
    Rule { name_u: Arc::from(name), description: Arc::from(name), filter: Arc::from("TRUE"), test: Arc::from("TRUE"), ..Rule::default() }
}

fn set(name_u: &str, rules: &[&str]) -> RuleSet {
    RuleSet {
        name: Arc::from(name_u),
        name_u: Arc::from(name_u),
        enabled: true,
        rules: rules.iter().map(|r| rule(r)).collect(),
        ..RuleSet::default()
    }
}

#[test]
fn an_empty_validation_is_empty_and_holds_no_id() {
    let v = Validation::new();
    assert!(v.is_empty());
    assert_eq!(v.next_rule_set_id(), Ok(1));
    assert_eq!(v.next_issue_id(), Ok(1));
}

#[test]
fn the_part_name_is_not_content() {
    let a = Validation { part: Some(Arc::from("/x/validation.xml")), ..Validation::default() };
    assert_eq!(a, Validation::default());
}

#[test]
fn importing_the_same_set_twice_leaves_one_set_with_the_same_ids() {
    let mut v = Validation::new();
    let first = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
    let again = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
    assert_eq!(first, again);
    assert_eq!(v.rule_sets.len(), 1);
    assert_eq!(v.rule_sets[0].rules.iter().map(|r| r.id).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn a_set_with_numbers_of_its_own_keeps_them_and_any_other_is_numbered_by_place() {
    for (given, want) in [([2, 8, 19], [2, 8, 19]), ([0, 0, 0], [1, 2, 3]), ([0, 1, 2], [1, 2, 3]), ([1, 1, 2], [1, 2, 3]), ([3, 2, 1], [1, 2, 3])] {
        let mut made = set("Flow", &["A", "B", "C"]);
        made.rules.iter_mut().zip(given).for_each(|(rule, id)| rule.id = id);
        let mut v = Validation::new();
        v.import_rule_set(made).unwrap();
        assert_eq!(v.rule_sets[0].rules.iter().map(|r| r.id).collect::<Vec<_>>(), want, "{given:?}");
    }
}

#[test]
fn a_replaced_set_keeps_the_issues_of_the_rules_it_still_has() {
    let mut v = Validation::new();
    let id = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
    v.add_issue(Issue { rule_set: id, rule: 1, ..Issue::default() }).unwrap();
    v.add_issue(Issue { rule_set: id, rule: 2, ..Issue::default() }).unwrap();
    v.import_rule_set(set("Flow", &["A"])).unwrap();
    assert_eq!(v.issues.len(), 1);
    assert_eq!(v.issues[0].rule, 1);
}

#[test]
fn a_replaced_set_keeps_each_issue_with_the_rule_it_named_and_drops_the_issues_of_a_rule_it_lost() {
    // The set is imported again without its first rule: B is numbered 1 now. Its issue stays with B, and A's issue goes with A.
    let mut v = Validation::new();
    let id = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
    let of_a = v.add_issue(Issue { rule_set: id, rule: 1, ..Issue::default() }).unwrap();
    let of_b = v.add_issue(Issue { rule_set: id, rule: 2, ..Issue::default() }).unwrap();
    v.import_rule_set(set("Flow", &["B"])).unwrap();
    let kept: Vec<(u32, Option<&str>)> = v.issues.iter().map(|issue| (issue.id, v.rule(id, issue.rule).map(|rule| &*rule.name_u))).collect();
    assert_eq!(kept, vec![(of_b, Some("B"))], "issue {of_a} was A's and issue {of_b} was B's");
}

#[test]
fn a_second_set_takes_the_next_id() {
    let mut v = Validation::new();
    v.import_rule_set(set("One", &["A"])).unwrap();
    let two = v.import_rule_set(set("Two", &["A"])).unwrap();
    assert_eq!(two, 2);
}

#[test]
fn a_duplicate_id_is_refused() {
    let mut v = Validation::new();
    let mut a = set("One", &["A"]);
    a.id = 4;
    let mut b = set("Two", &["A"]);
    b.id = 4;
    v.rule_sets = vec![Arc::new(a), Arc::new(b)];
    assert_eq!(v.check(), Err(ValidationError::DuplicateRuleSetId(4)));
}

#[test]
fn an_expression_past_the_cap_is_refused_and_nothing_changes() {
    let mut v = Validation::new();
    let mut big = set("One", &["A"]);
    big.rules[0].test = Arc::from("x".repeat(MAX_EXPRESSION_BYTES + 1).as_str());
    assert_eq!(v.import_rule_set(big), Err(ValidationError::TextTooLong));
    assert!(v.is_empty());
}

#[test]
fn a_held_part_of_rules_that_is_not_the_validation_part_is_unread_rules() {
    let held = |format, name: &str, media_type: &str| {
        Arc::new(Part {
            format,
            name: Arc::from(name),
            media_type: Arc::from(media_type),
            role: PartRole::Other,
            manifest: RawAttrs::new(),
            rels: Arc::new(Vec::new()),
            bytes: Arc::from([0_u8].as_slice()),
        })
    };
    let with = |part: Arc<Part>, read: Option<&str>| {
        let mut doc = Document::empty();
        doc.parts = SharedVec::from_vec(vec![part]);
        doc.validation = Arc::new(Validation { part: read.map(Arc::from), ..Validation::default() });
        doc
    };
    let rules = held(Format::Vsdx, "/visio/validation.xml", VALIDATION_CONTENT_TYPE);
    assert!(with(Arc::clone(&rules), None).holds_unread_rules());
    assert!(with(Arc::clone(&rules), Some("/visio/validation1.xml")).holds_unread_rules(), "the model's own part is another one");
    assert!(!with(Arc::clone(&rules), Some("/VISIO/Validation.xml")).holds_unread_rules(), "names are compared as a package compares them");
    assert!(!with(rules, Some("visio/validation.xml")).holds_unread_rules(), "with or without the leading slash");
    assert!(!with(held(Format::Odf, "/visio/validation.xml", VALIDATION_CONTENT_TYPE), None).holds_unread_rules(), "another format's part is none");
    assert!(!with(held(Format::Vsdx, "/visio/other.xml", "application/xml"), None).holds_unread_rules());
    assert!(!Document::empty().holds_unread_rules());
}
