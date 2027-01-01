//! The vectors, each a test with its number: here those that ask for no places.

mod any;
mod faults;
mod hostile;
mod limits;
mod parts;
mod places;
mod seeds;

use diacraft_bpmn::model::{Condition, End, Form, Kind, LinkKind, Of, PageIds, Part, Position, Task, Trigger};
use diacraft_bpmn::notes::{class, xpdl_class};
use diacraft_bpmn::{ErrorKind, xpdl};

use crate::support::{
    ROOM, V1_0, V2_0, V2_1, V2_2, assert_told, flow, ids, kind, link, node, noted, one_process, only, open, package, package_in, place_of, process,
    refused, step, steps_and_flows, task, try_open,
};

/// As the specification writes it.
const FIRST: &str = r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities><Activity Id="s" Name="Order in"><Event><StartEvent Trigger="None"/></Event></Activity><Activity Id="t" Name="Check"><Implementation><Task/></Implementation></Activity><Activity Id="e"><Event><EndEvent/></Event></Activity></Activities><Transitions><Transition Id="f1" From="s" To="t"/><Transition Id="f2" From="t" To="e"/></Transitions></WorkflowProcess></WorkflowProcesses></Package>"#;

/// [`FIRST`] with `more` in the step `t`, `on_step` among its attributes, and `before` in the package before its processes.
fn first_with(before: &str, on_step: &str, more: &str) -> String {
    let file = FIRST.replace(r#"Name="Check">"#, &format!(r#"Name="Check" {on_step}>{more}"#));
    file.replace("<WorkflowProcesses>", &format!("{before}<WorkflowProcesses>"))
}

#[test]
fn v1_a_process_of_three_steps_opens_as_its_bpmn_model_does() {
    let drawing = open(FIRST);
    let page = only(&drawing);
    assert_eq!(ids(&drawing), ["s", "t", "e"]);
    let texts: Vec<&str> = page.nodes.iter().map(|node| node.label.text.as_ref()).collect();
    assert_eq!(texts, ["Order in", "Check", ""]);
    assert_eq!(*kind(&drawing, "s"), Kind::Event { position: Position::Start, trigger: Trigger::None });
    assert!(matches!(kind(&drawing, "t"), Kind::Activity { form: Form::Task { task: Task::Plain, .. }, .. }));
    assert_eq!(*kind(&drawing, "e"), Kind::Event { position: Position::End, trigger: Trigger::None });
    let links: Vec<_> = page.links.iter().map(|link| (link.kind, link.from, link.to)).collect();
    let plain = LinkKind::Sequence(Condition::None);
    assert_eq!(links, [(plain, End::Node(0), End::Node(1)), (plain, End::Node(1), End::Node(2))]);
    assert_eq!(noted(&drawing, class::LAYOUT_MADE), (1, vec!["no places"]));
    assert_eq!(noted(&drawing, xpdl_class::VERSION_READ), (1, vec!["2.2"]));
    assert_told(&drawing, &[]);

    // Its twin in BPMN is the same drawing, but for the words of the notes and what its page keeps for a BPMN file written from it: the ids, which process it has, and that
    // process's name, which is not the page's.
    let twin = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p" name="P"><startEvent id="s" name="Order in"/><task id="t" name="Check"/>
        <endEvent id="e"/><sequenceFlow id="f1" sourceRef="s" targetRef="t"/><sequenceFlow id="f2" sourceRef="t" targetRef="e"/></process></definitions>"#;
    let mut twins = diacraft_bpmn::read(twin.as_bytes(), ROOM).unwrap().pages;
    let twin = &mut twins[0];
    let kept = (std::mem::take(&mut twin.ids), twin.process.take(), std::mem::take(&mut twin.settings));
    assert_eq!((kept.0, kept.1), (PageIds { process: "p".into(), ..PageIds::default() }, Some(0)));
    let [Part { of: Of::Process, details: Some(details), beside: Some(beside), .. }] = kept.2.parts.as_slice() else { panic!("{:?}", kept.2) };
    assert_eq!((details.attrs.as_slice(), details.children.len(), beside.as_ref()), ([("name".to_owned(), "P".to_owned())].as_slice(), 0, ""));
    assert_eq!(drawing.pages, twins);
}

#[test]
fn v4_the_namespace_says_which_version_a_file_is_in() {
    let body = |header: &str| {
        let step = |id| step(id, "<Implementation><No/></Implementation>");
        format!("{header}{}", process("p", &steps_and_flows(&(step("a") + &step("b")), &flow("f", "a", "b"))))
    };
    let header = |version: &str| format!("<PackageHeader><XPDLVersion> {version}\n</XPDLVersion></PackageHeader>");
    for (space, version) in [(V1_0, "1.0"), (V2_0, "2.0"), (V2_1, "2.1"), (V2_2, "2.2")] {
        let file = package_in(space, &body(""));
        let drawing = open(&file);
        assert_eq!((ids(&drawing), only(&drawing).links.len()), (vec!["a", "b"], 1));
        assert_eq!(noted(&drawing, xpdl_class::VERSION_READ), (1, vec![version]));
        assert_eq!(noted(&open(&package_in(space, &body(&header(version)))), xpdl_class::VERSION_READ), (1, vec![version]));
        assert!(xpdl::is_package(file.as_bytes()));
        assert_told(&drawing, &[]);
    }
    let older = open(&package_in(V2_1, &body(&header("1.0"))));
    assert_eq!(noted(&older, xpdl_class::VERSION_READ), (1, vec!["2.1, header 1.0"]));

    // In no namespace the header decides, and the name of the file has to say that it is XPDL.
    let bare = package_in("", &body(&header("2.0")));
    assert_eq!(noted(&open(&bare), xpdl_class::VERSION_READ), (1, vec!["2.0"]));
    assert!(!xpdl::is_package(bare.as_bytes()));
    let is_none = "not an XPDL file: its root is not an XPDL Package element";
    for file in [package_in("", &body("")), package_in("", &body(&header("3.0"))), package_in("urn:other", ""), format!(r#"<Pool xmlns="{V2_2}"/>"#)]
    {
        assert_eq!(refused(&file), is_none);
        assert!(!xpdl::is_package(file.as_bytes()));
    }
    let later = package_in("http://www.wfmc.org/2030/XPDL9.0", &body(""));
    assert_eq!(refused(&later), "written in a version of XPDL that DiaCraft does not read: http://www.wfmc.org/2030/XPDL9.0");
    assert_eq!(try_open(&later).unwrap_err().kind, ErrorKind::NotAModel);
    assert!(!xpdl::is_package(later.as_bytes()));
}

#[test]
fn a_version_that_is_not_read_is_named_in_120_characters() {
    let before = "written in a version of XPDL that DiaCraft does not read: ";
    let publisher = "http://www.wfmc.org/";
    let long = package_in(&(publisher.to_owned() + &"x".repeat(1_000)), "");
    assert_eq!(refused(&long), format!("{before}{publisher}{}", "x".repeat(100)));
    // A character that no font shows is written out by its number.
    let hidden = package_in(&(publisher.to_owned() + &"\u{10FFFD}".repeat(1_000)), "");
    assert_eq!(refused(&hidden), format!("{before}{publisher}{}", r"\u{10fffd}".repeat(10)));
}

#[test]
fn v18_an_id_is_looked_for_among_the_elements_a_reference_can_name() {
    let pools = r#"<Pools><Pool Id="p" Process="p"/><Pool Id="B"/></Pools>
        <MessageFlows><MessageFlow Id="m" Source="B" Target="p"/></MessageFlows>"#;
    let drawing = open(&package(&(pools.to_owned() + &process("p", &steps_and_flows(&task("t"), "")))));
    assert_eq!((link(&drawing, "m").from, link(&drawing, "m").to), (End::Pool(1), End::Pool(0)));
    assert_told(&drawing, &[]);

    let set = format!(r#"<ActivitySets><ActivitySet Id="b">{}</ActivitySet></ActivitySets>"#, steps_and_flows(&task("x"), ""));
    let file = package(&process("p", &(set + &steps_and_flows(&crate::support::block("b", "b"), ""))));
    assert_told(&open(&file), &[(class::SUBPROCESS_CONTENT_HIDDEN, 1, &["b"])]);

    // In version 1.0 an id is one element's within the list round it only.
    let steps = step("1", "") + &step("2", "");
    let one = |id: &str| format!(r#"<WorkflowProcess Id="{id}">{}</WorkflowProcess>"#, steps_and_flows(&steps, &flow("f", "1", "2")));
    let two = |space| package_in(space, &format!("<WorkflowProcesses>{}{}</WorkflowProcesses>", one("p"), one("q")));
    let drawing = open(&two(V1_0));
    assert_eq!(ids(&drawing), ["1", "2", "1", "2"]);
    let ends: Vec<_> = only(&drawing).links.iter().map(|link| (link.from, link.to)).collect();
    assert_eq!(ends, [(End::Node(0), End::Node(1)), (End::Node(2), End::Node(3))]);
    assert_told(&drawing, &[]);
    // In a later one the same file repeats three ids, and each flow still joins the steps beside it.
    let later = open(&two(V2_2));
    assert_eq!(only(&later).links, only(&drawing).links);
    assert_told(&later, &[(class::ID_REPEATED, 3, &["1", "2", "f"])]);
}

#[test]
fn v29_what_a_drawing_has_no_place_for_is_told_by_its_kind() {
    let before = r#"<Participants/><DataFields><DataField Id="d1"/><DataField Id="d2"/></DataFields>"#;
    let more = r#"<Performers><Performer>clerk</Performer></Performers>
        <ExtendedAttributes><ExtendedAttribute Name="Cost" Value="3"/><ExtendedAttribute Name="Owner"><b/></ExtendedAttribute></ExtendedAttributes>"#;
    let drawing = open(&first_with(before, r#"x:tone="a" xmlns:x="urn:vendor""#, more));
    assert_eq!(drawing.pages, open(FIRST).pages);
    assert_told(
        &drawing,
        &[
            (class::EXTENSION_IGNORED, 1, &["urn:vendor"]),
            (xpdl_class::DETAILS_LEFT_OUT, 2, &["performers", "data fields"]),
            (xpdl_class::EXTENDED_LEFT_OUT, 2, &["Cost", "Owner"]),
        ],
    );
}

#[test]
fn v30_no_file_that_a_package_names_is_opened() {
    let import = r#"<ExternalPackages><ExternalPackage href="http://example.invalid/o.xpdl"/></ExternalPackages>"#;
    let drawing = open(&first_with(import, "", "<Documentation>/etc/hostname</Documentation>"));
    assert_eq!(node(&drawing, "t").label.documentation.as_ref(), "/etc/hostname");
    assert_eq!(only(&drawing).nodes.len(), 3);
    assert_told(&drawing, &[(class::IMPORT_IGNORED, 1, &[])]);
}

#[test]
fn v31_a_document_type_and_another_encoding_are_refused() {
    let entity = r#"<!DOCTYPE d [<!ENTITY a "aaaa">]>"#.to_owned() + &FIRST.replace("Check", "&a;");
    let outside = r#"<!DOCTYPE d SYSTEM "http://example.invalid/x.dtd">"#.to_owned() + FIRST;
    for file in [entity, outside] {
        assert_eq!(try_open(&file).unwrap_err().kind, ErrorKind::DocumentType);
        assert!(!xpdl::is_package(file.as_bytes()));
    }
    let other = r#"<?xml version="1.0" encoding="UTF-7"?>"#.to_owned() + FIRST;
    assert_eq!(try_open(&other).unwrap_err().kind, ErrorKind::NotXml);
    let marked = [b"\xEF\xBB\xBF".as_slice(), br#"<?xml version="1.0" encoding="UTF-8"?>"#, FIRST.as_bytes()].concat();
    assert_eq!(xpdl::read(&marked, ROOM).unwrap(), open(FIRST));
    let wide: Vec<u8> = [0xFF, 0xFE].into_iter().chain(FIRST.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(xpdl::read(&wide, ROOM).unwrap_err().kind, ErrorKind::NotXml);
}

#[test]
fn v33_a_package_without_a_process_opens_as_one_empty_page() {
    let people = r#"<PackageHeader><XPDLVersion>2.2</XPDLVersion><Vendor>v</Vendor></PackageHeader>
        <Participants><Participant Id="a" Name="A"><ParticipantType Type="ROLE"/></Participant><Participant Id="b"/></Participants>"#;
    let drawing = open(&package(people));
    let page = only(&drawing);
    assert!(page.nodes.is_empty() && page.pools.is_empty() && page.links.is_empty() && page.areas.is_empty());
    assert_eq!(noted(&drawing, class::LAYOUT_MADE), (0, vec![]));
    assert_told(&drawing, &[(xpdl_class::NOTHING_TO_DRAW, 1, &[]), (xpdl_class::DETAILS_LEFT_OUT, 1, &["participants"])]);
    assert_told(&open(&package("")), &[(xpdl_class::NOTHING_TO_DRAW, 1, &[])]);
    // A process with nothing in it is no step.
    assert_told(&open(&package(&process("p", ""))), &[(xpdl_class::NOTHING_TO_DRAW, 1, &[])]);
}

#[test]
fn every_kind_of_detail_is_told_in_the_order_of_its_table() {
    let package_parts = r#"<Applications><Application Id="a"><FormalParameters><FormalParameter Id="z"/></FormalParameters></Application></Applications>
        <TypeDeclarations><TypeDeclaration Id="y"/></TypeDeclarations><PartnerLinkTypes><PartnerLinkType Id="w"/></PartnerLinkTypes>
        <Participants><Participant Id="r"/></Participants><DataFields><DataField Id="d"/></DataFields>"#;
    let step_parts = r##"<Performer>r</Performer><Limit>3</Limit><Icon>i.png</Icon><SimulationInformation><Cost>1</Cost></SimulationInformation>
        <Assignments><Assignment><Target>x</Target></Assignment></Assignments><InputSets><InputSet><Input ArtifactId="n"/></InputSet></InputSets>
        <NodeGraphicsInfos><NodeGraphicsInfo FillColor="#fff"/></NodeGraphicsInfos><FormalParameters><FormalParameter Id="q"/></FormalParameters>"##;
    let drawing = open(&first_with(package_parts, r#"IsATransaction="1""#, step_parts));
    let words = [
        "performers",
        "participants",
        "applications",
        "data fields",
        "parameters",
        "data types",
        "assignments",
        "input and output rules",
        "execution settings",
        "simulation figures",
        "web service links",
        "transactions",
        "icons",
        "colors and line styles",
    ];
    assert_told(&drawing, &[(xpdl_class::DETAILS_LEFT_OUT, 14, &words)]);
}

#[test]
fn an_element_no_rule_reads_is_counted_by_its_name() {
    let drawing =
        open(&first_with("<Surprise><Pool/><ExtendedAttributes><ExtendedAttribute Name='In'/></ExtendedAttributes></Surprise>", "", "<Pool/>"));
    assert_eq!(drawing.pages, open(FIRST).pages);
    assert_told(&drawing, &[(class::ELEMENT_UNSUPPORTED, 2, &["Surprise", "Pool"]), (xpdl_class::EXTENDED_LEFT_OUT, 1, &["In"])]);
}

#[test]
fn what_only_repeats_the_file_or_sorts_it_is_passed_over_without_a_word() {
    let split = |refs: &str| {
        let restriction = format!(r#"<TransitionRestriction><Split Type="AND">{refs}</Split></TransitionRestriction>"#);
        step("a", &format!("<TransitionRestrictions>{restriction}</TransitionRestrictions>"))
    };
    let call = |point: &str| step("b", &format!(r#"<Implementation><SubFlow Id="far">{point}</SubFlow></Implementation>"#));
    let sorted = |categories: &str| step("c", &format!(r#"<Object Id="o">{categories}</Object>"#));
    let flows = flow("f", "a", "b") + &flow("g", "a", "c");
    let refs = r#"<TransitionRefs><TransitionRef Id="f"/><TransitionRef Id="g"/></TransitionRefs>"#;
    let point = r#"<EndPoint EndPointType="WSDL"><ExternalReference location="far.wsdl"/></EndPoint>"#;
    let categories = r#"<Categories><Category Id="k" Name="Red"/></Categories>"#;
    let drawing = open(&one_process(&(split(refs) + &call(point) + &sorted(categories)), &flows));
    assert_told(&drawing, &[]);
    assert_eq!(drawing, open(&one_process(&(split("") + &call("") + &sorted("")), &flows)));

    // Where the standard has none of them, each is an element that no rule reads.
    let drawing = open(&one_process(&step("a", &(refs.to_owned() + categories)), ""));
    assert_told(&drawing, &[(class::ELEMENT_UNSUPPORTED, 2, &["TransitionRefs", "Categories"])]);
}

#[test]
fn a_file_may_mix_the_elements_of_version_one_with_its_own() {
    let file = FIRST.replace("<Package ", &format!(r#"<x:Package xmlns:x="{V2_1}" xmlns:o="{V1_0}" "#));
    let file = file.replace("</Package>", "</x:Package>").replace(r#"xmlns="http://www.wfmc.org/2009/XPDL2.2""#, &format!(r#"xmlns="{V2_1}""#));
    let file = file.replace("<Transitions>", "<o:Transitions>").replace("</Transitions>", "</o:Transitions>");
    let drawing = open(&file);
    assert_eq!(drawing.pages, open(FIRST).pages);
    assert_eq!(place_of(&drawing, "e"), 2);
    assert_told(&drawing, &[]);
}
