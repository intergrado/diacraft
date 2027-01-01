//! Small XPDL packages put together from their parts, and what their drawings hold.

use diacraft_bpmn::model::{Kind, Link, Node, Page};
use diacraft_bpmn::notes::{class, xpdl_class};
use diacraft_bpmn::{Drawing, Error, xpdl};

pub const V1_0: &str = "http://www.wfmc.org/2002/XPDL1.0";
pub const V2_0: &str = "http://www.wfmc.org/2004/XPDL2.0alpha";
pub const V2_1: &str = "http://www.wfmc.org/2008/XPDL2.1";
pub const V2_2: &str = "http://www.wfmc.org/2009/XPDL2.2";

/// More than any file of these tests may take.
pub const ROOM: usize = 1 << 30;

pub fn package_in(space: &str, body: &str) -> String {
    format!(r#"<Package xmlns="{space}" Id="k" Name="K">{body}</Package>"#)
}

pub fn package(body: &str) -> String {
    package_in(V2_2, body)
}

/// The process `id`, of the parts `body`, alone in its list.
pub fn process(id: &str, body: &str) -> String {
    format!(r#"<WorkflowProcesses><WorkflowProcess Id="{id}">{body}</WorkflowProcess></WorkflowProcesses>"#)
}

/// The two lists of a process or a set.
pub fn steps_and_flows(steps: &str, flows: &str) -> String {
    format!("<Activities>{steps}</Activities><Transitions>{flows}</Transitions>")
}

/// A package of version 2.2 with one process `p` of these steps and flows.
pub fn one_process(steps: &str, flows: &str) -> String {
    package(&process("p", &steps_and_flows(steps, flows)))
}

pub fn step(id: &str, body: &str) -> String {
    format!(r#"<Activity Id="{id}">{body}</Activity>"#)
}

pub fn task(id: &str) -> String {
    step(id, "<Implementation><Task/></Implementation>")
}

pub fn task_of(id: &str, kind: &str) -> String {
    step(id, &format!("<Implementation><Task>{kind}</Task></Implementation>"))
}

pub fn route(id: &str, attributes: &str) -> String {
    step(id, &format!("<Route {attributes}/>"))
}

pub fn block(id: &str, set: &str) -> String {
    step(id, &format!(r#"<BlockActivity ActivitySetId="{set}"/>"#))
}

pub fn flow(id: &str, from: &str, to: &str) -> String {
    format!(r#"<Transition Id="{id}" From="{from}" To="{to}"/>"#)
}

pub fn try_open(file: &str) -> Result<Drawing, Error> {
    xpdl::read(file.as_bytes(), ROOM)
}

pub fn open(file: &str) -> Drawing {
    try_open(file).unwrap_or_else(|error| panic!("{error}\n{file}"))
}

/// The words of the refusal of `file`.
pub fn refused(file: &str) -> String {
    try_open(file).map(drop).unwrap_err().words
}

pub fn only(drawing: &Drawing) -> &Page {
    assert_eq!(drawing.pages.len(), 1);
    &drawing.pages[0]
}

pub fn place_of(drawing: &Drawing, id: &str) -> usize {
    only(drawing).nodes.iter().position(|node| node.label.id.as_ref() == id).unwrap_or_else(|| panic!("no shape {id}"))
}

pub fn node<'d>(drawing: &'d Drawing, id: &str) -> &'d Node {
    &only(drawing).nodes[place_of(drawing, id)]
}

pub fn kind<'d>(drawing: &'d Drawing, id: &str) -> &'d Kind {
    &node(drawing, id).kind
}

pub fn link<'d>(drawing: &'d Drawing, id: &str) -> &'d Link {
    only(drawing).links.iter().find(|link| link.label.id.as_ref() == id).unwrap_or_else(|| panic!("no connector {id}"))
}

pub fn ids(drawing: &Drawing) -> Vec<&str> {
    only(drawing).nodes.iter().map(|node| node.label.id.as_ref()).collect()
}

/// The count and the cases of `class`.
pub fn noted<'d>(drawing: &'d Drawing, class: &str) -> (u64, Vec<&'d str>) {
    drawing.notes.get(class).map_or((0, Vec::new()), |noted| (noted.count, noted.cases.iter().map(String::as_str).collect()))
}

/// Holds when the drawing tells `expected` and nothing else, but for the version and the layout, which every file here has.
pub fn assert_told(drawing: &Drawing, expected: &[(&str, u64, &[&str])]) {
    let usual = [xpdl_class::VERSION_READ, class::LAYOUT_MADE];
    let told: Vec<_> = drawing.notes.iter().filter(|(class, _)| !usual.contains(class)).map(|(class, _)| (class, noted(drawing, class))).collect();
    let mut expected: Vec<_> = expected.iter().map(|(class, count, cases)| (*class, (*count, cases.to_vec()))).collect();
    let order = |class: &str| class::ALL.iter().chain(&xpdl_class::ALL).position(|known| *known == class);
    expected.sort_by_key(|(class, _)| order(class));
    assert_eq!(told, expected);
}
