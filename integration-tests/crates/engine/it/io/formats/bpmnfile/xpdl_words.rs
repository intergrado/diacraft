//! What the open of an XPDL package tells on the card: a sentence for each class, in the words of its table.

use diacraft_bpmn::notes::xpdl_class;
use diacraft_doc::{CellAddr, Lookup, RowKey};
use diacraft_engine::import::{Imported, Note, what_changed, words};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::{run, support::native_common::Dir};

const SPACE: &str = "http://www.wfmc.org/2009/XPDL2.2";

/// The kinds of detail, in the order of its table.
const DETAILS: [&str; 14] = [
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

/// The sentences for one and for two, with the cases that each class has: (class, cases, one, two).
const SENTENCES: [(&str, &[&str], &str, &str); 11] = [
    (
        xpdl_class::PLACE_MADE,
        &["t", "u"],
        "1 shape has no place in the file and stands where DiaCraft put it (t, u).",
        "2 shapes have no place in the file and stand where DiaCraft put them (t, u).",
    ),
    (
        xpdl_class::PATH_LEFT_OUT,
        &["f"],
        "1 line has points that do not meet its shapes, so DiaCraft chose its path (f).",
        "2 lines have points that do not meet their shapes, so DiaCraft chose their path (f).",
    ),
    (
        xpdl_class::END_BY_PATH,
        &["f"],
        "1 line does not say which shapes it joins, so its ends stand where the line ends (f).",
        "2 lines do not say which shapes they join, so their ends stand where the lines end (f).",
    ),
    (
        xpdl_class::NOT_SHOWN,
        &["a"],
        "1 element that the file marks as hidden is not drawn (a).",
        "2 elements that the file marks as hidden are not drawn (a).",
    ),
    (
        xpdl_class::DATA_NOT_PLACED,
        &["d"],
        "1 data symbol that no one placed is not drawn (d).",
        "2 data symbols that no one placed are not drawn (d).",
    ),
    (
        xpdl_class::LINE_NOT_PLACED,
        &["a"],
        "1 line to a data symbol that no one placed is not drawn (a).",
        "2 lines to data symbols that no one placed are not drawn (a).",
    ),
    (
        xpdl_class::TOOLS_LEFT_OUT,
        &["Other"],
        "The file holds places for 1 other program, which are left out (Other).",
        "The file holds places for 2 other programs, which are left out (Other).",
    ),
    (
        xpdl_class::TASK_KIND_UNSUPPORTED,
        &["t"],
        "1 step that calls an application is drawn as a plain task (t).",
        "2 steps that call an application are drawn as plain tasks (t).",
    ),
    (
        xpdl_class::SPLIT_NOT_SHOWN,
        &["g"],
        "1 step chooses between the lines that leave it, or waits for all that enter, and the drawing does not show it (g).",
        "2 steps choose between the lines that leave them, or wait for all that enter, and the drawing does not show it (g).",
    ),
    (
        xpdl_class::FLOW_KIND_PLAIN,
        &["f"],
        "1 line for exceptions is drawn as a plain one (f).",
        "2 lines for exceptions are drawn as plain ones (f).",
    ),
    (
        xpdl_class::EXTENDED_LEFT_OUT,
        &["Cost", "Owner"],
        "1 extended attribute is left out (Cost, Owner).",
        "2 extended attributes are left out (Cost, Owner).",
    ),
];

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

/// The one sentence of one note.
fn said(class: &str, count: u64, cases: &[&str]) -> String {
    let imported = Imported { name: "a.xpdl".to_owned(), notes: vec![note(class, count, cases)], routed: 0, left_unrouted: 0 };
    let mut sentences = what_changed(&imported);
    assert_eq!(sentences.len(), 1, "{class}: {sentences:?}");
    sentences.remove(0)
}

fn package(body: &str) -> String {
    format!(r#"<Package xmlns="{SPACE}" Id="k" Name="K">{body}</Package>"#)
}

/// A package of one process `p` whose steps are `steps`, after the package's own parts `parts`.
fn process(parts: &str, steps: &str) -> String {
    package(&format!(r#"{parts}<WorkflowProcesses><WorkflowProcess Id="p"><Activities>{steps}</Activities></WorkflowProcess></WorkflowProcesses>"#))
}

fn opened(dir: &Dir, name: &str, text: &str) -> (Session, Value) {
    let path = dir.path(name);
    std::fs::write(&path, text).unwrap();
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    (s, answer)
}

fn imported(answer: &Value) -> Imported {
    Imported::from_json(&answer["imported"]).unwrap_or_else(|| panic!("no notes: {answer}"))
}

fn noted(answer: &Value) -> Vec<(String, u64, Vec<String>)> {
    imported(answer).notes.into_iter().map(|note| (note.class, note.count, note.cases)).collect()
}

fn class(class: &str, count: u64, cases: &[&str]) -> (String, u64, Vec<String>) {
    (class.to_owned(), count, cases.iter().map(|case| (*case).to_owned()).collect())
}

#[test]
fn every_class_has_the_sentence_of_the_table_for_one_and_for_more() {
    for (class, cases, one, two) in SENTENCES {
        assert_eq!(said(class, 1, cases), one, "{class}");
        assert_eq!(said(class, 2, cases), two, "{class}");
    }
}

#[test]
fn the_classes_that_read_their_cases_say_them_in_words() {
    let version = |case| said(xpdl_class::VERSION_READ, 1, &[case]);
    assert_eq!(version("2.1"), "The file was read as XPDL 2.1.");
    assert_eq!(version("2.1, header 1.0"), "The file was read as XPDL 2.1, though its header says 1.0.");
    let units = |case| said(xpdl_class::UNITS_USED, 1, &[case]);
    assert_eq!(units("72: file"), "Places were read with 72 units to an inch, as the file says.");
    assert_eq!(units("96: not given"), "Places were read with 96 units to an inch, the usual number.");
    assert_eq!(units("96: not usable"), "Places were read with 96 units to an inch, since the file's own number could not be used.");
    assert_eq!(
        said(xpdl_class::PLACES_READ, 2, &["steps by their middle", "lanes from their pool"]),
        "Some places in the file are not counted from the corner of the page, and were read as they seem to be meant: steps by their middle, lanes from their pool."
    );
    assert_eq!(said(xpdl_class::NOTHING_TO_DRAW, 1, &[]), "The file holds no process, so the page is empty.");
    assert_eq!(
        said(xpdl_class::DETAILS_LEFT_OUT, 2, &["performers", "icons"]),
        "The file also holds what a drawing has no place for: performers, icons."
    );
}

#[test]
fn every_class_has_a_sentence_in_the_singular_and_the_plural() {
    for class in xpdl_class::ALL {
        for count in [1, 2] {
            let said = said(class, count, &["a", "b"]);
            assert!(said.ends_with('.') && !said.ends_with(".."), "{said}");
            assert!(!said.contains("xpdl_") && !said.contains('{') && !said.contains("no words for"), "{said}");
        }
    }
}

/// The command line tells the classes and their counts without the cases.
#[test]
fn every_sentence_is_whole_without_its_cases() {
    for class in xpdl_class::ALL {
        for count in [1, 2] {
            let said = said(class, count, &[]);
            assert!(said.ends_with('.') && !said.contains(" .") && !said.contains(":.") && !said.contains("()"), "{said}");
            assert!(!said.contains("no words for"), "{said}");
        }
    }
}

#[test]
fn the_card_names_all_fourteen_kinds_of_detail() {
    let parts = r#"<Applications><Application Id="a"><FormalParameters><FormalParameter Id="z"/></FormalParameters></Application></Applications><TypeDeclarations><TypeDeclaration Id="y"/></TypeDeclarations><PartnerLinkTypes><PartnerLinkType Id="w"/></PartnerLinkTypes><Participants><Participant Id="r"/></Participants><DataFields><DataField Id="d"/></DataFields>"#;
    let step = r##"<Activity Id="t" IsATransaction="1"><Implementation><Task/></Implementation><Performer>r</Performer><Limit>3</Limit><Icon>i.png</Icon><SimulationInformation><Cost>1</Cost></SimulationInformation><Assignments><Assignment><Target>x</Target></Assignment></Assignments><InputSets><InputSet><Input ArtifactId="n"/></InputSet></InputSets><NodeGraphicsInfos><NodeGraphicsInfo FillColor="#fff"/></NodeGraphicsInfos><FormalParameters><FormalParameter Id="q"/></FormalParameters></Activity>"##;
    let dir = Dir::new();
    let (_, answer) = opened(&dir, "t.xpdl", &process(parts, step));
    let notes = noted(&answer);
    assert!(notes.contains(&class(xpdl_class::DETAILS_LEFT_OUT, 14, &DETAILS)), "{notes:?}");
    let all = DETAILS.join(", ");
    let sentence = format!("The file also holds what a drawing has no place for: {all}.");
    assert!(words(&imported(&answer)).contains(&sentence), "{:?}", words(&imported(&answer)));
    let warnings = answer["file"]["warnings"].as_array().unwrap();
    assert!(warnings.contains(&json!(sentence)), "{warnings:?}");
}

/// The card's first sentence says that no save writes the file, whatever the package is called.
#[test]
fn the_card_says_the_file_stays_as_it_is() {
    let dir = Dir::new();
    let text = process("", r#"<Activity Id="t"/>"#);
    for name in ["Order.XPDL", "order.xml"] {
        let (_, answer) = opened(&dir, name, &text);
        let first = format!("{name} was opened as a new drawing. Save asks for a new file, and {name} stays as it is.");
        assert_eq!(words(&imported(&answer)).first(), Some(&first), "{name}");
    }
}

/// Another file that a package names is counted, and no word of the answer says where it is, since an address may hold a password.
#[test]
fn the_address_of_another_file_that_a_package_names_is_in_no_answer() {
    let dir = Dir::new();
    let text = process(
        r#"<ExternalPackages><ExternalPackage href="https://ana:s3cret@example.invalid/other.xpdl?key=t0ken"/></ExternalPackages>"#,
        r#"<Activity Id="t"><Implementation><Task/></Implementation></Activity>"#,
    );
    let (_, answer) = opened(&dir, "named.xpdl", &text);
    assert!(noted(&answer).contains(&class("bpmn_import_ignored", 1, &[])), "{answer}");
    let told = answer.to_string();
    for part in ["s3cret", "t0ken", "example.invalid", "other.xpdl"] {
        assert!(!told.contains(part), "{part} is told: {told}");
    }
    let said = what_changed(&imported(&answer));
    assert!(said.contains(&"1 other file that the model names is not opened.".to_owned()), "{said:?}");
}

#[test]
fn what_a_drawing_has_no_place_for_is_counted_by_kind_and_nothing_named_is_opened() {
    let dir = Dir::new();
    let v29 = process(
        r#"<DataFields><DataField Id="d"/><DataField Id="e"/></DataFields><Participants/>"#,
        r#"<Activity Id="t" x:tone="a" xmlns:x="urn:vendor"><Implementation><Task/></Implementation><Performer>r</Performer><ExtendedAttributes><ExtendedAttribute Name="Cost" Value="1"/><ExtendedAttribute Name="Owner" Value="me"/></ExtendedAttributes></Activity>"#,
    );
    let (s, answer) = opened(&dir, "v29.xpdl", &v29);
    assert_eq!(
        noted(&answer),
        [
            class("bpmn_layout_made", 1, &["no places"]),
            class("bpmn_extension_ignored", 1, &["urn:vendor"]),
            class(xpdl_class::VERSION_READ, 1, &["2.2"]),
            class(xpdl_class::DETAILS_LEFT_OUT, 2, &["performers", "data fields"]),
            class(xpdl_class::EXTENDED_LEFT_OUT, 2, &["Cost", "Owner"]),
        ]
    );
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 1);

    let v30 = process(
        r#"<ExternalPackages><ExternalPackage href="http://example.invalid/o.xpdl"/></ExternalPackages>"#,
        r#"<Activity Id="t"><Documentation>/etc/hostname</Documentation><Implementation><Task/></Implementation></Activity>"#,
    );
    let (s, answer) = opened(&dir, "v30.xpdl", &v30);
    assert!(noted(&answer).contains(&class("bpmn_import_ignored", 1, &[])), "{answer}");
    let shape = s.document().unwrap().page(1).unwrap().shapes.get(0).unwrap();
    let address = CellAddr::in_row("Property", None, RowKey::name("BpmnDocumentation"), "Value");
    let Lookup::Found(cell) = shape.sheet.lookup(&address) else { panic!("missing BpmnDocumentation") };
    assert_eq!(cell.value.as_ref().unwrap().text(), "/etc/hostname");

    let v33 = package(r#"<PackageHeader/><Participants><Participant Id="a"/><Participant Id="b"/></Participants>"#);
    let (s, answer) = opened(&dir, "v33.xpdl", &v33);
    assert_eq!(
        noted(&answer),
        [
            class(xpdl_class::VERSION_READ, 1, &["2.2"]),
            class(xpdl_class::DETAILS_LEFT_OUT, 1, &["participants"]),
            class(xpdl_class::NOTHING_TO_DRAW, 1, &[]),
        ]
    );
    let doc = s.document().unwrap();
    assert_eq!((doc.pages.len(), doc.page(1).unwrap().shapes.len()), (1, 0));
}

/// Text of the file and the name of the file are escaped and cut in every sentence, and in every refusal.
#[test]
fn hostile_text_is_escaped_and_cut_in_every_sentence() {
    let long = "x".repeat(5_000);
    let header = format!("<PackageHeader><XPDLVersion>1.0&#10;&#13;{long}</XPDLVersion></PackageHeader>");
    let step = format!(
        r#"<Activity Id="t&#10;{long}"><Implementation><Task/></Implementation><ExtendedAttributes><ExtendedAttribute Name="a&#10;&#8238;{long}"/><ExtendedAttribute Name="b&#9;{long}"/></ExtendedAttributes></Activity>"#
    );
    let dir = Dir::new();
    let text = format!(
        r#"<Package xmlns="{SPACE}" xmlns:o="urn:&#10;{long}" o:mark="1" Id="k" Name="K">{header}<WorkflowProcesses><WorkflowProcess Id="p"><Activities>{step}</Activities></WorkflowProcess></WorkflowProcesses></Package>"#
    );
    let (_, answer) = opened(&dir, "hostile\n\u{1}.xpdl", &text);
    let sentences = words(&imported(&answer));
    for said in &sentences {
        assert!(!said.chars().any(|c| c.is_control() || c == '\u{202e}'), "{said:?}");
        assert!(said.chars().count() < 1_000, "{said}");
    }
    assert!(sentences.iter().any(|said| said.contains("though its header says 1.0")), "{sentences:?}");

    let bad = dir.path("hostile\n\u{1}.xpdl");
    let namespace = format!("http://www.wfmc.org/&#10;{long}");
    for text in [format!(r#"<Package xmlns="{namespace}"/>"#), "<a/>".to_owned()] {
        std::fs::write(&bad, text).unwrap();
        let mut s = Session::isolated();
        let Err(EngineError::CannotOpen { msg, .. }) = s.execute("file.open", &json!({ "path": bad })) else { panic!("opened") };
        assert!(!msg.chars().any(char::is_control) && msg.chars().count() < 600, "{msg:?}");
        assert!(msg.contains("XPDL"), "{msg}");
    }
}
