use super::super::ids::Named;
use super::super::part::Part;
use super::super::version::{FIRST, Version};
use super::*;
use crate::Drawing;
use crate::model::{End, Kind, Look, Place};
use crate::names::Names;
use crate::raw::{RawBounds, RawEdge, RawShape, Source};
use crate::resolve::Model;

const SPACE: &str = "http://www.wfmc.org/2009/XPDL2.2";

const BLOCKS: &str = r#"<WorkflowProcesses><WorkflowProcess Id="p"><ActivitySets><ActivitySet Id="S"><Activities><Activity Id="x"/><Activity Id="y"/></Activities>
    <Transitions><Transition Id="f" From="x" To="y"/></Transitions></ActivitySet></ActivitySets>
    <Activities><Activity Id="b"><BlockActivity ActivitySetId="S" View="EXPANDED"/></Activity><Activity Id="c"><BlockActivity ActivitySetId="S"/></Activity>
    </Activities></WorkflowProcess></WorkflowProcesses>"#;

/// Reads the package `body` as far as its places, gives it to `places` and draws the pages that gives.
fn drawn(body: &str, places: impl for<'a> FnOnce(&mut Front<'a>) -> Vec<RawDiagram<'a>>) -> Drawing {
    let root = crate::tree(format!(r#"<Package xmlns="{SPACE}">{body}</Package>"#).as_bytes(), 1 << 28).unwrap();
    let package = Part::new(&root, [SPACE, FIRST], &mut Names::default());
    let mut front = Front::read(&package, Version::TwoTwo).unwrap();
    let diagrams = places(&mut front);
    crate::drawn::pages(Model::resolve(front.finished(diagrams))).unwrap()
}

/// A shape of the node called `id`, at a place of its own by its number in the list.
fn shape<'a>(front: &Front<'a>, id: &'static str, is_expanded: bool) -> RawShape<'a> {
    let at = front.raw.nodes.iter().position(|node| node.id == id).unwrap();
    let left = f64::from(u32::try_from(at).unwrap()) * 200.0;
    RawShape {
        id: "",
        of: Some(Ref { id: None, found: Some(Owner::Node(at)), attribute: "" }),
        bounds: RawBounds { x: Some(left), y: Some(0.0), width: Some(96.0), height: Some(48.0) },
        label: None,
        text_size: None,
        is_expanded,
        has_marker: false,
        is_vertical: false,
        look: Look::default(),
        settings: Vec::new(),
    }
}

fn count(drawing: &Drawing, class: &str) -> (u64, Vec<String>) {
    drawing.notes.get(class).map_or((0, Vec::new()), |noted| (noted.count, noted.cases.clone()))
}

fn ids(drawing: &Drawing) -> Vec<Vec<&str>> {
    drawing.pages.iter().map(|page| page.nodes.iter().map(|node| node.label.id.as_ref()).collect()).collect()
}

#[test]
fn what_a_set_holds_is_drawn_beside_the_block_that_is_open() {
    let drawing = drawn(BLOCKS, |front| {
        assert!(front.given.nodes.iter().filter(|node| node.asks_open).count() == 1);
        let shapes = vec![shape(front, "b", true), shape(front, "x", false), shape(front, "y", false), shape(front, "c", false)];
        let edge = RawEdge {
            id: "",
            of: Some(Ref { id: None, found: Some(Owner::Flow(0)), attribute: "" }),
            from: None,
            to: None,
            points: vec![(96.0, 24.0), (200.0, 24.0)],
            is_whole: true,
            envelope: None,
            label: None,
            text_size: None,
            name: "".into(),
            look: Look::default(),
            settings: Vec::new(),
        };
        vec![RawDiagram { source: Source::Worked(96.0), shapes, edges: vec![edge], ..RawDiagram::default() }]
    });
    assert_eq!(ids(&drawing).len(), 1);
    let page = &drawing.pages[0];
    let open: Vec<&str> = page.nodes.iter().filter(|node| node.is_expanded).map(|node| node.label.id.as_ref()).collect();
    assert_eq!((page.nodes.len(), open), (4, vec!["b"]));
    let sizes: Vec<_> = page.nodes.iter().map(|node| if let Place::At(frame) = node.place { frame.size } else { (0.0, 0.0) }).collect();
    assert_eq!(sizes, [(1.0, 0.5); 4]);
    assert_eq!((page.links.len(), page.links[0].path.len()), (1, 2));
    // The other block of the set is closed over it.
    assert_eq!(count(&drawing, class::SUBPROCESS_CONTENT_HIDDEN), (1, vec!["c".to_owned()]));
    assert_eq!(count(&drawing, class::NOT_DEPICTED), (0, vec![]));
    assert_eq!(count(&drawing, class::UNITS_USED), (0, vec![]));
}

#[test]
fn a_shape_no_page_has_is_missing_and_one_the_places_hide_is_not() {
    let body = r#"<WorkflowProcesses><WorkflowProcess Id="p"><Activities><Activity Id="a"/><Activity Id="b"/><Activity Id="c"><Implementation><Tool/></Implementation></Activity>
        </Activities><Transitions><Transition Id="f" From="a" To="b"/><Transition Id="g" From="a" To="c"/></Transitions></WorkflowProcess></WorkflowProcesses>"#;
    let drawing = drawn(body, |front| {
        front.raw.nodes[2].is_left_out = true;
        front.raw.flows[1].is_left_out = true;
        vec![RawDiagram { shapes: vec![shape(front, "a", false)], ..RawDiagram::default() }]
    });
    assert_eq!(ids(&drawing), [["a"]]);
    assert_eq!(count(&drawing, class::NOT_DEPICTED), (2, vec!["b".to_owned(), "f".to_owned()]));
    // What is told of a shape that is drawn plain is not told of one that is not drawn.
    assert_eq!(count(&drawing, xpdl_class::TASK_KIND_UNSUPPORTED), (0, vec![]));
}

#[test]
fn pages_without_places_are_laid_out_each_with_what_it_names() {
    let body = r#"<Pages><Page Id="1" Name="Order"/><Page Id="2" Name="Returns"/></Pages><WorkflowProcesses>
        <WorkflowProcess Id="p"><Activities><Activity Id="a"/></Activities></WorkflowProcess>
        <WorkflowProcess Id="q"><Activities><Activity Id="b"/></Activities></WorkflowProcess></WorkflowProcesses>
        <MessageFlows><MessageFlow Id="m" Source="a" Target="b"/></MessageFlows>"#;
    let drawing = drawn(body, |front| {
        let page = |front: &Front<'_>, at: usize, id| {
            let name = front.given.pages[at].name.clone();
            (name, front.raw.nodes.iter().position(|node| node.id == id).unwrap())
        };
        let pages = [page(front, 0, "a"), page(front, 1, "b")];
        let ids = ["a", "b"];
        pages
            .into_iter()
            .zip(ids)
            .map(|((name, _), id)| RawDiagram { name, shapes: vec![shape(front, id, false)], ..RawDiagram::default() })
            .collect()
    });
    let names: Vec<&str> = drawing.pages.iter().map(|page| page.name.as_str()).collect();
    assert_eq!((names, ids(&drawing)), (vec!["Order", "Returns"], vec![vec!["a"], vec!["b"]]));
    assert_eq!(count(&drawing, class::LAYOUT_MADE), (2, vec!["no places".to_owned()]));
    assert_eq!(count(&drawing, class::NOT_DEPICTED), (1, vec!["m".to_owned()]));
}

#[test]
fn an_end_found_by_the_path_is_the_end_of_the_connector() {
    let body = r#"<Associations><Association Id="h"/><Association Id="i"/></Associations><WorkflowProcesses><WorkflowProcess Id="p"><Activities><Activity Id="a"/>
        </Activities></WorkflowProcess></WorkflowProcesses>"#;
    let drawing = drawn(body, |front| {
        let at = |id: &'static str| front.raw.nodes.iter().position(|node| node.id == id).unwrap();
        let found = [Owner::Node(at("a")), Owner::Point];
        let flow = &mut front.raw.flows[0];
        flow.sources[0].found = Some(found[0]);
        flow.target.as_mut().unwrap().found = Some(found[1]);
        let edge = RawEdge {
            id: "",
            of: Some(Ref { id: None, found: Some(Owner::Flow(0)), attribute: "" }),
            from: None,
            to: None,
            points: vec![(96.0, 24.0), (300.0, 24.0)],
            is_whole: true,
            envelope: None,
            label: None,
            text_size: None,
            name: "".into(),
            look: Look::default(),
            settings: Vec::new(),
        };
        vec![RawDiagram { source: Source::Worked(96.0), shapes: vec![shape(front, "a", false)], edges: vec![edge], ..RawDiagram::default() }]
    });
    let link = &drawing.pages[0].links[0];
    assert_eq!((link.label.id.as_ref(), link.from, link.to), ("h", End::Node(0), End::Free));
    // The other one names nothing, which is told once.
    assert_eq!(count(&drawing, class::REFERENCE_UNRESOLVED), (1, vec!["i: Source".to_owned()]));
    assert_eq!(count(&drawing, class::END_UNGLUED), (0, vec![]));
}

#[test]
fn a_group_with_a_place_is_drawn_with_the_name_of_its_category() {
    let group = |id: &str, own: &str, body: &str| format!(r#"<Artifact Id="{id}" ArtifactType="Group" {own}>{body}</Artifact>"#);
    let body = [
        group("a", r#"Name="d""#, r#"<Group Name="b"><Category Name="Q1"/></Group>"#),
        group("b", r#"Name="d" Group="c""#, r#"<Group Name="b"/>"#),
        group("c", r#"Name="d" Group="c""#, "<Group/>"),
        group("d", r#"Name="d""#, ""),
        group("e", "", ""),
    ];
    let drawing = drawn(&format!("<Artifacts>{}</Artifacts>", body.concat()), |front| {
        let shapes = ["a", "b", "c", "d"].map(|id| shape(front, id, false)).into();
        vec![RawDiagram { source: Source::Worked(96.0), shapes, ..RawDiagram::default() }]
    });
    let texts: Vec<(&Kind, &str)> = drawing.pages[0].nodes.iter().map(|node| (&node.kind, node.label.text.as_ref())).collect();
    assert_eq!(texts, [(&Kind::Group, "Q1"), (&Kind::Group, "b"), (&Kind::Group, "c"), (&Kind::Group, "d")]);
    assert_eq!(count(&drawing, class::NOT_DEPICTED), (1, vec!["e".to_owned()]));
}

#[test]
fn the_walks_from_set_to_set_and_from_lane_to_lane_take_no_more_steps_than_there_are_references() {
    let read = |body: &str| {
        let root = crate::tree(format!(r#"<Package xmlns="{SPACE}">{body}</Package>"#).as_bytes(), 1 << 28).unwrap();
        let package = Part::new(&root, [SPACE, FIRST], &mut Names::default());
        Front::read(&package, Version::TwoTwo).map(|front| (front.steps, front.raw.nodes.len(), front.given.lanes.len()))
    };
    // Every set of 60 opens every one: a walk that does not mark them never ends.
    let blocks: String = (0..60).map(|set| format!(r#"<Activity><BlockActivity ActivitySetId="S{set}"/></Activity>"#)).collect();
    let sets: String = (0..60).map(|set| format!(r#"<ActivitySet Id="S{set}"><Activities>{blocks}</Activities></ActivitySet>"#)).collect();
    let file = format!(
        "<WorkflowProcesses><WorkflowProcess><ActivitySets>{sets}</ActivitySets><Activities>{blocks}</Activities></WorkflowProcess></WorkflowProcesses>"
    );
    let (steps, nodes, _) = read(&file).unwrap();
    assert_eq!(nodes, 61 * 60);
    assert!(steps <= u64::try_from(nodes).unwrap(), "{steps} steps for {nodes} blocks");
    // Each lane names one of 8 in a chain, and all the chain's own.
    let chain: String = (0..8).map(|at| format!(r#"<Lane Id="L{at}" ParentLane="L{}"/>"#, at + 1)).collect();
    let lanes: String = (0..5_000).map(|_| r#"<Lane ParentLane="L0"/>"#).collect();
    let (steps, _, lanes) = read(&format!(r#"<Pools><Pool><Lanes>{chain}<Lane Id="L8"/>{lanes}</Lanes></Pool></Pools>"#)).unwrap();
    assert_eq!(lanes, 5_009);
    assert!(steps <= 2 * 16 * u64::try_from(lanes).unwrap(), "{steps} steps for {lanes} lanes");
}

#[test]
fn a_reference_looks_near_first_and_then_further() {
    let steps = |name: &str| format!(r#"<Activities><Activity Id="a" Name="{name}"/></Activities>"#);
    let body = format!(
        r#"<WorkflowProcesses><WorkflowProcess Id="p"><ActivitySets><ActivitySet Id="S">{}</ActivitySet></ActivitySets>{}</WorkflowProcess>
        <WorkflowProcess Id="q">{}</WorkflowProcess></WorkflowProcesses>"#,
        steps("in S"),
        steps("in p"),
        steps("in q")
    );
    let root = crate::tree(format!(r#"<Package xmlns="{SPACE}">{body}</Package>"#).as_bytes(), 1 << 28).unwrap();
    let package = Part::new(&root, [SPACE, FIRST], &mut Names::default());
    let front = Front::read(&package, Version::TwoTwo).unwrap();
    let home = |process, set| super::super::ids::Home { process, set };
    let name = |at: Option<usize>| at.map(|at| front.raw.nodes[at].name.to_string());
    let near = |process, set| name(front.ids.near(Named::Step, home(process, set), "a"));
    assert_eq!(near(Some(0), Some(0)).as_deref(), Some("in S"));
    assert_eq!(near(Some(0), None).as_deref(), Some("in p"));
    assert_eq!(near(Some(1), None).as_deref(), Some("in q"));
    assert_eq!(near(None, None).as_deref(), Some("in S"));
    assert_eq!(front.ids.near(Named::Data, home(Some(0), None), "a"), None);
}
