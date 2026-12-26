//! Where data is found, and what is said of it.

use super::*;

/// Each place that simulation data is taken from alone, and all of them in the order of the file.
#[test]
fn data_is_taken_at_every_place_of_the_rule() {
    let extension = |id: &str| format!("<extensionElements>{}</extensionElements>", data(id, ""));
    let (root, process) = (extension("root"), format!(r#"<process id="p">{}<task id="a"/></process>"#, extension("process")));
    let collaboration = format!(r#"<collaboration id="k">{}<participant id="P" processRef="p"/></collaboration>"#, extension("collaboration"));
    let relation = relationship("BPSimData", &data("relationship", ""));
    let plain = r#"<process id="p"><task id="a"/></process>"#;
    for (body, ids) in [
        (format!("{root}{plain}"), vec!["root"]),
        (process.clone(), vec!["process"]),
        (format!("{plain}{collaboration}"), vec!["collaboration"]),
        (format!("{plain}{relation}"), vec!["relationship"]),
        (format!("{root}{process}{collaboration}{relation}"), vec!["root", "process", "collaboration", "relationship"]),
    ] {
        let drawing = read(&file(&body));
        let found: Vec<&str> = scenarios(&drawing).into_iter().flatten().collect();
        assert_eq!(found, ids, "{body}");
        assert_eq!(told(&drawing), Vec::<&str>::new(), "{body}");
        assert_eq!(drawing.passed_over, 0, "{body}");
        assert!(drawing.pages.iter().all(|page| page.settings.parts.is_empty()), "{body}");
    }
}

/// The type of the relationship says nothing, and neither do the prefix and the version.
#[test]
fn the_type_the_prefix_and_the_version_say_nothing() {
    for body in [
        relationship("Simulation", &data("S", "")),
        relationship("BPSimData", &format!(r#"<BPSimData xmlns="{V2}"><Scenario id="S"/></BPSimData>"#)),
        relationship("BPSimData", &format!(r#"<x:BPSimData xmlns:x="{V1}"><x:Scenario id="S"/></x:BPSimData>"#)),
    ] {
        let drawing = read(&file(&format!("{PROCESS}{body}")));
        assert_eq!(scenarios(&drawing), [["S"]], "{body}");
    }
}

/// A declaration from further out that the content uses stands on the data. One that it does not use does not.
#[test]
fn data_brings_the_declarations_that_it_uses() {
    let drawing = read(&with_data(&data("S", r#"<sim:VendorExtension name="acme"><acme:colour rgb="112233"/></sim:VendorExtension>"#)));
    let wanted = format!(
        r#"<sim:BPSimData xmlns:sim="{V2}" xmlns:acme="urn:example:acme"><sim:Scenario id="S"><sim:VendorExtension name="acme"><acme:colour rgb="112233"/></sim:VendorExtension></sim:Scenario></sim:BPSimData>"#
    );
    assert_eq!(drawing.simulation.data, [element(&wanted)]);
}

/// Anywhere else it is a setting of another program, as any foreign element is.
#[test]
fn data_at_another_place_is_a_setting() {
    let inside = format!(r#"<process id="p"><task id="a"><extensionElements>{}</extensionElements></task></process>"#, data("S", ""));
    let drawing = read(&file(&inside));
    assert!(drawing.simulation.data.is_empty());
    assert_eq!(noted(&drawing, class::SETTINGS_KEPT), (1, vec![V2.to_owned()]));
    // An element of BPSim that is no data is left out where data is read, and told by its namespace.
    let stray = format!(r#"{PROCESS}{}"#, relationship("BPSimData", r#"<sim:Scenario id="S"/>"#));
    let drawing = read(&file(&stray));
    assert!(drawing.simulation.data.is_empty());
    assert_eq!(noted(&drawing, class::EXTENSION_IGNORED), (1, vec![V2.to_owned()]));
}

/// What stands beside the data in the same extension element is told and kept as it is without it.
#[test]
fn what_stands_beside_data_is_still_a_setting() {
    let body = format!(
        r#"<process id="p"><extensionElements>{}<acme:note/></extensionElements><task id="a"/></process>{}"#,
        data("S", r#"<acme:inside/>"#),
        relationship("x", &format!("<acme:more/>{}", data("T", "")))
    );
    let drawing = read(&file(&body));
    assert_eq!(scenarios(&drawing), [["S"], ["T"]]);
    assert_eq!(noted(&drawing, class::SETTINGS_KEPT), (1, vec!["urn:example:acme".to_owned()]));
    assert_eq!(noted(&drawing, class::EXTENSION_IGNORED), (1, vec!["urn:example:acme".to_owned()]));
    let kept: usize = drawing.pages.iter().flat_map(|page| &page.settings.parts).map(|part| part.content.len()).sum();
    assert_eq!(kept, 1);
}

/// A relationship without data is a technical detail. One with data is none, whether the data is taken or not. The other two are the performer, whose name no row can say, and
/// the id by which it names its resource.
#[test]
fn a_relationship_without_data_is_a_detail() {
    let kept = |text: &str| {
        let drawing = read(text);
        assert_eq!(drawing.passed_over, 0);
        noted(&drawing, class::DETAILS_KEPT).0
    };
    assert_eq!(kept(&file(&format!("{PROCESS}{}", relationship("x", "")))), 3);
    assert_eq!(kept(&with_data(&data("S", ""))), 2);
    assert_eq!(kept(&with_data(&format!("<sim:BPSimData>{}</sim:BPSimData>", "<sim:Scenario/>".repeat(65)))), 2);
}

/// A file without the data says nothing of a simulation.
#[test]
fn a_file_without_data_has_no_simulation() {
    let drawing = read(&file(PROCESS));
    assert_eq!(drawing.simulation, diacraft_bpmn::Simulation::default());
}

/// The data of an XPDL file is counted and not read.
#[test]
fn the_data_of_a_package_is_refused_with_its_reason() {
    let package = |more: &str| {
        let text = format!(
            r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" xmlns:sim="{V2}" Id="k"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="w"><Activities><Activity Id="1" Name="A"><Implementation><No/></Implementation></Activity></Activities></WorkflowProcess></WorkflowProcesses>{more}</Package>"#
        );
        diacraft_bpmn::xpdl::read(text.as_bytes(), ROOM).unwrap_or_else(|error| panic!("{error}"))
    };
    let drawing = package(&data("S", ""));
    assert!(drawing.simulation.data.is_empty());
    assert_eq!(noted(&drawing, class::SIMULATION_REFUSED), (1, vec!["simulation data in an XPDL file is not read".to_owned()]));
    assert_eq!(noted(&drawing, class::EXTENSION_IGNORED), (0, Vec::new()));
    assert_eq!(noted(&package(""), class::SIMULATION_REFUSED), (0, Vec::new()));
}
