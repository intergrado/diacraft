use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// A rule that runs out of work says how far down its targets it came, so that what was said of the targets after it can be kept: the test of the second target spends the last step.
#[test]
fn a_rule_that_runs_out_of_work_says_how_far_it_came() {
    let page = (1..=4).fold(PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20"), |page, id| page.shape(ShapeBuilder::new(id)));
    let doc = DocBuilder::new().page(1, page).build();
    let rule = Rule { id: 1, test: Arc::from("1+1>0"), ..Rule::default() };
    let targets = targets_of(&doc, 0);
    let all = expressions(&doc, &rule, &targets, 0, 1_000);
    assert_eq!((all.looked, all.full, all.stopped.is_none()), (4, false, true));
    let short = expressions(&doc, &rule, &targets, 0, all.used / 4 + 1);
    assert_eq!((short.looked, short.stopped.is_some()), (2, true));
}

/// The set called `set` with the one rule `rule` whose test is `test`, as a file may hold them.
fn held(set: &str, rule: &str, test: &str) -> (RuleSet, Rule) {
    let rule = Rule { id: 1, name_u: Arc::from(rule), test: Arc::from(test), ..Rule::default() };
    (RuleSet { id: 1, name_u: Arc::from(set), enabled: true, rules: vec![rule.clone()], ..RuleSet::default() }, rule)
}

/// A rule of the name of a served one, in a set of another name, is a rule of its own.
#[test]
fn code_serves_a_rule_only_in_the_set_it_is_of() {
    let how = |set: &str, rule: &str| {
        let (set, rule) = held(set, rule, "");
        how_it_runs(&set, &rule)
    };
    assert_eq!(how("DiaCraft", "OverlappingShapes"), Runs::Code(Served::Overlaps));
    for (set, rule) in [("Mine", "OverlappingShapes"), ("DiaCraft", "Mine")] {
        assert!(matches!(how(set, rule), Runs::No(_)), "{rule} of {set}");
    }
}

/// The one rule that is not worked out as the file writes it.
#[test]
fn only_a_bpmn_sets_message_rule_that_calls_the_undocumented_function_is_worked_out_otherwise() {
    let otherwise = |set: &str, rule: &str, test: &str| {
        let (set, rule) = held(set, rule, test);
        is_undocumented_message_rule(&set, &rule)
    };
    let calls = "AND(1=1,AGGCOUNT(EndPointShapes(0))=0)";
    assert!(otherwise("BPMN 2.0", "FlowToFromMessages", calls));
    for (set, rule, test) in
        [("My BPMN", "FlowToFromMessages", calls), ("BPMN 2.0", "AdHocRequirements", calls), ("BPMN 2.0", "FlowToFromMessages", "1=1")]
    {
        assert!(!otherwise(set, rule, test), "{rule} of {set}: {test}");
    }
}

/// With no rule about messages of DiaCraft's own, a file's rule is one that cannot be run; with one, it is run by DiaCraft's expressions.
#[test]
fn a_files_message_rule_runs_as_diacrafts_own_while_there_is_one() {
    let (set, rule) = held("BPMN 2.0", "FlowToFromMessages", "AGGCOUNT(ENDPOINTSHAPES(0))=0");
    let ours = bpmn::message_rule();
    let runs = runs_as(&set, &rule);
    assert_eq!((&runs.filter, &runs.test), ours.map_or((&rule.filter, &rule.test), |ours| (&ours.filter, &ours.test)));
    assert_eq!(how_it_runs(&set, &rule) == Runs::Expressions, ours.is_some());
}
