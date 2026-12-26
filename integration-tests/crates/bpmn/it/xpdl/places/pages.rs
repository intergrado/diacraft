//! The vectors on the pages and on what is in front of what.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::notes::{class, xpdl_class};

use super::{Second, assert_at, assert_page, assert_placed, at, before_processes, on_border};
use crate::support::{V2_0, V2_2, assert_told, ids, node, noted, one_process, only, open, package_in, steps_and_flows, task};

const ORDER_AND_RETURNS: &str = r#"<Pages><Page Id="1" Name="Order"/><Page Id="2" Name="Returns"/><Page Id="3" Name="Empty"/></Pages>"#;

/// Two processes, `p` without a name and `q` named `Q`, of these steps, with `parts` before them.
fn two_processes(space: &str, parts: &str, p: &str, q: &str) -> Drawing {
    let (p, q) = (steps_and_flows(p, ""), steps_and_flows(q, ""));
    let processes = format!(r#"<WorkflowProcess Id="p">{p}</WorkflowProcess><WorkflowProcess Id="q" Name="Q">{q}</WorkflowProcess>"#);
    open(&package_in(space, &format!("{parts}<WorkflowProcesses>{processes}</WorkflowProcesses>")))
}

/// The name of each page, and the ids of its shapes.
fn pages(drawing: &Drawing) -> Vec<(&str, Vec<&str>)> {
    drawing.pages.iter().map(|page| (page.name.as_str(), page.nodes.iter().map(|node| node.label.id.as_ref()).collect())).collect()
}

#[test]
fn v26_steps_stand_on_the_pages_they_name() {
    let message = r#"<MessageFlows><MessageFlow Id="m" Source="a" Target="b"/></MessageFlows>"#;
    let listed = format!("{ORDER_AND_RETURNS}{message}");
    let files = [(V2_2, listed.as_str(), ["PageId=\"1\"", "PageId=\"2\""]), (V2_0, message, ["Page=\"Order\"", "Page=\"Returns\""])];
    for (space, parts, [first, second]) in files {
        let (a, b) = (at(&task("a"), &[&format!("100,100,100,80 {first}")]), at(&task("b"), &[&format!("50,60,100,80 {second}")]));
        let drawing = two_processes(space, parts, &a, &b);
        assert_eq!(pages(&drawing), [("Order", vec!["a"]), ("Returns", vec!["b"])]);
        assert!(drawing.pages.iter().all(|page| page.links.is_empty()));
        assert_placed(&drawing, &[(class::NOT_DEPICTED, 1, &["m"])]);
    }
}

#[test]
fn v27_two_processes_in_one_place_are_two_pages() {
    let a = at(&task("a"), &["100,100,100,80"]);
    let over = two_processes(V2_2, "", &a, &at(&task("b"), &["100,100,100,80"]));
    assert_eq!(pages(&over), [("", vec!["a"]), ("Q", vec!["b"])]);
    assert_placed(&over, &[]);
    let beside = two_processes(V2_2, "", &a, &at(&task("b"), &["400,100,100,80"]));
    assert_eq!(pages(&beside), [("", vec!["a", "b"])]);
    assert_page(&beside, 1.0 + 400.0 / 96.0, 1.0 + 80.0 / 96.0);
    assert_placed(&beside, &[]);
}

#[test]
fn v34_groups_are_behind_steps_and_boundary_events_before_them() {
    let group = at(r#"<Artifact Id="g" ArtifactType="Group"><Group Id="gg"/></Artifact>"#, &["80,80,200,150"]);
    let steps = [at(&on_border("b", "t"), &["132,162,36,36"]), at(&task("t"), &["100,100,100,80"])].concat();
    let artifacts = format!("<Artifacts>{group}</Artifacts>");
    let file = one_process(&steps, "");
    for file in [before_processes(&file, &artifacts), file.replace("</Package>", &format!("{artifacts}</Package>"))] {
        let drawing = open(&file);
        assert_eq!(ids(&drawing), ["g", "t", "b"]);
        assert_eq!(node(&drawing, "b").attached, Some(1));
        assert_placed(&drawing, &[]);
    }
}

#[test]
fn a_page_without_places_is_laid_out_beside_one_that_has_them() {
    let (a, b) = (at(&task("a"), &[r#"100,100,100,80 PageId="1""#]), task("b"));
    let named = b.replace("</Activity>", r#"<NodeGraphicsInfos><NodeGraphicsInfo PageId="2"/></NodeGraphicsInfos></Activity>"#);
    let drawing = two_processes(V2_2, ORDER_AND_RETURNS, &a, &named);
    assert_eq!(pages(&drawing), [("Order", vec!["a"]), ("Returns", vec!["b"])]);
    assert!(drawing.pages[0].size.is_some() && drawing.pages[1].size.is_none());
    assert_at(&drawing, "a", 1.020_833_3, 0.916_666_7);
    assert_eq!(noted(&drawing, class::LAYOUT_MADE), (1, vec!["no places"]));
    assert_told(&drawing, &[(xpdl_class::UNITS_USED, 1, &["96: not given"])]);
}

#[test]
fn the_only_page_of_a_file_without_places_keeps_its_name() {
    let without = Second { s: Vec::new(), t: Vec::new(), e: Vec::new(), f1: "", f2: "" };
    let drawing = open(&before_processes(&without.file(), r#"<Pages><Page Id="1" Name="Sales"/></Pages>"#));
    assert_eq!(only(&drawing).name, "Sales");
    assert_eq!(only(&drawing).links.len(), 2);
    assert_eq!(noted(&drawing, class::LAYOUT_MADE), (1, vec!["no places"]));
    assert_told(&drawing, &[]);
}
