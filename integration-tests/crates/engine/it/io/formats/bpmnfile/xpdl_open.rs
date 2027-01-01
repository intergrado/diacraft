//! Opening an XPDL package with `file.open`. The files are written here.

use diacraft_doc::{CellAddr, Lookup, RowKey, TextPart};
use diacraft_engine::stencil::files;
use diacraft_engine::stencil::store::{self, Provider, with_provider};
use diacraft_engine::{EngineError, OpenProblem, Session};
use serde_json::{Value, json};

use crate::io::formats::legacyxmlfile::legacy_xml_open::document as legacy_drawing;
use crate::{run, support::native_common::Dir};

const SPACE: &str = "http://www.wfmc.org/2009/XPDL2.2";

/// The body: a start event, a task and an end event, joined in a row, with no places.
const V1_BODY: &str = r#"<PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities><Activity Id="s" Name="Order in"><Event><StartEvent Trigger="None"/></Event></Activity><Activity Id="t" Name="Check"><Implementation><Task/></Implementation></Activity><Activity Id="e"><Event><EndEvent/></Event></Activity></Activities><Transitions><Transition Id="f1" From="s" To="t"/><Transition Id="f2" From="t" To="e"/></Transitions></WorkflowProcess></WorkflowProcesses>"#;

const NO_DOCUMENT_TYPE: &str = "holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened.";

fn package_in(space: &str, body: &str) -> String {
    format!(r#"<Package xmlns="{space}" Id="k" Name="K">{body}</Package>"#)
}

fn v1() -> String {
    package_in(SPACE, V1_BODY)
}

/// Writes `text` as `name` in `dir` and opens it in a new session.
fn opened(dir: &Dir, name: &str, text: &str) -> (Session, Value) {
    let path = dir.path(name);
    std::fs::write(&path, text).unwrap();
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    (s, answer)
}

/// The words and the problem `file.open` refuses `path` with.
fn refusal(s: &mut Session, path: &str) -> (OpenProblem, String) {
    match s.execute("file.open", &json!({ "path": path })) {
        Err(EngineError::CannotOpen { problem, msg, .. }) => (problem, msg),
        other => panic!("{path}: {other:?}"),
    }
}

/// The classes of the answer with their counts and cases.
fn noted(answer: &Value) -> Vec<(String, u64, Vec<String>)> {
    let notes = answer["imported"]["notes"].as_array().unwrap_or_else(|| panic!("no notes: {answer}"));
    notes
        .iter()
        .map(|note| {
            let cases = note["cases"].as_array().unwrap().iter().map(|case| case.as_str().unwrap().to_owned()).collect();
            (note["class"].as_str().unwrap().to_owned(), note["count"].as_u64().unwrap(), cases)
        })
        .collect()
}

/// The name of the master of each shape of the first page, and the characters of its text: its own, or its last member's, which is where the words of a figure made of members are.
fn shapes(s: &Session) -> Vec<(String, String)> {
    let doc = s.document().unwrap();
    let page = doc.page(1).unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let master = shape.master.and_then(|master| doc.master(master)).and_then(|master| master.name.clone()).unwrap_or_default();
            let held = shape.children.iter().next_back().map_or(&**shape, |last| &**last);
            let parts = held.text.iter().flat_map(|text| text.parts.iter());
            let text: String = parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
            (master.to_string(), text)
        })
        .collect()
}

/// The value of the Shape Data row `name` of the shape at `at` of the first page.
fn data(s: &Session, at: usize, name: &str) -> String {
    let shape = s.document().unwrap().page(1).unwrap().shapes.get(at).unwrap();
    let address = CellAddr::in_row("Property", None, RowKey::name(name), "Value");
    let Lookup::Found(cell) = shape.sheet.lookup(&address) else { panic!("missing {name}") };
    cell.value.as_ref().unwrap().text().to_owned()
}

/// By its own name, in any case, and as an `.xml` file whose root is a package, the file opens as a new drawing that is called after it.
#[test]
fn a_package_opens_as_a_new_drawing_by_the_names_of_both_kinds() {
    for (name, title) in [("t.xpdl", "t"), ("Order.XPDL", "Order"), ("order.xml", "order")] {
        let dir = Dir::new();
        let (s, answer) = opened(&dir, name, &v1());
        let file = &answer["file"];
        assert_eq!((&file["variant"], &file["form"], &file["kind"]), (&json!("xpdl"), &json!("xml"), &json!("drawing")), "{name}");
        assert_eq!((&file["new_from_import"], &file["pages"]), (&json!(true), &json!(1)), "{name}");
        assert_eq!(answer["history"], json!({ "undo": 0, "redo": 0 }), "{name}");
        assert!(s.path().is_none() && !s.is_dirty(), "{name}");
        assert_eq!(s.document().unwrap().title.as_ref(), title);
        assert_eq!(std::fs::read(dir.path(name)).unwrap(), v1().into_bytes(), "{name}");
        let expected = [("bpmn_layout_made", "no places"), ("xpdl_version_read", "2.2")];
        let expected: Vec<_> = expected.iter().map(|(class, case)| ((*class).to_owned(), 1, vec![(*case).to_owned()])).collect();
        assert_eq!(noted(&answer), expected, "{name}");
        let held = shapes(&s);
        let masters: Vec<&str> = held.iter().map(|(master, _)| master.as_str()).collect();
        assert_eq!(masters, ["Start Event", "Task", "End Event", "Sequence Flow", "Sequence Flow"], "{name}");
        assert_eq!(held[0].1, "Order in");
        assert_eq!(held[2].1, "");
        assert_eq!((data(&s, 0, "BpmnId"), data(&s, 1, "BpmnTaskType")), ("s".to_owned(), "None".to_owned()));
        assert_eq!(s.document().unwrap().page(1).unwrap().connects.len(), 4, "{name}: both flows are glued at both ends");
    }
}

/// A package that places its page gets the paper of the page's size and the way it is held.
#[test]
fn a_placed_page_gives_its_paper_and_way() {
    let dir = Dir::new();
    let step = r#"<Activities><Activity Id="t"><Implementation><Task/></Implementation><NodeGraphicsInfos><NodeGraphicsInfo Width="720" Height="960"><Coordinates XCoordinate="0" YCoordinate="0"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity></Activities>"#;
    let package = package_in(
        SPACE,
        &format!(
            r#"<PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P">{step}</WorkflowProcess></WorkflowProcesses>"#
        ),
    );
    let (s, _) = opened(&dir, "placed.xpdl", &package);
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().sheet.clone();
    let cell = |name: &str| page.cell(name).and_then(|cell| cell.value.as_ref()?.number());
    assert_eq!((cell("PaperKind"), cell("PrintPageOrientation")), (Some(1.0), Some(1.0)));
}

/// Each of the four namespaces opens, the header's other number is told, and a root with none is read by the header of a `.xpdl` file only.
#[test]
fn every_version_opens_and_a_root_with_no_namespace_needs_a_header_and_the_name() {
    let dir = Dir::new();
    let body = |number: &str| {
        format!(
            r#"<PackageHeader><XPDLVersion>{number}</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p"><Activities><Activity Id="a"><Implementation><No/></Implementation></Activity><Activity Id="b"><Implementation><No/></Implementation></Activity></Activities><Transitions><Transition Id="f" From="a" To="b"/></Transitions></WorkflowProcess></WorkflowProcesses>"#
        )
    };
    let versions = [
        ("http://www.wfmc.org/2002/XPDL1.0", "1.0", "1.0"),
        ("http://www.wfmc.org/2004/XPDL2.0alpha", "2.0", "2.0"),
        ("http://www.wfmc.org/2008/XPDL2.1", "2.1", "2.1"),
        (SPACE, "2.2", "2.2"),
        ("http://www.wfmc.org/2008/XPDL2.1", "1.0", "2.1, header 1.0"),
    ];
    for (space, header, told) in versions {
        let (s, answer) = opened(&dir, "v.xpdl", &package_in(space, &body(header)));
        assert!(noted(&answer).contains(&("xpdl_version_read".to_owned(), 1, vec![told.to_owned()])), "{space}: {answer}");
        assert_eq!(shapes(&s).iter().map(|(master, _)| master.as_str()).collect::<Vec<_>>(), ["Task", "Task", "Sequence Flow"], "{space}");
    }
    let bare = package_in("", &body("2.0")).replace(r#" xmlns="""#, "");
    let (_, answer) = opened(&dir, "bare.xpdl", &bare);
    assert!(noted(&answer).contains(&("xpdl_version_read".to_owned(), 1, vec!["2.0".to_owned()])), "{answer}");
    let as_xml = dir.path("bare.xml");
    std::fs::write(&as_xml, &bare).unwrap();
    let mut s = Session::isolated();
    let (_, words) = refusal(&mut s, &as_xml);
    assert!(!words.contains("XPDL"), "a root in no namespace is no package by its root alone: {words}");
}

/// Each refusal in its own words, and the drawing that was open is as it was.
#[test]
fn every_refusal_says_the_file_and_the_trouble_and_leaves_the_drawing_open_before() {
    let dir = Dir::new();
    let (mut s, _) = opened(&dir, "t.xpdl", &v1());
    let before = run(&mut s, "document.inspect", json!({}));
    let bad = dir.path("t.xpdl");
    for (text, problem, words) in refused_in_whole_words() {
        std::fs::write(&bad, &text).unwrap();
        assert_eq!(refusal(&mut s, &bad), (problem, words), "{:.120}", text);
        assert_eq!(run(&mut s, "document.inspect", json!({})), before);
    }
    let not_xml = [("<a>\n<b></a>".to_owned(), "line 2: "), (format!(r#"<?xml version="1.0" encoding="UTF-7"?>{}"#, v1()), "")];
    for (text, line) in not_xml {
        std::fs::write(&bad, &text).unwrap();
        let (problem, words) = refusal(&mut s, &bad);
        assert_eq!(problem, OpenProblem::Damaged, "{words}");
        assert!(words.starts_with(&format!("t.xpdl is not an XPDL file DiaCraft can read: {line}")) && words.ends_with('.'), "{words}");
        assert_eq!(run(&mut s, "document.inspect", json!({})), before);
    }
    assert!(!s.is_dirty());
}

/// Files that are refused in words that are known whole, with the problem of each: and a limit.
fn refused_in_whole_words() -> Vec<(String, OpenProblem, String)> {
    let document_type = format!("t.xpdl {NO_DOCUMENT_TYPE}");
    let entity = format!(r#"<!DOCTYPE d [<!ENTITY a "aaaa">]>{}"#, v1().replace(r#"Name="Check""#, r#"Name="&a;""#));
    let system = format!(r#"<!DOCTYPE d SYSTEM "http://example.invalid/x.dtd">{}"#, v1());
    let no_package = "t.xpdl is not an XPDL file: its root is not an XPDL Package element.";
    let newer = "t.xpdl is written in a version of XPDL that DiaCraft does not read: http://www.wfmc.org/2030/XPDL9.0.";
    let steps: String = (0..20_001).map(|at| format!(r#"<Activity Id="a{at}"/>"#)).collect();
    let many = package_in(
        SPACE,
        &format!(r#"<WorkflowProcesses><WorkflowProcess Id="p"><Activities>{steps}</Activities></WorkflowProcess></WorkflowProcesses>"#),
    );
    let too_many = "t.xpdl is an XPDL file DiaCraft cannot open: the file has more than 20000 steps, artifacts and data shapes.";
    vec![
        ("<!DOCTYPE d><a/>".to_owned(), OpenProblem::Damaged, document_type.clone()),
        (entity, OpenProblem::Damaged, document_type.clone()),
        (system, OpenProblem::Damaged, document_type),
        (package_in("http://www.wfmc.org/2030/XPDL9.0", "<PackageHeader/>"), OpenProblem::NotAPackage, newer.to_owned()),
        ("<a/>".to_owned(), OpenProblem::NotAPackage, no_package.to_owned()),
        (r#"<Package Id="k"/>"#.to_owned(), OpenProblem::NotAPackage, no_package.to_owned()),
        (many, OpenProblem::TooBig, too_many.to_owned()),
    ]
}

/// An `.xml` file that is not a package keeps what it did: the readers that know their files by content have it, and any other is refused as before.
#[test]
fn an_xml_file_that_is_no_package_behaves_as_before() {
    let dir = Dir::new();
    let model = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p"><task id="a"/></process></definitions>"#;
    let diagram = r#"<mxfile><diagram name="P"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="A" vertex="1" parent="1"><mxGeometry x="10" y="10" width="80" height="40" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#;
    let (_, answer) = opened(&dir, "drawio.xml", diagram);
    assert_eq!(answer["file"]["variant"], "drawio", "{answer}");
    let (_, answer) = opened(&dir, "legacy.xml", &legacy_drawing("<Pages><Page ID='1' NameU='P' Name='P'><Shapes/></Page></Pages>"));
    assert_ne!(answer["file"]["variant"], "xpdl", "{answer}");
    for (name, text) in [("model.xml", model), ("other.xml", "<a/>"), ("cut.xml", "<a>")] {
        let path = dir.path(name);
        std::fs::write(&path, text).unwrap();
        let mut s = Session::isolated();
        let (_, words) = refusal(&mut s, &path);
        assert!(!words.contains("XPDL") && !words.contains("BPMN"), "{name}: {words}");
        assert!(s.document().is_none());
    }
}

/// A drawing opened from a package has no file, and no save writes one named as XPDL.
#[test]
fn a_drawing_from_a_package_is_not_saved_under_an_xpdl_name() {
    let dir = Dir::new();
    let (mut s, _) = opened(&dir, "t.xpdl", &v1());
    let out = dir.path("copy.xpdl");
    let refused = s.execute("file.save_as", &json!({ "path": out })).unwrap_err().to_string();
    assert!(refused.contains("the file name must end in "), "{refused}");
    assert!(!std::path::Path::new(&out).exists());
    run(&mut s, "file.save_as", json!({ "path": dir.path("copy.vsdx") }));
    assert!(std::path::Path::new(&dir.path("copy.vsdx")).exists());
}

/// In the browser the stencil a package's shapes come from is a file that comes later: the open names what it waits for and changes nothing, and the same open is made once the file is here.
#[test]
fn in_the_browser_a_package_waits_for_the_stencil_of_its_shapes() {
    let dir = Dir::new();
    let path = dir.path("wait.xpdl");
    std::fs::write(&path, v1()).unwrap();
    let open = |s: &mut Session| s.execute("file.open", &json!({"path": path}));
    with_provider(&Provider::fetched(), || {
        let mut s = Session::isolated();
        match open(&mut s) {
            Err(EngineError::NotLoaded { stencil, .. }) => assert_eq!(stencil.as_str(), "bpmn"),
            other => panic!("{other:?}"),
        }
        assert!(s.document().is_none());
        assert_eq!(store::take_wanted().iter().map(|want| want.id.to_string()).collect::<Vec<_>>(), ["bpmn"]);
        store::supply("bpmn", files::build("bpmn").unwrap().bytes).unwrap();
        assert_eq!(open(&mut s).unwrap()["file"]["variant"], "xpdl");
        assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 5);
    });
}
