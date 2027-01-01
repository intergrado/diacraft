//! What the data that lines join to a step goes into and comes out of: the input, the output or the property that the opened file named, and a made one for any other.

use super::super::model::{DataFlow, Text};
use super::*;

/// The steps `T` and `U`, the data `D` and `E`, and the line `A1`.
const CHECK: u32 = 1;
const SEND: u32 = 2;
const ORDER: u32 = 10;
const BILL: u32 = 11;
const LINE: u32 = 20;
const NEW: u32 = 21;

/// What `T` has for its data.
const PORTS: &str = r#"<bpmn:ioSpecification id="Io"><bpmn:dataInput id="In1" name="order"/><bpmn:dataInput id="In2" name="limit"/><bpmn:dataOutput id="Out1" name="ok"/><bpmn:inputSet><bpmn:dataInputRefs>In1</bpmn:dataInputRefs><bpmn:dataInputRefs>In2</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet><bpmn:dataOutputRefs>Out1</bpmn:dataOutputRefs></bpmn:outputSet></bpmn:ioSpecification>"#;

/// The ends of `A1` and what becomes of the order on its way.
const JOINED: &str = "<bpmn:sourceRef>D</bpmn:sourceRef><bpmn:targetRef>In1</bpmn:targetRef>";
const UPPER: &str = "<bpmn:transformation>upper(.)</bpmn:transformation>";

fn detailed(shape: u32, text: &str) -> Node {
    with(task(shape, ""), Of::Element, &format!("<details>{text}</details>"), &[])
}

/// [`text`], where that is the text of a file.
fn named(id: &str) -> Text {
    text(id)
}

/// A line to `data`, with the details `text` when it has any.
fn line(shape: u32, data: u32, text: &str) -> DataFlow {
    let mut flow = make::data_flow(shape, data, false);
    if !text.is_empty() {
        flow.common.settings = held(vec![details(Of::Element, &format!("<details>{text}</details>"))], &[]);
    }
    flow
}

/// A file of `steps` and the two data objects, with the ids that it was opened with.
fn drawing(steps: Vec<Node>) -> File {
    let data = vec![make::object(ORDER, "Order", ""), make::object(BILL, "Bill", "")];
    let mut file = one_process(Scope { nodes: steps, data, ..Scope::default() });
    file.kept = [(CHECK, "T"), (SEND, "U"), (ORDER, "D"), (BILL, "E"), (LINE, "A1")].map(|(shape, id)| (key(shape), text(id))).to_vec();
    file
}

/// `T` with its data, into which the lines `inputs` go, and `U`.
fn checked(inputs: Vec<DataFlow>) -> File {
    drawing(vec![Node { inputs, ..detailed(CHECK, PORTS) }, task(SEND, "")])
}

fn upper() -> DataFlow {
    line(LINE, ORDER, &[JOINED, UPPER].concat())
}

/// A data association as `sources > target`, with what becomes of the data on its way behind it.
fn association(text: &str, id: &str) -> String {
    let root = parse(text.as_bytes()).unwrap();
    let found = by_id(&root, id);
    let said = |name: &str| found.elements().filter(|child| child.is(name)).map(El::text).collect::<Vec<_>>().join(" ");
    let how = ["transformation", "assignment"].map(|name| found.elements().filter(|child| child.is(name)).count());
    format!("{} > {}{}", said("sourceRef"), said("targetRef"), if how == [0, 0] { "" } else { " changed" })
}

/// What the step `id` has for its data: the inputs, the outputs, and the names in each set.
fn ports(text: &str, id: &str) -> Vec<String> {
    let root = parse(text.as_bytes()).unwrap();
    let step = by_id(&root, id);
    let mut found = Vec::new();
    for name in ["bpmn:dataInput", "bpmn:dataOutput"] {
        found.push(all(step, name).iter().filter_map(|el| el.attr("id")).collect::<Vec<_>>().join(" "));
    }
    for name in ["bpmn:inputSet", "bpmn:outputSet"] {
        found.extend(all(step, name).iter().map(|set| set.elements().map(El::text).collect::<Vec<_>>().join(" ")));
    }
    found
}

#[test]
fn a_line_ends_on_the_input_that_the_file_named_and_none_is_made() {
    let (text, told) = kept(&checked(vec![upper()]));
    assert!(text.contains(PORTS), "{text}");
    assert_eq!(association(&text, "A1"), "D > In1 changed");
    assert_eq!(text.matches("bpmn:ioSpecification").count(), 2);
    assert!(!text.contains("_port"));
    // What the drawing says too, that the order goes in, is none of the details.
    assert_eq!(told, Details { written: 3, left_out: Vec::new() });
}

#[test]
fn a_line_that_goes_to_another_step_gets_an_input_there() {
    let moved = |flow: DataFlow| drawing(vec![detailed(CHECK, PORTS), Node { inputs: vec![flow], ..task(SEND, "") }]);
    let (text, told) = kept(&moved(upper()));
    assert_eq!(association(&text, "A1"), "D > A1_port");
    assert_eq!(ports(&text, "U"), ["A1_port", "", "A1_port", ""]);
    assert!(text.contains(PORTS), "the first step still has its own");
    assert_eq!(told, Details { written: 1, left_out: vec![key(LINE)] });
    // Without a word of what becomes of the order there is nothing to tell.
    assert_eq!(kept(&moved(line(LINE, ORDER, JOINED))).1.left_out, []);
}

#[test]
fn a_line_from_other_data_still_ends_where_it_did() {
    let (text, told) = kept(&checked(vec![line(LINE, BILL, &[JOINED, UPPER].concat())]));
    assert_eq!(association(&text, "A1"), "E > In1");
    assert_eq!(told.left_out, [key(LINE)]);
}

#[test]
fn a_new_line_gets_an_input_after_those_that_are_there() {
    let file = checked(vec![upper(), line(NEW, BILL, "")]);
    let (text, told) = kept(&file);
    assert_eq!(ports(&text, "T"), ["In1 In2 flow_1_21_port", "Out1", "In1 In2 flow_1_21_port", "Out1"]);
    assert_eq!([association(&text, "A1"), association(&text, "flow_1_21")], ["D > In1 changed", "E > flow_1_21_port"]);
    assert_eq!(told, Details { written: 3, left_out: Vec::new() });

    // Whoever opens that and saves it has the same file, for the line is known by its id and brings no word of its end.
    let start = text.find("<bpmn:ioSpecification").unwrap();
    let end = text.find("</bpmn:ioSpecification>").unwrap() + "</bpmn:ioSpecification>".len();
    let mut again = drawing(vec![Node { inputs: vec![upper(), line(NEW, BILL, "")], ..detailed(CHECK, &text[start..end]) }, task(SEND, "")]);
    again.kept.push((key(NEW), named("flow_1_21")));
    assert_eq!(kept(&again).0, text);
    // A line that is gone leaves the input.
    again.pages[0].processes[0].content.nodes[0].inputs.pop();
    again.pages[0].diagram.edges.pop();
    assert_eq!(ports(&kept(&again).0, "T"), ["In1 In2 flow_1_21_port", "Out1", "In1 In2 flow_1_21_port", "Out1"]);
}

#[test]
fn of_several_sets_the_first_gets_the_name() {
    let two =
        PORTS.replace("<bpmn:outputSet>", "<bpmn:inputSet id=\"Later\"><bpmn:dataInputRefs>In2</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet>");
    let step = Node { inputs: vec![line(NEW, BILL, "")], outputs: vec![line(LINE, ORDER, "")], ..detailed(CHECK, &two) };
    let (text, told) = kept(&drawing(vec![step]));
    assert_eq!(ports(&text, "T"), ["In1 In2 flow_1_21_port", "Out1 A1_port", "In1 In2 flow_1_21_port", "In2", "Out1 A1_port"]);
    assert_eq!(told.left_out, []);
}

#[test]
fn a_line_that_is_deleted_leaves_the_input() {
    let (text, told) = kept(&checked(Vec::new()));
    assert!(text.contains(PORTS) && !text.contains("bpmn:dataInputAssociation"));
    assert_eq!(told, Details { written: 1, left_out: Vec::new() });
}

#[test]
fn a_copy_of_the_step_and_its_line_has_inputs_of_its_own() {
    let from_limit =
        r#"<bpmn:dataInputAssociation id="A2"><bpmn:sourceRef>E</bpmn:sourceRef><bpmn:targetRef>In2</bpmn:targetRef></bpmn:dataInputAssociation>"#;
    let step = |shape: u32, line_id: u32| {
        let flow = line(line_id, ORDER, &[JOINED, UPPER].concat());
        Node { inputs: vec![flow], ..detailed(shape, &[PORTS, from_limit].concat()) }
    };
    let mut file = drawing(vec![step(CHECK, LINE), step(3, 23)]);
    file.kept.extend([(key(3), named("T")), (key(23), named("A1"))]);
    let (text, told) = kept(&file);
    assert_eq!(ports(&text, "activity_1_3"), ["In1_1 In2_1", "Out1_1", "In1_1 In2_1", "Out1_1"]);
    assert_eq!([association(&text, "flow_1_23"), association(&text, "A2_1")], ["D > In1_1 changed", "E > In2_1"]);
    assert_eq!([association(&text, "A1"), association(&text, "A2")], ["D > In1 changed", "E > In2"]);
    assert_eq!(told.left_out, []);
}

/// A property of the step stands for an input or an output, and then there is nothing to make.
#[test]
fn a_line_may_end_on_a_property_of_the_step() {
    let total = r#"<bpmn:property id="Total" name="total"/>"#;
    let flow = line(LINE, ORDER, "<bpmn:sourceRef>Total</bpmn:sourceRef><bpmn:targetRef>D</bpmn:targetRef>");
    let (text, told) = kept(&drawing(vec![Node { outputs: vec![flow], ..detailed(CHECK, total) }]));
    assert_eq!(association(&text, "A1"), "Total > D");
    assert!(!text.contains("bpmn:ioSpecification"), "{text}");
    assert_eq!(told, Details { written: 2, left_out: Vec::new() });
}

#[test]
fn several_sources_stay_in_their_order_while_both_ends_are_there() {
    let sources = "<bpmn:sourceRef>E</bpmn:sourceRef><bpmn:sourceRef>D</bpmn:sourceRef><bpmn:targetRef>In1</bpmn:targetRef>";
    let (text, told) = kept(&checked(vec![line(LINE, ORDER, sources)]));
    assert_eq!((association(&text, "A1"), told.left_out), ("E D > In1".to_owned(), Vec::new()));
    let moved = Node { inputs: vec![line(LINE, ORDER, sources)], ..task(SEND, "") };
    let (text, told) = kept(&drawing(vec![detailed(CHECK, PORTS), moved]));
    assert_eq!((association(&text, "A1"), told.left_out), ("D > A1_port".to_owned(), vec![key(LINE)]));
    // One that is nowhere goes alone.
    let lost = sources.replace(">E<", ">s3cret<");
    let (text, told) = kept(&checked(vec![line(LINE, ORDER, &lost)]));
    assert_eq!((association(&text, "A1"), told.left_out), ("D > In1".to_owned(), vec![key(LINE)]));

    // Several outputs go into one.
    let outputs = "<bpmn:sourceRef>Out1</bpmn:sourceRef><bpmn:sourceRef>In2</bpmn:sourceRef><bpmn:targetRef>D</bpmn:targetRef>";
    let step = |shape: u32, more: &str| Node { outputs: vec![line(LINE, ORDER, outputs)], ..detailed(shape, more) };
    let (text, told) = kept(&drawing(vec![step(CHECK, PORTS)]));
    assert_eq!((association(&text, "A1"), told.left_out), ("Out1 In2 > D".to_owned(), Vec::new()));
    let (text, told) = kept(&drawing(vec![step(SEND, "")]));
    assert_eq!((association(&text, "A1"), told.left_out), ("A1_port > D".to_owned(), vec![key(LINE)]));
}

/// The file may name the data object behind the reference that is drawn.
#[test]
fn a_line_names_the_data_as_the_file_did() {
    let joined = JOINED.replace(">D<", ">Obj<");
    let mut file = checked(vec![line(LINE, ORDER, &joined)]);
    file.pages[0].processes[0].content.data[0].common.settings = held(vec![details(Of::Behind, r#"<details id="Obj"/>"#)], &[]);
    let (text, told) = kept(&file);
    assert_eq!((association(&text, "A1"), told.left_out), ("Obj > In1".to_owned(), Vec::new()));
}

/// An event that starts with what the message brings, with the details `text`, and one line out of it.
fn started(text: &str) -> File {
    let start = node(CHECK, "", event(Position::Start, &[Trigger::Message]));
    let start = with(start, Of::Element, &format!("<details>{text}</details>"), &[]);
    drawing(vec![Node { outputs: vec![line(NEW, ORDER, "")], ..start }])
}

#[test]
fn an_event_has_a_new_output_beside_its_own_and_in_its_one_set() {
    let body = r#"<bpmn:dataOutput id="Body" name="body"/>"#;
    let set = r#"<bpmn:outputSet id="Set"><bpmn:dataOutputRefs>Body</bpmn:dataOutputRefs></bpmn:outputSet>"#;
    let (text, told) = kept(&started(&[body, set].concat()));
    assert_eq!(ports(&text, "T"), ["", "Body flow_1_21_port", "Body flow_1_21_port"]);
    assert_eq!(association(&text, "flow_1_21"), "flow_1_21_port > D");
    assert_eq!(told, Details { written: 2, left_out: Vec::new() });
    // Without a set in the file the made one names what is made.
    let (text, _) = kept(&started(body));
    assert_eq!(ports(&text, "T"), ["", "Body flow_1_21_port", "flow_1_21_port"]);
}

#[test]
fn an_event_that_only_ends_on_its_own_output_gets_none() {
    let body = r#"<bpmn:dataOutput id="Body" name="body"/>"#;
    let mut file = started(body);
    let joined = "<bpmn:sourceRef>Body</bpmn:sourceRef><bpmn:targetRef>D</bpmn:targetRef>";
    file.pages[0].processes[0].content.nodes[0].outputs = vec![line(NEW, ORDER, joined)];
    let (text, told) = kept(&file);
    assert_eq!((ports(&text, "T"), association(&text, "flow_1_21")), (vec![String::new(), "Body".to_owned()], "Body > D".to_owned()));
    assert_eq!(told, Details { written: 2, left_out: Vec::new() });
}

#[test]
fn an_end_that_is_no_input_of_the_step_is_none() {
    // What a flow, another step or its input is called.
    let other = PORTS.replace("In1", "Mine").replace("In2", "Too").replace("Out1", "Off").replace("\"Io\"", "\"Io2\"");
    for word in ["F", "U", "Mine", "s3cret", "D"] {
        let joined = JOINED.replace(">In1<", &format!(">{word}<"));
        let steps =
            vec![Node { inputs: vec![line(LINE, ORDER, &[joined.as_str(), UPPER].concat())], ..detailed(CHECK, PORTS) }, detailed(SEND, &other)];
        let mut file = drawing(steps);
        file.pages[0].processes[0].content.flows = vec![flow(30, CHECK, SEND)];
        file.kept.push((key(30), named("F")));
        let (text, told) = kept(&super::super::drawn(file));
        assert_eq!((association(&text, "A1"), told.left_out), ("D > A1_port".to_owned(), vec![key(LINE)]), "{word}");
    }
}

/// A set may name what another step has: the schema lets it, and so did the file.
#[test]
fn a_set_that_names_an_input_of_another_step_is_as_it_was() {
    let other =
        PORTS.replace(">In1<", ">Mine<").replace("In2", "Too").replace("Out1", "Off").replace("\"Io\"", "\"Io2\"").replace("\"In1\"", "\"First\"");
    let mine = PORTS.replace("In2", "Mine");
    let (text, told) = kept(&drawing(vec![detailed(CHECK, &mine), detailed(SEND, &other)]));
    assert_eq!(ports(&text, "U"), ["First Too", "Off", "Mine Too", "Off"]);
    assert_eq!(told, Details { written: 2, left_out: Vec::new() });
}

/// What is more than a drawing may hold for one shape is left out as one, and the lines have what the writer makes.
#[test]
fn a_step_with_too_many_inputs_gets_those_of_its_lines() {
    let many = |count: usize| {
        let inputs: String = (0..count).map(|number| format!(r#"<bpmn:dataInput id="N{number}"/>"#)).collect();
        let names: String = (0..count).map(|number| format!("<bpmn:dataInputRefs>N{number}</bpmn:dataInputRefs>")).collect();
        format!(r#"<bpmn:ioSpecification id="Io">{inputs}<bpmn:inputSet>{names}</bpmn:inputSet><bpmn:outputSet/></bpmn:ioSpecification>"#)
    };
    let joined = JOINED.replace("In1", "N9");
    let step = |count| drawing(vec![Node { inputs: vec![line(LINE, ORDER, &joined), line(NEW, BILL, "")], ..detailed(CHECK, &many(count)) }]);
    let (text, told) = kept(&step(5_000));
    assert_eq!((association(&text, "A1"), association(&text, "flow_1_21")), ("D > N9".to_owned(), "E > flow_1_21_port".to_owned()));
    assert_eq!((text.matches("<bpmn:dataInput ").count(), told.left_out), (5_001, Vec::new()));
    let (text, told) = kept(&step(50_000));
    assert_eq!((association(&text, "A1"), association(&text, "flow_1_21")), ("D > A1_port".to_owned(), "E > flow_1_21_port".to_owned()));
    assert_eq!(
        (ports(&text, "T"), told.left_out),
        (["A1_port flow_1_21_port", "", "A1_port flow_1_21_port", ""].map(str::to_owned).to_vec(), vec![key(CHECK)])
    );
}

/// What stands on a line into a flow is no other than what stands on one into a step.
#[test]
fn data_on_a_flow_ends_on_what_an_earlier_file_made_for_it() {
    let ports_of = |id: &str, other: &str| {
        format!(
            r#"<bpmn:ioSpecification id="{id}"><bpmn:dataInput id="{id}X" name="x"/>{other}<bpmn:inputSet><bpmn:dataInputRefs>{id}X</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet/></bpmn:ioSpecification>"#
        )
    };
    let output = make::data_flow(LINE, ORDER, true);
    let steps = vec![
        Node { outputs: vec![output.clone()], ..detailed(CHECK, &ports_of("One", r#"<bpmn:dataOutput id="A1_output_port"/>"#)) },
        Node { inputs: vec![output], ..detailed(SEND, &ports_of("Two", "")) },
    ];
    let (text, told) = kept(&drawing(steps));
    assert_eq!([association(&text, "A1_output"), association(&text, "A1_input")], ["A1_output_port > D", "D > A1_input_port"]);
    assert_eq!([&ports(&text, "T")[1], &ports(&text, "U")[0]], ["A1_output_port", "TwoX A1_input_port"]);
    assert_eq!(told.left_out, []);
}
