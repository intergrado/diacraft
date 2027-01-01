//! The set `BPMN 2.0`: what it is written as, its rules one by one on drawn pages, the words they are written with, and what a check costs.

pub(super) mod bench;
mod diacraft_links;
mod diacraft_names;
mod flows_artifacts;
mod gateways_activities;
mod intermediate;
mod start_end;
mod words;

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc};
use diacraft_doc::{Document, Owner, RuleSet, SheetRef, Validation};
use diacraft_engine::validate::rule_sets::bpmn::bpmn;
use diacraft_engine::validate::rule_sets::bpmn::words::{activity, catching, is_a, used_in_scope};
use diacraft_engine::validate::rule_sets::{diacraft_bpmn, flowchart, shipped};
use diacraft_engine::validate::{self, MAX_CHECK_STEPS, Runs, how_it_runs};
use serde_json::json;

use bench::{Bench, PAGE, SEQUENCE};

/// The 76 rules: place, name, category, target and words.
const TABLE: &str = include_str!("bpmn_rules/rules.tsv");

/// The place of each rule the set holds, in the set's order.
fn places(set: &RuleSet) -> Vec<u32> {
    set.rules.iter().map(|rule| rule.id).collect()
}

/// The form of a set: whether it is checked, whether its flags are written and say hidden, and that nothing is kept from a file.
fn form(set: &RuleSet) -> (bool, Option<bool>, bool) {
    (set.enabled, set.hidden, set.kept == RuleSet::default().kept)
}

#[test]
fn the_set_is_written_as_a_templates_set_is() {
    let set = bpmn();
    assert_eq!((&*set.name_u, &*set.name), ("BPMN 2.0", ""), "no name of its own");
    assert_eq!(form(&set), form(&flowchart()));
    assert!(!set.description.is_empty());
}

#[test]
fn each_rule_has_the_name_category_target_and_words_of_its_place() {
    let table = diacraft_testkit_base::tsv::rows(TABLE);
    assert_eq!(table.len(), 76);
    let set = bpmn();
    assert!(!set.rules.is_empty());
    for rule in &set.rules {
        let row = table.iter().find(|row| row.i64("place") == i64::from(rule.id)).unwrap_or_else(|| panic!("no rule has the place {}", rule.id));
        let want = ["name_u", "category", "target", "words"].map(|column| row.get(column).to_owned());
        let got = [rule.name_u.to_string(), rule.category.to_string(), rule.target.to_string(), rule.description.to_string()];
        assert_eq!(got, want, "{}", row.id());
        assert!(!rule.ignored && !rule.filter.is_empty() && !rule.test.is_empty(), "{}", rule.name_u);
    }
}

#[test]
fn the_set_has_76_rules_in_the_order_of_their_places_and_no_name_twice() {
    let set = bpmn();
    assert_eq!(places(&set), (1..=76).collect::<Vec<u32>>());
    let names: BTreeSet<&str> = set.rules.iter().map(|rule| &*rule.name_u).collect();
    assert_eq!(names.len(), 76);
}

#[test]
fn diacraft_runs_every_rule_of_the_set_by_its_expressions() {
    let set = bpmn();
    for rule in &set.rules {
        assert_eq!(how_it_runs(&set, rule), Runs::Expressions, "{}", rule.name_u);
    }
}

#[test]
fn every_rule_of_the_set_has_vectors() {
    let files = [start_end::VECTORS, intermediate::VECTORS, gateways_activities::VECTORS, flows_artifacts::VECTORS];
    let tried: BTreeSet<String> = files.into_iter().flatten().map(|vector| vector.rule.to_owned()).collect();
    let held: BTreeSet<String> = places(&bpmn()).iter().map(|place| format!("BR-{place:02}")).collect();
    assert_eq!(tried, held);
}

#[test]
fn diacrafts_own_bpmn_set_has_its_two_names() {
    let set = diacraft_bpmn();
    assert_eq!((&*set.name_u, &*set.name), ("DiaCraftBPMN", "DiaCraft BPMN Rule Set"));
    assert_eq!(form(&set), form(&flowchart()));
}

/// A set that lacks a rule checks less than its name says, and an empty one checks nothing.
#[test]
fn no_set_is_shipped_before_it_is_whole() {
    let offered: Vec<(&str, usize)> = shipped().iter().map(|set| (set.name_u, (set.make)().rules.len())).collect();
    assert_eq!(offered, [("Flowchart", 11), ("DiaCraft", 2), ("BPMN 2.0", 76), ("DiaCraftBPMN", 22)]);
}

/// The evaluation steps that a rule takes on the page: its filter on each target, the shapes (0) or the page (1), and its test where the filter holds.
fn steps(drawing: &Document, target: u32, filter: &str, test: &str) -> u64 {
    let (filter, test) = (Expression::parse(filter), Expression::parse(test));
    let shapes = drawing.page(PAGE).unwrap().shapes.iter().map(|shape| SheetRef::Shape(drawing.find_shape(Owner::Page(PAGE), shape.id).unwrap()));
    let targets: Vec<SheetRef> = if target == 0 { shapes.collect() } else { vec![SheetRef::Page(PAGE)] };
    let mut run = Evaluation::new(drawing, Budget::default());
    let had = run.steps_left();
    for sheet in &targets {
        if matches!(run.evaluate(sheet, &filter), Calc::Bool(true)) {
            run.evaluate(sheet, &test);
        }
    }
    assert!(!run.exhausted(), "one rule stays within the steps of one evaluation");
    had - run.steps_left()
}

/// A page of 512 BPMN shapes: a start event, two tasks, a gateway and an intermediate event with three sequence flows between them, again and again.
fn five_hundred_shapes() -> Document {
    let mut b = Bench::new();
    let (s, t, g) = (b.start((1.0, 7.0)), b.task((3.0, 7.0)), b.gateway((5.0, 7.0)));
    let i = b.event("Intermediate", "None", (7.0, 7.0));
    b.task((9.0, 7.0));
    for (from, to) in [(s, t), (t, g), (g, i)] {
        b.flow(SEQUENCE, from, to);
    }
    while b.shapes().len() < 500 {
        let ids = b.shapes();
        b.run("shape.duplicate", json!({"ids": ids}));
    }
    assert_eq!(b.shapes().len(), 512);
    b.drawing()
}

/// What the 76 rules take of the steps a check may spend on a page of 512 BPMN shapes. Six rules ask whether events are used where a shape is, which reads the whole page for each
/// shape: they are added as if no flow were glued to any shape, which is the most they can take.
#[test]
fn seventy_six_rules_on_five_hundred_shapes_stay_within_the_steps_of_a_check() {
    let drawing = five_hundred_shapes();
    let set = bpmn();
    let each: Vec<(u32, u64)> = set.rules.iter().map(|rule| (rule.id, steps(&drawing, rule.target, &rule.filter, &rule.test))).collect();
    assert_eq!(each.len(), 76);
    let all: u64 = each.iter().map(|(_, taken)| taken).sum();
    let in_scope: u64 = [is_a("Gateway"), activity(), catching()].iter().map(|filter| 2 * steps(&drawing, 0, filter, &used_in_scope())).sum();
    println!("steps by rule: {each:?}; 76 rules: {all}; the six that ask for events in scope: {in_scope}; a check may spend {MAX_CHECK_STEPS}");
    assert!(all + in_scope <= MAX_CHECK_STEPS, "{all} and {in_scope} of {MAX_CHECK_STEPS}");
}

/// A check of a page of 512 BPMN shapes against both sets of a new BPMN drawing comes to its end, with every rule run on every shape.
#[test]
fn a_check_of_five_hundred_shapes_against_both_sets_comes_to_its_end() {
    let mut drawing = five_hundred_shapes();
    let sets = [RuleSet { id: 1, ..bpmn() }, RuleSet { id: 2, ..diacraft_bpmn() }];
    let by_expressions = sets.iter().flat_map(|set| &set.rules).filter(|rule| !rule.test.is_empty());
    let taken: u64 = by_expressions.map(|rule| steps(&drawing, rule.target, &rule.filter, &rule.test)).sum();
    println!("steps of both sets on 512 BPMN shapes: {taken} of the {MAX_CHECK_STEPS} a check may spend");
    drawing.validation = Arc::new(Validation { rule_sets: sets.into_iter().map(Arc::new).collect(), ..Validation::default() });
    let checked = validate::run(&drawing, None);
    assert_eq!((checked.cut, &checked.notes, checked.rules_run), (None, &Vec::new(), 98));
}
