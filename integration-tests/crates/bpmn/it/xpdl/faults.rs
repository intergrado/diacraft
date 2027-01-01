//! Flows whose steps stand in another process, a data symbol that nobody drew, and bends that a file holds without their ends.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{End, Node, Place, Point};
use diacraft_bpmn::notes::{class, xpdl_class};

use crate::support::{V2_1, assert_told, ids, link, node, noted, only, open, package_in};

/// A start event, a task and an end event, joined, in the pool of the process `p1`.
const SHOP: &str = r#"<WorkflowProcess Id="p1" Name="Shop"><Activities>
<Activity Id="a" Name="Order"><Event><StartEvent Trigger="None"/></Event><NodeGraphicsInfos><NodeGraphicsInfo Width="36" Height="36"><Coordinates XCoordinate="60" YCoordinate="52"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>
<Activity Id="b" Name="Take order"><Implementation><Task/></Implementation><NodeGraphicsInfos><NodeGraphicsInfo Width="100" Height="80"><Coordinates XCoordinate="140" YCoordinate="30"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>
<Activity Id="c" Name="Done"><Event><EndEvent/></Event><NodeGraphicsInfos><NodeGraphicsInfo Width="36" Height="36"><Coordinates XCoordinate="300" YCoordinate="52"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>
</Activities></WorkflowProcess>"#;

/// The same, in the pool of the process `p2`, one row down.
const STORE: &str = r#"<WorkflowProcess Id="p2" Name="Store"><Activities>
<Activity Id="x" Name="Asked"><Event><StartEvent Trigger="None"/></Event><NodeGraphicsInfos><NodeGraphicsInfo Width="36" Height="36"><Coordinates XCoordinate="60" YCoordinate="212"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>
<Activity Id="y" Name="Pack"><Implementation><Task/></Implementation><NodeGraphicsInfos><NodeGraphicsInfo Width="100" Height="80"><Coordinates XCoordinate="140" YCoordinate="190"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>
<Activity Id="z" Name="Sent"><Event><EndEvent/></Event><NodeGraphicsInfos><NodeGraphicsInfo Width="36" Height="36"><Coordinates XCoordinate="300" YCoordinate="212"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>
</Activities></WorkflowProcess>"#;

const POOLS: &str = r#"<Pools>
<Pool Id="po1" Name="Shop" Process="p1" Orientation="HORIZONTAL" BoundaryVisible="true"><NodeGraphicsInfos><NodeGraphicsInfo Width="520" Height="140"><Coordinates XCoordinate="0" YCoordinate="0"/></NodeGraphicsInfo></NodeGraphicsInfos></Pool>
<Pool Id="po2" Name="Store" Process="p2" Orientation="HORIZONTAL" BoundaryVisible="true"><NodeGraphicsInfos><NodeGraphicsInfo Width="520" Height="140"><Coordinates XCoordinate="0" YCoordinate="160"/></NodeGraphicsInfo></NodeGraphicsInfos></Pool>
</Pools>"#;

/// What a file with places and no unit of its own is told.
const NO_UNIT: (&str, u64, &[&str]) = ("xpdl_units_used", 1, &["96: not given"]);

fn transition(id: &str, from: &str, to: &str) -> String {
    format!(r#"<Transition Id="{id}" From="{from}" To="{to}"/>"#)
}

/// A package of the pools, a process `p0` that holds `flows` alone, and these processes.
fn split_over(flows: &str, processes: &str) -> String {
    let main = format!(r#"<WorkflowProcess Id="p0" Name="Main"><Transitions>{flows}</Transitions></WorkflowProcess>"#);
    package_in(V2_1, &format!("{POOLS}<WorkflowProcesses>{main}{processes}</WorkflowProcesses>"))
}

/// The two ends of the connector `id` by the ids of their shapes; an end at no shape is empty.
fn joined<'d>(drawing: &'d Drawing, id: &str) -> [&'d str; 2] {
    let nodes = &only(drawing).nodes;
    [link(drawing, id).from, link(drawing, id).to].map(|end| match end {
        End::Node(at) => nodes[at].label.id.as_ref(),
        _ => "",
    })
}

fn links(drawing: &Drawing) -> Vec<&str> {
    only(drawing).links.iter().map(|link| link.label.id.as_ref()).collect()
}

#[test]
fn a_flow_of_one_process_is_drawn_between_the_steps_of_another() {
    let flows = [("f1", "a", "b"), ("f2", "b", "c"), ("f3", "x", "y"), ("f4", "y", "z")].map(|(id, from, to)| transition(id, from, to)).concat();
    let drawing = open(&split_over(&flows, &format!("{SHOP}{STORE}")));
    assert_eq!(links(&drawing), ["f1", "f2", "f3", "f4"]);
    for (id, ends) in [("f1", ["a", "b"]), ("f2", ["b", "c"]), ("f3", ["x", "y"]), ("f4", ["y", "z"])] {
        assert_eq!(joined(&drawing, id), ends, "{id}");
    }
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (0, vec![]));
}

#[test]
fn a_flow_that_joins_two_processes_is_drawn_as_the_file_has_it() {
    let drawing = open(&split_over(&transition("f", "b", "y"), &format!("{SHOP}{STORE}")));
    assert_eq!(joined(&drawing, "f"), ["b", "y"]);
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (0, vec![]));
}

#[test]
fn an_end_that_two_other_processes_have_stays_unresolved_and_the_own_process_goes_first() {
    let twice = STORE.replace(r#"Id="x""#, r#"Id="a""#);
    let flows = [transition("f1", "a", "b"), transition("f2", "nowhere", "b")].concat();
    let drawing = open(&split_over(&flows, &format!("{SHOP}{twice}")));
    assert_eq!(links(&drawing), Vec::<&str>::new());
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED).0, 2);
    // A process that has a step of that id itself takes its own, whatever other processes hold.
    let own = SHOP.replace("</Activities>", &format!("</Activities><Transitions>{}</Transitions>", transition("f", "a", "b")));
    let drawing = open(&split_over("", &format!("{own}{twice}")));
    assert_eq!(joined(&drawing, "f"), ["a", "b"]);
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (0, vec![]));
}

#[test]
fn a_flow_to_a_step_of_a_closed_sub_process_of_another_process_is_left_out_without_a_count() {
    let set = r#"<ActivitySets><ActivitySet Id="s1"><Activities><Activity Id="in" Name="Inner"><Implementation><Task/></Implementation></Activity></Activities></ActivitySet></ActivitySets>"#;
    let with_block = STORE.replace(
        "<Activities>",
        &format!(r#"{set}<Activities><Activity Id="blk" Name="Box"><BlockActivity ActivitySetId="s1"/><NodeGraphicsInfos><NodeGraphicsInfo Width="100" Height="60"><Coordinates XCoordinate="380" YCoordinate="190"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#),
    );
    let drawing = open(&split_over(&transition("f", "b", "in"), &format!("{SHOP}{with_block}")));
    assert_eq!(links(&drawing), Vec::<&str>::new());
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (0, vec![]));
    assert_eq!(noted(&drawing, class::NOT_DEPICTED), (0, vec![]));
}

/// The place of the shape `id` on its page, in inches, y up: the middle of its box.
fn middle(drawing: &Drawing, id: &str) -> Point {
    let Node { place, .. } = node(drawing, id);
    let Place::At(frame) = place else { panic!("{id} has no place") };
    frame.centre
}

/// The package of one process with a start event, a task and an end event in a row, and these data inputs and data associations.
fn with_data(inputs: &str, associations: &str) -> String {
    let steps = SHOP.replace("<Activities>", &format!("<DataInputOutputs>{inputs}</DataInputOutputs><Activities>"));
    let flows = [transition("f1", "a", "b"), transition("f2", "b", "c")].concat();
    let steps = steps
        .replace("</Activities>", &format!("</Activities><Transitions>{flows}</Transitions><DataAssociations>{associations}</DataAssociations>"));
    package_in(V2_1, &format!("<WorkflowProcesses>{steps}</WorkflowProcesses>"))
}

fn input(id: &str, name: &str, x: &str, y: &str) -> String {
    let name = if name.is_empty() { String::new() } else { format!(r#"Name="{name}""#) };
    format!(
        r#"<DataInput Id="{id}" {name}><NodeGraphicsInfos><NodeGraphicsInfo Width="40" Height="50"><Coordinates XCoordinate="{x}" YCoordinate="{y}"/></NodeGraphicsInfo></NodeGraphicsInfos></DataInput>"#
    )
}

fn data_flow(id: &str, from: &str, to: &str, points: &str) -> String {
    let points: String = points
        .split_whitespace()
        .map(|point| {
            let (x, y) = point.split_once(',').unwrap();
            format!(r#"<Coordinates XCoordinate="{x}" YCoordinate="{y}"/>"#)
        })
        .collect();
    format!(
        r#"<DataAssociation Id="{id}" From="{from}" To="{to}"><ConnectorGraphicsInfos><ConnectorGraphicsInfo>{points}</ConnectorGraphicsInfo></ConnectorGraphicsInfos></DataAssociation>"#
    )
}

#[test]
fn a_data_symbol_that_no_one_placed_is_not_drawn_and_neither_is_the_line_to_it_without_points() {
    let drawing = open(&with_data(&input("di", "", "0", "0"), &data_flow("da", "di", "b", "")));
    assert_eq!(ids(&drawing), ["a", "b", "c"]);
    assert_eq!(links(&drawing), ["f1", "f2"]);
    assert_told(&drawing, &[NO_UNIT, ("xpdl_data_not_placed", 1, &["di"]), ("xpdl_line_not_placed", 1, &["da"])]);
    let without = open(&with_data("", ""));
    assert_eq!(only(&drawing).size, only(&without).size, "the page does not grow for it");
    assert_eq!(middle(&drawing, "a"), middle(&without, "a"));
}

#[test]
fn a_data_output_of_blanks_at_zero_is_not_drawn_and_a_named_one_or_one_elsewhere_is() {
    let blank = input("blank", "  ", "0", "0").replace("DataInput", "DataOutput");
    let drawing = open(&with_data(&blank, ""));
    assert_eq!(ids(&drawing), ["a", "b", "c"]);
    assert_told(&drawing, &[NO_UNIT, ("xpdl_data_not_placed", 1, &["blank"])]);
    for (name, x, y) in [("Order form", "0", "0"), ("", "1", "0"), ("", "0", "1"), ("", "200", "20")] {
        let drawing = open(&with_data(&input("di", name, x, y), &data_flow("da", "di", "b", "")));
        // Data stands in front of the steps, whatever the order of the file. The connectors keep it: the transitions stand before the data associations.
        assert_eq!(ids(&drawing), ["a", "b", "c", "di"], "{name} {x} {y}");
        assert_eq!(links(&drawing), ["f1", "f2", "da"], "{name} {x} {y}");
        assert_told(&drawing, &[NO_UNIT]);
    }
}

#[test]
fn a_line_with_points_to_a_data_symbol_that_no_one_placed_is_drawn() {
    let drawing = open(&with_data(&input("di", "", "0", "0"), &data_flow("da", "di", "b", "200,100 190,70")));
    assert_eq!(ids(&drawing), ["a", "b", "c"]);
    let da = link(&drawing, "da");
    assert_eq!((da.from, da.to), (End::Free, End::Node(1)));
    assert_told(&drawing, &[NO_UNIT, ("xpdl_data_not_placed", 1, &["di"])]);
}

/// Four tasks in the places of an editor that stores only the bends of its flows.
fn bent(tool: &str, f3: &str, f4: &str) -> String {
    let task = |id: &str, x: u32, y: u32| {
        format!(
            r#"<Activity Id="{id}"><Implementation><Task/></Implementation><NodeGraphicsInfos><NodeGraphicsInfo ToolId="{tool}" Width="90" Height="60"><Coordinates XCoordinate="{x}" YCoordinate="{y}"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#
        )
    };
    let flow = |id: &str, from: &str, to: &str, points: &str| {
        let points: String = points
            .split_whitespace()
            .map(|point| {
                let (x, y) = point.split_once(',').unwrap();
                format!(r#"<Coordinates XCoordinate="{x}" YCoordinate="{y}"/>"#)
            })
            .collect();
        format!(
            r#"<Transition Id="{id}" From="{from}" To="{to}"><ConnectorGraphicsInfos><ConnectorGraphicsInfo ToolId="{tool}">{points}</ConnectorGraphicsInfo></ConnectorGraphicsInfos></Transition>"#
        )
    };
    let steps = [task("a", 40, 40), task("b", 240, 40), task("c", 440, 40), task("d", 240, 240)].concat();
    let flows = [flow("f1", "a", "b", ""), flow("f2", "b", "c", ""), flow("f3", "c", "a", f3), flow("f4", "c", "d", f4)].concat();
    let process = format!(r#"<WorkflowProcess Id="p1"><Activities>{steps}</Activities><Transitions>{flows}</Transitions></WorkflowProcess>"#);
    package_in(V2_1, &format!("<WorkflowProcesses>{process}</WorkflowProcesses>"))
}

/// The points of the path of `id` as the file has them: the corner of the page is found from the middle of the task `a`, which the file puts at 85,70.
fn path_in_file(drawing: &Drawing, id: &str) -> Vec<(f64, f64)> {
    let (x, y) = middle(drawing, "a");
    let back = |point: &Point| (((point.0 - x) * 96.0 + 85.0).round(), ((y - point.1) * 96.0 + 70.0).round());
    link(drawing, id).path.iter().map(back).collect()
}

#[test]
fn the_points_of_an_editor_that_stores_bends_alone_run_from_border_to_border() {
    let drawing = open(&bent("JaWE", "485,160 85,160", "485,270"));
    assert_eq!(path_in_file(&drawing, "f3"), [(485.0, 100.0), (485.0, 160.0), (85.0, 160.0), (85.0, 100.0)]);
    assert_eq!(path_in_file(&drawing, "f4"), [(485.0, 100.0), (485.0, 270.0), (330.0, 270.0)]);
    for id in ["f1", "f2"] {
        assert!(link(&drawing, id).path.is_empty(), "{id} is routed");
    }
    assert_eq!(noted(&drawing, xpdl_class::PATH_LEFT_OUT), (0, vec![]));
}

#[test]
fn a_bend_inside_a_shape_two_at_one_place_and_one_in_the_middle_of_a_shape_make_no_piece_of_no_length() {
    // In order: a bend inside the first shape, two bends at one place, a first bend in the middle of the shape, one bend inside each of the two shapes.
    let cases = [
        ("485,90 485,160 85,160", [(485.0, 100.0), (485.0, 160.0), (85.0, 160.0), (85.0, 100.0)].as_slice()),
        ("485,160 485,160 85,160", [(485.0, 100.0), (485.0, 160.0), (85.0, 160.0), (85.0, 100.0)].as_slice()),
        ("485,70 485,160 85,160", [(485.0, 100.0), (485.0, 160.0), (85.0, 160.0), (85.0, 100.0)].as_slice()),
        ("485,70 85,70", [].as_slice()),
    ];
    for (points, path) in cases {
        let drawing = open(&bent("JaWE", points, "485,270"));
        assert_eq!(path_in_file(&drawing, "f3"), path, "{points}");
    }
}

#[test]
fn a_point_that_is_no_finite_number_and_the_points_of_another_editor_are_left_out_as_before() {
    let drawing = open(&bent("JaWE", "485,160 x,160", "485,270"));
    assert!(link(&drawing, "f3").path.is_empty());
    assert_eq!(noted(&drawing, xpdl_class::PATH_LEFT_OUT), (1, vec!["f3"]));
    let drawing = open(&bent("other", "485,160 85,160", "485,270"));
    assert!(link(&drawing, "f3").path.is_empty() && link(&drawing, "f4").path.is_empty());
    assert_eq!(noted(&drawing, xpdl_class::PATH_LEFT_OUT), (2, vec!["f3", "f4"]));
}
