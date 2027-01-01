//! A collapsed sub-process and a call activity lead to the page that shows what they hold or call (vector on the file).

use super::*;

/// The `BpmnId` of the shape `id` on the page `page`.
fn bpmn_id(o: &Opened, page: u32, id: u32) -> String {
    let at = o.doc().find_shape(Owner::Page(page), id).unwrap();
    let addr = CellAddr::in_row("Property", None, RowKey::name("BpmnId"), "Value");
    let found = Resolver::new(o.doc()).resolve(&SheetRef::Shape(at), &addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()));
    found.map(|value| value.text().to_owned()).unwrap_or_default()
}

/// Every link of the drawing: the name of the page it is on, the element of its shape and the page it names.
pub(super) fn links(o: &mut Opened) -> Vec<(String, String, String)> {
    let pages: Vec<(u32, String, Vec<u32>)> =
        o.doc().pages.iter().map(|page| (page.id, page.name.to_string(), page.shapes.iter().map(|shape| shape.id).collect())).collect();
    let mut found = Vec::new();
    for (page, name, shapes) in pages {
        for id in shapes {
            let listed = run(&mut o.s, "hyperlink.list", json!({"id": id, "page": page}));
            for link in listed["links"].as_array().unwrap() {
                assert_eq!((link["kind"].as_str(), link["address"].as_str()), (Some("page"), Some("")), "{link}");
                found.push((name.clone(), bpmn_id(o, page, id), link["sub_address"].as_str().unwrap().to_owned()));
            }
        }
    }
    found
}

pub(super) fn led(page: &str, element: &str, to: &str) -> (String, String, String) {
    (page.to_owned(), element.to_owned(), to.to_owned())
}

/// A collapsed sub-process shape.
fn closed(of: &str, x: f64) -> String {
    shape_with(of, [x, 8.0, 100.0, 80.0], r#"isExpanded="false""#)
}

/// A diagram called `name` whose plane names `of`.
fn named(of: &str, name: &str, body: &str) -> String {
    diagram_of(of, &format!(r#"name="{name}""#), body)
}

/// The process `p`: a start event `s`, a sub-process `sp` holding the task `x`, and an end event `e`.
fn v19_process() -> String {
    let body = r#"<bpmn:startEvent id="s"/><bpmn:subProcess id="sp"><bpmn:task id="x"/></bpmn:subProcess><bpmn:endEvent id="e"/>
        <bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="sp"/><bpmn:sequenceFlow id="f2" sourceRef="sp" targetRef="e"/>"#;
    format!(r#"<bpmn:process id="p">{body}</bpmn:process>"#)
}

fn v19_main() -> String {
    let body = [
        shape("s", [0.0, 30.0, 36.0, 36.0]),
        closed("sp", 100.0),
        shape("e", [260.0, 30.0, 36.0, 36.0]),
        edge("f1", &[(36.0, 48.0), (100.0, 48.0)]),
        edge("f2", &[(200.0, 48.0), (260.0, 48.0)]),
    ];
    named("p", "Main", &body.concat())
}

fn task_at(of: &str) -> String {
    shape(of, [0.0, 0.0, 100.0, 80.0])
}

/// The shape for `sp` on page `Main` leads to page `Detail`, in the file as it opens and with nothing to undo and nothing told of it.
#[test]
fn v27_the_sub_process_of_bpmnxml_v19_leads_to_the_page_of_its_plane() {
    let text = defs(&format!("{}{}{}", v19_process(), v19_main(), named("sp", "Detail", &task_at("x"))));
    let mut o = open(&text);
    assert_eq!(links(&mut o), [led("Main", "sp", "Detail")]);
    let second = o.doc().pages.get(1).unwrap().id;
    let answer = run(&mut o.s, "process.subprocesses", json!({"page": 1}));
    let listed: Vec<_> = answer["shapes"].as_array().unwrap().iter().map(|entry| (entry["state"].as_str(), entry["target"].as_u64())).collect();
    assert_eq!(listed, [(Some("page"), Some(u64::from(second)))], "{answer}");
    assert_eq!(o.noted("bpmn_not_depicted").0, 0);
    assert_eq!(o.noted("bpmn_not_carried").0, 0);
    assert_eq!(o.s.history().unwrap().undo_len(), 0, "a drawing just opened has nothing to undo");
    o.doc().validate().unwrap();
}

/// A link is added to a sub-process with no page's plane, a plane no page shows the sub-process of, or one that is drawn open: none.
#[test]
fn a_sub_process_that_no_page_shows_closed_gets_no_link() {
    let other = named("p", "Main", &shape("s", [0.0, 30.0, 36.0, 36.0]));
    let detail = named("sp", "Detail", &task_at("x"));
    let mut o = open(&defs(&format!("{}{other}{detail}", v19_process())));
    assert_eq!((o.doc().pages.len(), links(&mut o)), (2, Vec::new()), "the plane names a sub-process no page shows");
    let drawn_open = v19_main().replace(r#"isExpanded="false""#, r#"isExpanded="true""#);
    let mut o = open(&defs(&format!("{}{drawn_open}{detail}", v19_process())));
    assert_eq!(links(&mut o), Vec::new(), "a sub-process drawn open has its content in it");
    let mut o = open(&defs(&format!("{}{}", v19_process(), v19_main())));
    assert_eq!(links(&mut o), Vec::new(), "no diagram names it");
}

/// When several diagrams name one sub-process, the first in the file is taken.
#[test]
fn the_first_diagram_that_names_a_sub_process_is_the_one_it_leads_to() {
    let (first, second) = (named("sp", "First", &task_at("x")), named("sp", "Second", &task_at("x")));
    let mut o = open(&defs(&format!("{}{}{first}{second}", v19_process(), v19_main())));
    assert_eq!(links(&mut o), [led("Main", "sp", "First")]);
}

/// A call activity whose `calledElement` is a process another page shows leads to that page; one whose process no other page shows has no link.
#[test]
fn a_call_activity_leads_to_the_page_that_shows_the_process_it_calls() {
    let processes = r#"<bpmn:process id="p"><bpmn:callActivity id="c" name="Ship" calledElement="q"/></bpmn:process>
        <bpmn:process id="q"><bpmn:task id="x"/><bpmn:callActivity id="again" calledElement="q"/></bpmn:process>
        <bpmn:process id="r"><bpmn:task id="y"/></bpmn:process>"#;
    let main = named("p", "Main", &closed("c", 100.0));
    let called = named("q", "Called", &[task_at("x"), closed("again", 200.0)].concat());
    let mut o = open(&defs(&format!("{processes}{main}{called}")));
    assert_eq!(links(&mut o), [led("Main", "c", "Called")], "a call of its own page's process has none");
    let other = named("r", "Other", &task_at("y"));
    let mut o = open(&defs(&format!("{processes}{main}{other}")));
    assert_eq!(links(&mut o), Vec::new(), "no page shows the process");
}

/// A participant shows its process, so a call activity leads to a page that shows only its pool.
#[test]
fn a_call_activity_leads_to_the_page_of_the_participant_of_the_process_it_calls() {
    let body = r#"<bpmn:collaboration id="co"><bpmn:participant id="pool" processRef="q"/></bpmn:collaboration>
        <bpmn:process id="p"><bpmn:callActivity id="c" calledElement="q"/></bpmn:process><bpmn:process id="q"/>"#;
    let main = named("p", "Main", &closed("c", 100.0));
    let pool = named("co", "Pool", &shape_with("pool", [0.0, 0.0, 400.0, 200.0], r#"isHorizontal="true""#));
    let mut o = open(&defs(&format!("{body}{main}{pool}")));
    assert_eq!(links(&mut o), [led("Main", "c", "Pool")]);
}

/// Two diagrams that name each other's sub-process are two pages with a link each way, and the reader ends.
#[test]
fn two_sub_processes_shown_on_each_others_page_link_both_ways() {
    let body = r#"<bpmn:process id="p"><bpmn:subProcess id="a"><bpmn:task id="x"/></bpmn:subProcess>
        <bpmn:subProcess id="b"><bpmn:task id="y"/></bpmn:subProcess></bpmn:process>"#;
    let one = named("a", "One", &[closed("b", 200.0), task_at("x")].concat());
    let two = named("b", "Two", &[closed("a", 200.0), task_at("y")].concat());
    let mut o = open(&defs(&format!("{body}{one}{two}")));
    assert_eq!(links(&mut o), [led("One", "b", "Two"), led("Two", "a", "One")]);
    assert_eq!(o.doc().pages.len(), 2);
    o.doc().validate().unwrap();
}
