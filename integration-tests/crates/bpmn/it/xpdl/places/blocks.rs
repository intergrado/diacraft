//! The vector on the blocks that are drawn open, V23, and what else opens or stays closed.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::notes::{class, xpdl_class};

use super::{assert_at, assert_page, assert_placed, assert_size, at};
use crate::support::{ids, node, only, open, package, process, step, steps_and_flows, task};

const FROM_BLOCK: Told<'static> = (xpdl_class::PLACES_READ, 1, &["steps from their sub-process"]);

/// A note that a read is told: its class, how many, and what it names.
type Told<'a> = (&'a str, u64, &'a [&'a str]);

/// A block on the set `set` that asks to be drawn open.
fn open_block(id: &str, set: &str) -> String {
    step(id, &format!(r#"<BlockActivity ActivitySetId="{set}" View="EXPANDED"/>"#))
}

/// A process of `steps` with these sets, each of its steps.
fn with_sets(sets: &[(&str, &str)], steps: &str) -> Drawing {
    let sets: String = sets.iter().map(|(id, steps)| format!(r#"<ActivitySet Id="{id}">{}</ActivitySet>"#, steps_and_flows(steps, ""))).collect();
    open(&package(&process("p", &format!("<ActivitySets>{sets}</ActivitySets>{}", steps_and_flows(steps, "")))))
}

/// By the places of `x`.
fn holding(x: &[&str]) -> Drawing {
    with_sets(&[("S", &at(&task("x"), x))], &at(&open_block("sp", "S"), &["100,100,300,200"]))
}

/// The block that holds each shape of the page, by their ids.
fn blocks_round(drawing: &Drawing) -> Vec<Option<&str>> {
    let nodes = &only(drawing).nodes;
    nodes.iter().map(|node| node.inside.map(|at| nodes[at].label.id.as_ref())).collect()
}

#[test]
fn v23_a_block_is_drawn_open_with_what_it_holds() {
    let files: [(&str, &[Told<'_>]); 2] = [("140,150,100,80", &[]), ("40,50,100,80", &[FROM_BLOCK])];
    for (x, told) in files {
        let drawing = holding(&[x]);
        assert_page(&drawing, 4.125, 3.083_333_3);
        assert_eq!(ids(&drawing), ["sp", "x"]);
        assert!(node(&drawing, "sp").is_expanded);
        assert_eq!(blocks_round(&drawing), [None, Some("sp")]);
        assert_at(&drawing, "x", 1.4375, 1.645_833_3);
        assert_placed(&drawing, told);
    }
}

#[test]
fn a_block_whose_steps_are_not_in_it_is_drawn_closed() {
    for x in [&["700,700,100,80"][..], &[]] {
        let drawing = holding(x);
        assert_eq!(ids(&drawing), ["sp"]);
        assert!(!node(&drawing, "sp").is_expanded);
        assert_size(&drawing, "sp", 3.125, 2.083_333_3);
        assert_page(&drawing, 4.125, 3.083_333_3);
        assert_placed(&drawing, &[(class::SUBPROCESS_CONTENT_HIDDEN, 1, &["sp"])]);
    }
}

#[test]
fn half_of_the_steps_of_a_block_in_it_are_enough() {
    let steps = |places: &[&str]| places.iter().zip(["x", "y", "z"]).map(|(place, id)| at(&task(id), &[place])).collect::<String>();
    let block = at(&open_block("sp", "S"), &["100,100,300,200"]);
    let half = with_sets(&[("S", &steps(&["140,150,100,80", "700,700,100,80"]))], &block);
    assert_eq!((ids(&half), blocks_round(&half)), (vec!["sp", "x", "y"], vec![None, Some("sp"), Some("sp")]), "y too, which stands far from it");
    assert_placed(&half, &[]);
    let fewer = with_sets(&[("S", &steps(&["140,150,100,80", "700,700,100,80", "900,700,100,80"]))], &block);
    assert_eq!(ids(&fewer), ["sp"]);
    assert_placed(&fewer, &[(class::SUBPROCESS_CONTENT_HIDDEN, 1, &["sp"])]);
}

#[test]
fn what_an_inner_block_holds_takes_the_moves_of_every_block_round_it() {
    let (inner, y) = (at(&open_block("b", "T"), &["10,10,200,150"]), at(&task("y"), &["0,0,14,10"]));
    let sets = [("S", inner.as_str()), ("T", y.as_str())];
    let drawing = with_sets(&sets, &at(&open_block("sp", "S"), &["100,100,400,300"]));
    assert_eq!((ids(&drawing), blocks_round(&drawing)), (vec!["sp", "b", "y"], vec![None, Some("sp"), Some("b")]));
    assert_at(&drawing, "b", 0.5 + 110.0 / 96.0, 0.5 + 215.0 / 96.0);
    assert_at(&drawing, "y", 0.5 + 17.0 / 96.0, 0.5 + 285.0 / 96.0);
    assert_placed(&drawing, &[FROM_BLOCK]);
}

#[test]
fn of_two_blocks_on_one_set_the_one_that_holds_its_steps_is_open() {
    let blocks = [at(&open_block("one", "S"), &["100,100,200,150"]), at(&open_block("two", "S"), &["100,400,200,150"])].concat();
    let drawing = with_sets(&[("S", &at(&task("x"), &["120,420,100,80"]))], &blocks);
    assert_eq!((ids(&drawing).len(), ids(&drawing)[0]), (3, "two"));
    assert!(node(&drawing, "two").is_expanded && !node(&drawing, "one").is_expanded);
    assert_placed(&drawing, &[(class::SUBPROCESS_CONTENT_HIDDEN, 1, &["one"])]);
}

#[test]
fn a_block_without_a_box_is_drawn_closed() {
    for place in ["100,100", r#"100,100 Width="300" Height="0""#] {
        let drawing = with_sets(&[("S", &at(&task("x"), &["140,150,100,80"]))], &at(&open_block("sp", "S"), &[place]));
        assert_eq!(ids(&drawing), ["sp"]);
        assert!(!node(&drawing, "sp").is_expanded);
    }
}

#[test]
fn a_call_that_asks_for_it_is_drawn_open_with_nothing_in_it() {
    let call = step("c", r#"<Implementation><SubFlow Id="q" View="EXPANDED"/></Implementation>"#);
    let processes = |call: &str| {
        let called = r#"<WorkflowProcess Id="q"/>"#;
        let steps = format!("{call}{}", at(&task("t"), &["10,10,50,50"]));
        let calling = format!(r#"<WorkflowProcess Id="p">{}</WorkflowProcess>"#, steps_and_flows(&steps, ""));
        open(&package(&format!("<WorkflowProcesses>{calling}{called}</WorkflowProcesses>")))
    };
    let drawing = processes(&at(&call, &["100,100,300,200"]));
    assert!(node(&drawing, "c").is_expanded);
    assert_placed(&drawing, &[]);
    assert!(!node(&processes(&call), "c").is_expanded);
}
