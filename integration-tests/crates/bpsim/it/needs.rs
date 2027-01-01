//! What an activity needs.

use diacraft_bpsim::{Need, Needed, Needs, Origin, Problem, Selection, Simulation, Why};
use diacraft_sim::How;

use crate::support::{of_entries, of_scenarios, reopened, text};

const CLERK: u32 = 1;
const FINANCE: u32 = 2;

/// Needs that a caller sets, and the entries of the activity that they are written as.
type Row<'a> = (Option<Needs>, &'a [(u32, &'a str)]);

fn needs(how: How, of: &[(u32, u32)]) -> Needs {
    Needs { how, of: of.iter().map(|(resource, quantity)| Need { resource: *resource, quantity: *quantity }).collect() }
}

/// An entry with a selection on the role of `resource` on shape 2 of page 0.
fn role(resource: u32, expression: &str) -> String {
    let expression = expression.replace('"', "&quot;");
    format!(
        r#"<bpsim:ElementParameters elementRef="p0.s2.r{resource}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

/// The data of a scenario with these selections alone.
fn with(roles: &[(u32, &str)]) -> Simulation {
    of_entries("min", &roles.iter().map(|(resource, expression)| role(*resource, expression)).collect::<String>())
}

#[test]
fn needs_are_written_as_the_entries_of_the_vector() {
    let rows: [Row<'_>; 7] = [
        (Some(needs(How::All, &[(1, 2)])), &[(1, "bpsim:getResource('r1',2)")]),
        (Some(needs(How::All, &[(1, 1), (2, 3)])), &[(2, "bpsim:getResource('r2',3)")]),
        (Some(needs(How::All, &[(2, 1)])), &[(2, "bpsim:getResource('r2',1)"), (1, "bpsim:getResource('r1',0)")]),
        (Some(needs(How::Any, &[(1, 1), (2, 1)])), &[(1, "bpsim:orResource([bpsim:getResource('r1',1),bpsim:getResource('r2',1)])")]),
        (
            Some(needs(How::Any, &[(2, 1), (1, 1)])),
            &[(2, "bpsim:orResource([bpsim:getResource('r2',1),bpsim:getResource('r1',1)])"), (1, "bpsim:getResource('r1',0)")],
        ),
        (Some(needs(How::All, &[])), &[(1, "bpsim:getResource('r1',0)")]),
        (None, &[]),
    ];
    for (given, entries) in &rows {
        for (_, before) in &rows {
            // Whatever stood there, the needs replace every entry of the activity.
            let mut simulation = with(before);
            simulation.set_needs("S1", (0, 2), given.as_ref(), &[CLERK]).unwrap();
            let Needed { needs: read, unread, .. } = simulation.needs("S1", (0, 2), &[CLERK]);
            assert_eq!(unread, None);
            assert_eq!(read, given.clone().unwrap_or_else(|| needs(How::All, &[(1, 1)])));
            assert!(!simulation.set_needs("S1", (0, 2), given.as_ref(), &[CLERK]).unwrap(), "{given:?}");
            let mut expected: Vec<String> = entries.iter().map(|(resource, expression)| role(*resource, expression)).collect();
            let written = text(&simulation);
            expected.retain(|entry| !written.contains(entry.as_str()));
            assert_eq!(expected, Vec::<String>::new(), "{given:?} over {before:?}: {written}");
            assert_eq!(simulation.scenarios()[0].entries, entries.len());
            assert_eq!(reopened(&simulation), simulation);
        }
        let mut simulation = with(&[]);
        simulation.set_needs("S1", (0, 2), given.as_ref(), &[CLERK]).unwrap();
        assert_eq!(simulation, with(entries), "{given:?}: in the order of the vector");
    }
}

#[test]
fn selections_are_read_in_the_one_form() {
    let read = |expression: &str| {
        let Needed { needs, from, .. } = with(&[(1, expression)]).needs("S1", (0, 2), &[]);
        from.map(|_| needs)
    };
    let rows = [
        ("bpsim:getResource('r1', 2)", Some(needs(How::All, &[(CLERK, 2)]))),
        ("getResource(\"r1\",2)", Some(needs(How::All, &[(CLERK, 2)]))),
        ("bpsim:orResource([ bpsim:getResource('r2',1) , bpsim:getResource('r1',2) ])", Some(needs(How::Any, &[(FINANCE, 1), (CLERK, 2)]))),
        ("bpsim:getResource('r1',1.5)", None),
        ("bpsim:getResource('r1',-1)", None),
        ("bpsim:getResource('r1',1000001)", None),
        ("bpsim:getResourceByRoles(['Approver'],1)", None),
        ("bpsim:getResource('r1',1) + 1", None),
        ("other:getResource('r1',1)", None),
        ("bpsim:orResource([])", None),
        ("bpsim:getResource('Clerk',1)", None),
    ];
    for (expression, expected) in rows {
        assert_eq!(read(expression), expected, "{expression}");
        assert_eq!(with(&[(1, expression)]).unread("S1").len(), usize::from(expected.is_none()), "{expression}");
    }
    let padded = |length: usize| format!("getResource('r1',{}2)", " ".repeat(length - "getResource('r1',2)".len()));
    assert_eq!(read(&padded(4_096)), Some(needs(How::All, &[(CLERK, 2)])));
    assert_eq!(read(&padded(4_097)), None);
}

#[test]
fn a_prefix_that_stands_for_bpsim_is_read_wherever_it_is_declared() {
    let entry = role(1, "b:getResource('r1',2)");
    let read = |entry: &str| of_entries("min", entry).needs("S1", (0, 2), &[]).needs;
    assert_eq!(read(&entry), needs(How::All, &[]));
    let declared = entry.replace("<bpsim:Selection>", r#"<bpsim:Selection xmlns:b="http://www.bpsim.org/schemas/2.0">"#);
    assert_eq!(read(&declared), needs(How::All, &[(1, 2)]));
    let another = role(1, "bpsim:getResource('r1',2)").replace("<bpsim:ExpressionParameter", r#"<bpsim:ExpressionParameter xmlns:b="urn:other""#);
    assert_eq!(read(&another), needs(How::All, &[(1, 2)]));
    assert_eq!(read(&another.replace("bpsim:getResource", "b:getResource")), needs(How::All, &[]));
}

#[test]
fn an_entry_replaces_what_its_own_role_says_and_no_other() {
    let simulation = with(&[(2, "getResource('r2',3)")]);
    let found = simulation.needs("S1", (0, 2), &[CLERK]);
    assert_eq!(found, Needed { needs: needs(How::All, &[(1, 1), (2, 3)]), from: Some(Origin::Own), unread: None });
    let without = with(&[]).needs("S1", (0, 2), &[CLERK, CLERK]);
    assert_eq!(without, Needed { needs: needs(How::All, &[(1, 1)]), from: None, unread: None });
}

#[test]
fn all_and_any_mixed_on_one_activity_are_kept_unread() {
    let any = "orResource([getResource('r2',1),getResource('r3',1)])";
    let mut simulation = with(&[(1, "getResource('r1',2)"), (2, any)]);
    let mixed = simulation.needs("S1", (0, 2), &[CLERK]);
    assert_eq!(mixed, Needed { needs: needs(How::All, &[(1, 1)]), from: None, unread: Some(Why::Mixed) });
    let unread: Vec<(String, Why)> = simulation.unread("S1").into_iter().map(|unread| (unread.element, unread.why)).collect();
    assert_eq!(unread, [("p0.s2.r1".to_owned(), Why::Mixed), ("p0.s2.r2".to_owned(), Why::Mixed)]);
    // Responsible asks for its own beside the alternatives.
    assert_eq!(with(&[(2, any)]).needs("S1", (0, 2), &[CLERK]).unread, Some(Why::Mixed));
    assert_eq!(with(&[(2, any)]).needs("S1", (0, 2), &[]).needs, needs(How::Any, &[(2, 1), (3, 1)]));
    // A role that needs nothing goes with alternatives.
    let without = with(&[(1, "getResource('r1',0)"), (2, any)]);
    assert_eq!((without.unread("S1"), without.needs("S1", (0, 2), &[CLERK]).needs), (Vec::new(), needs(How::Any, &[(2, 1), (3, 1)])));
    // One alternative alone is no choice.
    let single = with(&[(1, "getResource('r1',2)"), (2, "orResource([getResource('r2',1)])")]);
    assert_eq!(single.needs("S1", (0, 2), &[]).needs, needs(How::All, &[(1, 2), (2, 1)]));

    simulation.set_needs("S1", (0, 2), Some(&needs(How::All, &[(2, 1)])), &[CLERK]).unwrap();
    assert_eq!(simulation.needs("S1", (0, 2), &[CLERK]).needs, needs(How::All, &[(2, 1)]));
}

#[test]
fn needs_that_break_a_rule_are_refused() {
    let mut simulation = with(&[]);
    let many: Vec<(u32, u32)> = (0..33).map(|resource| (resource, 1)).collect();
    let refused = [
        (needs(How::All, &many), "An activity has at most 32 needs."),
        (needs(How::Any, &many), "An activity has at most 32 needs."),
        (needs(How::All, &[(1, 1_000_001)]), "A quantity is a whole number from 0 to 1,000,000."),
    ];
    for (given, words) in refused {
        assert_eq!(simulation.set_needs("S1", (0, 2), Some(&given), &[]).unwrap_err().to_string(), words);
    }
    let twice = needs(How::All, &[(1, 1), (1, 2)]);
    assert_eq!(simulation.set_needs("S1", (0, 2), Some(&twice), &[]), Err(Problem::Twice(1)));
    assert_eq!(simulation, with(&[]));
    assert!(simulation.set_needs("S1", (0, 2), Some(&needs(How::Any, &many[..32])), &[]).unwrap());
    assert_eq!(reopened(&simulation).needs("S1", (0, 2), &[]).needs.of.len(), 32);
}

#[test]
fn a_scenario_that_inherits_says_only_what_differs_from_the_other() {
    let entry = role(2, "bpsim:getResource('r2',3)");
    let mut simulation = of_scenarios(&format!(r#"<bpsim:Scenario id="S1">{entry}</bpsim:Scenario><bpsim:Scenario id="S2" inherits="S1"/>"#));
    let found = simulation.needs("S2", (0, 2), &[CLERK]);
    assert_eq!(found, Needed { needs: needs(How::All, &[(1, 1), (2, 3)]), from: Some(Origin::Inherited), unread: None });
    assert!(!simulation.set_needs("S2", (0, 2), Some(&found.needs), &[CLERK]).unwrap());
    // What the other scenario asks for is taken back by a quantity of 0.
    simulation.set_needs("S2", (0, 2), Some(&needs(How::All, &[(1, 1)])), &[CLERK]).unwrap();
    assert_eq!(simulation.needs("S2", (0, 2), &[CLERK]).needs, needs(How::All, &[(1, 1)]));
    assert!(text(&simulation).contains(&role(2, "bpsim:getResource('r2',0)")));
    assert_eq!(simulation.scenarios()[1].entries, 1);
    assert!(simulation.set_needs("S2", (0, 2), None, &[CLERK]).unwrap());
    assert_eq!(simulation.needs("S2", (0, 2), &[CLERK]), found);
}

#[test]
fn a_selection_written_and_read_again_is_the_same() {
    for (text, prefix) in [
        ("getResource('r1',1)", "bpsim"),
        ("orResource([getResource(\"it's\",0)])", ""),
        ("x:orResource([getResource('a',1),x:getResource('b',2)])", "x"),
    ] {
        let selection = Selection::read(text).unwrap();
        assert_eq!(Selection::read(&selection.write(prefix).unwrap()), Some(selection));
    }
}
