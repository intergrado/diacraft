use super::*;

/// The most that the model holds for a further shape of a figure and a size it has already.
const FURTHER_BYTES: u64 = 20_480;

fn process(body: &str) -> String {
    format!(r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">{body}</process></definitions>"#)
}

/// The extension of an element with DiaCraft's own Shape Data `rows`.
fn extension(rows: &str) -> String {
    format!(r#"<extensionElements><y:shapeData xmlns:y="urn:app.diacraft:extension">{rows}</y:shapeData></extensionElements>"#)
}

/// The flow with the number `at`, from the task `a` to itself, whose condition is `text`.
fn conditional(at: usize, text: &str) -> String {
    format!(r#"<sequenceFlow id="f{at}" sourceRef="a" targetRef="a"><conditionExpression>{text}</conditionExpression></sequenceFlow>"#)
}

fn drawn(text: &str) -> (Document, Imported) {
    read(text.as_bytes(), "models/Plan one.BPMN", 1 << 30).unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn a_model_is_told_by_the_end_of_its_name() {
    for yes in ["a.bpmn", "/x/y.BPMN", "C:\\a.b.Bpmn"] {
        assert!(is_named(yes) && is_ours(yes, b"<a/>") && !is_ours(yes, b"PK\x03\x04"), "{yes}");
        assert_eq!(crate::import::file_limit(yes, b""), Some(diacraft_bpmn::MAX_FILE_BYTES as u64));
    }
    for no in ["bpmn", ".bpmn", "a.bpmnx", "a.bpmn.xml", "", "a.drawio"] {
        assert!(!is_named(no), "{no}");
    }
}

#[test]
fn the_drawing_is_called_after_its_file_and_the_card_names_it() {
    let (doc, imported) = drawn(&process(r#"<task id="a"/>"#));
    assert_eq!((doc.title.as_ref(), imported.name.as_str()), ("Plan one", "Plan one.BPMN"));
}

#[test]
fn a_model_that_draws_nothing_is_the_drawing_a_person_starts_with() {
    let (doc, imported) = drawn(&process(""));
    assert_eq!((doc.pages.len(), doc.pages.get(0).unwrap().shapes.len()), (1, 0));
    assert!(imported.notes.iter().all(|note| note.class != class::LAYOUT_REFUSED), "{imported:?}");
}

#[test]
fn a_file_with_another_name_is_left_to_the_next_reader() {
    let text = process(r#"<task id="a"/>"#);
    assert!(read_unattended(text.as_bytes(), "a.xml").unwrap().is_none());
    assert!(read_unattended(b"PK\x03\x04", "a.bpmn").unwrap().is_none());
    assert!(read_unattended(text.as_bytes(), "a.bpmn").unwrap().is_some());
}

#[test]
fn a_refusal_says_the_file_and_the_trouble_in_the_words_for_it() {
    let refused = |text: &str| read_unattended(text.as_bytes(), "in/a.bpmn").unwrap_err();
    assert!(refused("<a>\n<b></a>").starts_with("a.bpmn is not a BPMN file DiaCraft can read: line 2: "), "{}", refused("<a>\n<b></a>"));
    assert_eq!(
        refused("<!DOCTYPE d><a/>"),
        "a.bpmn holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened."
    );
    assert_eq!(refused("<a/>"), "a.bpmn is not a BPMN 2.0 model: its root is not a BPMN definitions element.");
    let many = refused(&process(&"<task/>".repeat(diacraft_bpmn::MAX_NODES + 1)));
    assert!(many.starts_with("a.bpmn is a BPMN model DiaCraft cannot read: ") && many.contains("5000"), "{many}");
}

#[test]
fn a_model_the_memory_left_cannot_hold_is_refused_in_words() {
    let text = process(&r#"<task id="a"/>"#.repeat(500));
    let refusal = read(text.as_bytes(), "a.bpmn", 4 << 20).unwrap_err();
    assert!(matches!(refusal.why, Why::File(ErrorKind::OutOfMemory, _)), "{refusal:?}");
    assert!(refusal.said(&HeldMemory::default(), 0).starts_with("a.bpmn is a BPMN model DiaCraft cannot read: "));
    let beside = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert!(refusal.said(&beside, 0).contains("not enough memory beside what is open (bpmn_out_of_memory)"));
    assert!(matches!(refusal.problem(&beside), OpenProblem::OutOfMemory) && matches!(refusal.problem(&HeldMemory::default()), OpenProblem::TooBig));
}

/// One element is drawn on every page that shows it, each time with all its rows, and the file has them once.
#[test]
fn rows_that_the_memory_left_cannot_hold_are_refused_before_one_is_made() {
    let rows: String = (0..512).map(|at| format!(r#"<y:row name="R{at}"/>"#)).collect();
    let plane = r#"<d:BPMNDiagram xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI"><d:BPMNPlane><d:BPMNShape bpmnElement="a"/></d:BPMNPlane></d:BPMNDiagram>"#;
    let file =
        |body: &str| process(&format!(r#"<task id="a">{body}</task>"#)).replace("</definitions>", &format!("{}</definitions>", plane.repeat(40)));
    let opened = |text: &str| read(text.as_bytes(), "a.bpmn", 64 << 20);
    assert_eq!(opened(&file("")).unwrap().0.pages.len(), 40);
    let refusal = opened(&file(&extension(&rows))).unwrap_err();
    assert!(matches!(refusal.why, Why::File(ErrorKind::OutOfMemory, _)), "{refusal:?}");
}

/// What is charged for a drawing before it is made is at least what the model is counted to hold, for the shapes, the pools, the connectors, their texts and their paths.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test drawing's charged and held byte counts are small, exact in f64")]
fn the_charge_is_at_least_what_the_drawing_holds() {
    let repeat = |count: usize, one: &dyn Fn(usize) -> String| (0..count).map(one).collect::<String>();
    let word = "word ".repeat(400);
    let lanes = |count: usize| {
        let lanes = repeat(count, &|at| format!(r#"<lane id="l{at}" name="{word}"><flowNodeRef>t{at}</flowNodeRef></lane>"#));
        format!("<laneSet>{lanes}</laneSet>{}", repeat(count, &|at| format!(r#"<task id="t{at}"/>"#)))
    };
    let cases = [
        ("tasks", repeat(200, &|at| format!(r#"<userTask id="t{at}" name="Check {at}"/>"#))),
        (
            "marks",
            ["task", "manualTask", "userTask", "serviceTask", "sendTask", "receiveTask", "businessRuleTask"]
                .iter()
                .enumerate()
                .flat_map(|(kind, tag)| {
                    ["", "<standardLoopCharacteristics/>", "<multiInstanceLoopCharacteristics/>"]
                        .iter()
                        .enumerate()
                        .map(move |(of, body)| format!(r#"<{tag} id="t{kind}{of}" isForCompensation="{}">{body}</{tag}>"#, (kind + of) % 2 == 0))
                })
                .collect(),
        ),
        ("gateways", repeat(200, &|at| format!(r#"<complexGateway id="t{at}" name="Check {at}"/>"#))),
        ("events", repeat(200, &|at| format!(r#"<startEvent id="t{at}" name="Check {at}"><timerEventDefinition/></startEvent>"#))),
        ("data", repeat(200, &|at| format!(r#"<dataObjectReference id="t{at}" name="Check {at}"/>"#))),
        (
            "texts",
            repeat(50, &|at| {
                format!(r#"<scriptTask id="t{at}" name="{word}"><documentation>{word}</documentation><script>{word}</script></scriptTask>"#)
            }),
        ),
        (
            "flows",
            format!(
                r#"<task id="a"/><task id="b"/>{}"#,
                repeat(200, &|at| format!(r#"<sequenceFlow id="f{at}" name="{at}" sourceRef="a" targetRef="b"/>"#))
            ),
        ),
        ("sub-processes", repeat(200, &|at| format!(r#"<transaction id="t{at}" name="Check {at}"/>"#))),
        ("calls", repeat(200, &|at| format!(r#"<callActivity id="t{at}" name="Check {at}" calledElement="p"/>"#))),
        ("stores", repeat(200, &|at| format!(r#"<dataStoreReference id="t{at}" name="Check {at}"/>"#))),
        ("notes", repeat(200, &|at| format!(r#"<textAnnotation id="t{at}"><text>Check {at}</text></textAnnotation>"#))),
        ("lanes", lanes(100)),
        ("one lane", lanes(1)),
        ("rows", format!(r#"<task id="a">{}</task>"#, extension(&repeat(400, &|at| format!(r#"<y:row name="R{at}"/>"#))))),
        (
            "rows of every cell",
            repeat(20, &|at| {
                let row = |at: usize| {
                    format!(
                        r#"<y:row name="R{at}" label="{word}" type="variable_list" value="{word}" format="a;{word}" prompt="{word}" sort="{at}" hidden="true" ask="true" language="en-US"/>"#
                    )
                };
                format!(r#"<task id="t{at}">{}</task>"#, extension(&repeat(20, &row)))
            }),
        ),
        ("conditions", format!(r#"<task id="a"/>{}"#, repeat(50, &|at| conditional(at, &word)))),
    ];
    let mut short = Vec::new();
    for (kind, body) in cases {
        let (charged, held) = charged_and_held(&process(&body));
        println!("{kind}: charged {charged}, held {held} ({:.2})", held as f64 / charged as f64);
        if charged < held {
            short.push(kind);
        }
    }
    assert!(short.is_empty(), "more is held than was charged for {short:?}");
}

/// What is charged for the one page of the file `text` before it is made, and what the model holds for it.
fn charged_and_held(text: &str) -> (u64, u64) {
    let Drawing { mut pages, mut notes, simulation: said, .. } = diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap();
    let mut incoming = simulation::Incoming::of(said, &[]);
    let mut meter = Meter { left: u64::MAX };
    let mut doc = Document::new_blank();
    let empty = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX);
    let mut found = settings::Found::default();
    build(&mut doc, 1, &mut pages[0], &mut meter, (&mut notes, &mut found, &mut incoming)).unwrap();
    scopes::join_flows(&mut doc, 1, &mut notes);
    assert!(notes.get(class::NOT_CARRIED).is_none(), "every tie is made: {notes:?}");
    diacraft_doc::formula_glue::derive_document(&mut doc);
    (u64::MAX - meter.left, diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX) - empty)
}

/// The envelopes and the lines of data are charged too, which only a file with a diagram has: 200 message flows with an envelope each, and 200 lines from one data object to one flow.
#[test]
fn the_charge_is_at_least_what_stands_on_the_flows() {
    let repeat = |one: &dyn Fn(usize) -> String| (0..200).map(one).collect::<String>();
    let word = "word ".repeat(100);
    let shape = |of: &str| format!(r#"<d:BPMNShape id="S{of}" bpmnElement="{of}"><c:Bounds x="0" y="0" width="90" height="50"/></d:BPMNShape>"#);
    let path = r#"<i:waypoint x="0" y="0"/><i:waypoint x="50" y="0"/><i:waypoint x="50" y="90"/>"#;
    let file = |model: &str, plane: &str| {
        format!(
            r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC"
            xmlns:i="http://www.omg.org/spec/DD/20100524/DI">{model}<d:BPMNDiagram><d:BPMNPlane>{plane}</d:BPMNPlane></d:BPMNDiagram></definitions>"#
        )
    };
    let tasks =
        r#"<process id="p"><task id="a"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/><dataObjectReference id="D"/></process>"#;
    let shapes = ["a", "b", "D"].map(shape).concat();
    let messages = repeat(&|at| format!(r#"<message id="M{at}" name="{word}"><documentation>{word}</documentation></message>"#));
    let flows = repeat(&|at| format!(r#"<messageFlow id="m{at}" sourceRef="a" targetRef="b" messageRef="M{at}"/>"#));
    let edges = repeat(&|at| format!(r#"<d:BPMNEdge bpmnElement="m{at}" messageVisibleKind="initiating">{path}</d:BPMNEdge>"#));
    let envelopes = file(&format!("{messages}<collaboration>{flows}</collaboration>{tasks}"), &format!("{shapes}{edges}"));
    let lines = repeat(&|at| format!(r#"<d:BPMNEdge id="x{at}" sourceElement="SD" targetElement="Ef">{path}</d:BPMNEdge>"#));
    let on_flow = file(tasks, &format!(r#"{shapes}<d:BPMNEdge id="Ef" bpmnElement="f">{path}</d:BPMNEdge>{lines}"#));
    // 200 flows in the innermost of eight sub-processes, each of which has a tie with each flow.
    let open = |at: usize| shape(&format!("s{at}")).replace(" bpmnElement", r#" isExpanded="true" bpmnElement"#);
    let within = repeat(&|at| format!(r#"<sequenceFlow id="f{at}" sourceRef="a" targetRef="b"/>"#));
    let around: String = (0..8).map(|at| format!(r#"<subProcess id="s{at}">"#)).collect();
    let model = format!(r#"<process id="p">{around}<task id="a"/><task id="b"/>{within}{}</process>"#, "</subProcess>".repeat(8));
    let edges = repeat(&|at| format!(r#"<d:BPMNEdge bpmnElement="f{at}">{path}</d:BPMNEdge>"#));
    let nested = file(&model, &format!("{}{}{edges}", (0..8).map(open).collect::<String>(), ["a", "b"].map(shape).concat()));
    for (kind, text) in [("envelopes", envelopes), ("lines", on_flow), ("sub-processes in one another", nested)] {
        let (charged, held) = charged_and_held(&text);
        println!("{kind}: charged {charged}, held {held}");
        assert!(charged >= held, "{kind}: {charged} is charged for {held}");
    }
}

/// A figure is a dozen shapes with the paths of all its marks, hidden ones too, which each of its shapes has the same: a further shape holds what is its own and no copy of them.
#[test]
fn a_further_shape_of_a_figure_holds_no_copy_of_the_paths_of_the_first() {
    let held = |tag: &str, count: usize| {
        let body: String = (0..count).map(|at| format!(r#"<{tag} id="t{at}" name="Check {at}"/>"#)).collect();
        diacraft_sheetxml::model::held_bytes_of([&drawn(&process(&body)).0], u64::MAX)
    };
    for tag in ["task", "userTask", "startEvent", "exclusiveGateway", "subProcess"] {
        let further = (held(tag, 101) - held(tag, 1)) / 100;
        println!("{tag}: {further} bytes for each further shape");
        assert!(further <= FURTHER_BYTES, "{tag}: {further} bytes for each further shape");
    }
}

#[test]
fn a_file_that_is_no_model_is_refused_and_a_broken_one_is_damaged() {
    let kind = |text: &str| read(text.as_bytes(), "a.bpmn", 1 << 30).unwrap_err().refusal(&HeldMemory::default());
    assert_eq!(kind("<drawing/>"), Some(crate::error::ImportRefusal::Refused));
    assert_eq!(kind("<definitions"), Some(crate::error::ImportRefusal::Damaged));
}

/// The settings of the document are charged in both passes of the memory budget, so a drawing whose shape needs the rest of its room is refused.
#[test]
fn settings_of_the_document_are_charged_when_its_drawing_is_made() {
    let big = "x".repeat(20_000);
    let text = format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:acme="urn:example:acme" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" acme:big="{big}"><process id="p1"><subProcess id="sp"/></process><d:BPMNDiagram id="D1"><d:BPMNPlane id="Pl1" bpmnElement="p1"><d:BPMNShape id="S1" bpmnElement="sp"/></d:BPMNPlane></d:BPMNDiagram></definitions>"#
    );
    let Drawing { mut pages, mut notes, simulation: said, .. } =
        diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"));
    let mut incoming = simulation::Incoming::of(said, &[]);
    let mut meter = Meter { left: u64::MAX };
    let mut doc = Document::new_blank();
    let mut found = settings::Found::default();
    build(&mut doc, 1, &mut pages[0], &mut meter, (&mut notes, &mut found, &mut incoming)).unwrap_or_else(|error| panic!("{error:?}"));
    let second = u64::MAX - meter.left;
    let made = diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"));
    let result = drawing(made, "a.bpmn", second.saturating_add(1));
    assert!(matches!(result, Err(Unmade::NoMemory)), "the drawing should be refused for memory");
}
