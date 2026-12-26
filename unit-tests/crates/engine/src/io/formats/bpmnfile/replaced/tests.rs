use diacraft_bpmn::model::Drawing;

use super::*;

const NAMESPACES: &str = r#"xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC""#;

const ASKED: [&str; 1] = ["settings of another program: urn:x"];

fn read(body: &str) -> Drawing {
    let text = format!(r#"<definitions {NAMESPACES} targetNamespace="urn:t">{body}</definitions>"#);
    diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap()
}

/// What a file of `body` holds that the file of the elements `t` and `u`, which has no settings, lacks.
fn said(body: &str) -> Vec<String> {
    words(body, &process(r#"<task id="t"/><task id="u"/>"#), true)
}

/// The lines of the question about the file of `old` when the new file is that of `new`, with or without its details.
fn words(old: &str, new: &str, details: bool) -> Vec<String> {
    lost(&read(old), &read(new), details).iter().map(Line::words).collect()
}

fn process(body: &str) -> String {
    format!(r#"<process id="p">{body}</process>"#)
}

/// A diagram of the process `p` that shows the elements `shown`.
fn diagram(shown: &[&str]) -> String {
    let shapes: String = shown
        .iter()
        .map(|id| format!(r#"<d:BPMNShape id="S{id}" bpmnElement="{id}"><c:Bounds x="0" y="0" width="90" height="50"/></d:BPMNShape>"#))
        .collect();
    format!(r#"<d:BPMNDiagram id="D"><d:BPMNPlane id="P" bpmnElement="p">{shapes}</d:BPMNPlane></d:BPMNDiagram>"#)
}

/// Each row of the table, for one and for more.
#[test]
fn each_row_of_the_table_is_said_for_one_and_for_more() {
    let task = r#"<task id="t"/>"#;
    let kinds = |n: usize| (0..n).map(|at| format!(r#"<choreographyTask id="c{at}"/>"#)).collect::<String>();
    let states = |n: usize| (0..n).map(|at| format!(r#"<task id="s{at}"><categoryValueRef>v</categoryValueRef></task>"#)).collect::<String>();
    let undrawn = |ids: &[&str]| {
        let elements: String = ids.iter().map(|id| format!(r#"<task id="{id}"/>"#)).collect();
        format!("{}{}", process(&format!("{task}{elements}")), diagram(&["t"]))
    };
    let nested = r#"<laneSet><lane id="b" name="B"><childLaneSet><lane id="n"/></childLaneSet></lane></laneSet>"#;
    let cases = [
        (process(r#"<task id="t" xmlns:x="urn:x" x:a="1"/>"#), "settings of another program: urn:x"),
        (process(r#"<task id="t" xmlns:x="urn:x" x:a="1" xmlns:y="urn:y" y:b="2"/>"#), "settings of 2 other programs: urn:x, urn:y"),
        (format!(r#"<process id="p" isExecutable="true">{task}</process>"#), "1 technical detail"),
        (format!(r#"<itemDefinition id="i" itemKind="Physical"/><process id="p" isExecutable="true">{task}</process>"#), "2 technical details"),
        (undrawn(&["u"]), "1 element that no diagram shows"),
        (undrawn(&["u", "v"]), "2 elements that no diagram shows"),
        (process(&format!("{task}{}", kinds(1))), "1 element of a kind DiaCraft does not draw: choreographyTask"),
        (process(&format!("{task}{}", kinds(2))), "2 elements of kinds DiaCraft does not draw: choreographyTask"),
        (process(&format!("{nested}{task}")), "1 nested lane"),
        (process(&format!(r#"{nested}<laneSet id="more"><lane id="e"/></laneSet>{task}"#)), "2 nested lanes"),
        (process(&states(1)), "1 other thing"),
        (process(&states(2)), "2 other things"),
    ];
    for (body, words) in cases {
        assert_eq!(said(&body), vec![words.to_owned()], "{body}");
    }
}

/// What the reader made of a file, such as a layout, the units it read a diagram with and a pool round lanes, is nothing that a save removes.
#[test]
fn nothing_is_said_of_what_the_reader_only_made() {
    let task = r#"<task id="t"/>"#;
    let lanes = process(&format!(r#"<laneSet><lane id="l"><flowNodeRef>t</flowNodeRef></lane></laneSet>{task}"#));
    for body in [process(task), format!("{}{}", process(task), diagram(&["t"])), lanes] {
        assert_eq!(said(&body), Vec::<String>::new(), "{body}");
    }
}

/// The direction of a gateway follows its flows, and a process and a data object are called after the page and the reference that stand for them. The name of a link is a
/// detail like any other.
#[test]
fn nothing_is_said_of_what_the_new_file_says_in_its_own_way() {
    let body = |direction: &str, object: &str, link: &str| {
        let data = format!(r#"<dataObject id="d" name="{object}"/><dataObjectReference id="r" dataObjectRef="d"/>"#);
        let event = format!(r#"<intermediateCatchEvent id="e" name="Next"><linkEventDefinition{link}/></intermediateCatchEvent>"#);
        format!(r#"<task id="t"/><exclusiveGateway id="g"{direction}/>{data}{event}"#)
    };
    let old = format!(r#"<process id="p" name="Orders">{}</process>"#, body(r#" gatewayDirection="Diverging""#, "Order", ""));
    assert_eq!(words(&old, &process(&body("", "Parcel", "")), true), Vec::<String>::new());
    let link = process(&body("", "Order", r#" name="Page 2""#));
    assert_eq!(words(&link, &process(&body("", "Order", "")), true), ["1 technical detail"]);
}

/// What names another file is kept like any detail, and lacks only where the new file lacks it.
#[test]
fn a_reference_to_another_file_is_a_technical_detail() {
    let import = r#"<import namespace="urn:o" location="o.bpmn" importType="http://www.omg.org/spec/BPMN/20100524/MODEL"/>"#;
    let call = |called: &str| process(&format!(r#"<callActivity id="k"{called}/>"#));
    let old = format!("{import}{}", call(r#" calledElement="Shipping""#));
    assert_eq!(words(&old, &old, true), Vec::<String>::new());
    assert_eq!(words(&old, &call(""), true), ["2 technical details"]);
}

/// A root element is one detail, with all in it. One that only elements named which the person took out is not asked about.
#[test]
fn a_root_element_is_one_detail_while_an_element_that_names_it_is_there() {
    let message = r#"<message id="m" name="Order"/>"#;
    let event = |reference: &str| format!(r#"<startEvent id="e"><messageEventDefinition{reference}/></startEvent><task id="t"/>"#);
    let old = format!("{message}{}", process(&event(r#" messageRef="m""#)));
    assert_eq!(words(&old, &old, true), Vec::<String>::new());
    assert_eq!(words(&old, &process(&event("")), true), ["2 technical details"], "what the event says of it, and the message");
    assert_eq!(words(&old, &process(r#"<task id="t"/>"#), true), Vec::<String>::new(), "the event is taken out");
}

/// A role is not asked about once its resource is in its row no more. One whose resource is still there, by its id or its name, lacks in the new file, and so does one that no row said.
#[test]
fn a_role_whose_resource_was_taken_out_of_its_row_is_not_asked_about() {
    let team = r#"<potentialOwner id="o" name="team"><resourceRef>r</resourceRef></potentialOwner>"#;
    let group =
        "<potentialOwner><resourceAssignmentExpression><formalExpression>group(1)</formalExpression></resourceAssignmentExpression></potentialOwner>";
    let in_row = |name: &str| format!(r#"<resourceRole name="{name}"><resourceRef>r</resourceRef></resourceRole>"#);
    let file = |resource: &str, roles: &str| format!("{resource}{}", process(&format!(r#"<userTask id="t">{roles}</userTask>"#)));
    let clerk = r#"<resource id="r" name="Clerk"/>"#;
    let old = file(clerk, &[team, group].concat());
    let cases = [
        (file(clerk, group), 0, "taken out of the row"),
        (file("", group), 0, "taken out of the drawing"),
        (file(clerk, &[group, &in_row("Consulted")].concat()), 0, "put into another row"),
        (file(clerk, &[group, &in_row("Responsible")].concat()), 1, "the row has it, and the role went"),
        (file(r#"<resource id="r" name="Teller"/>"#, &[group, &in_row("Responsible")].concat()), 1, "the row has it by another name"),
        (
            file(r#"<resource id="q" name="Clerk"/>"#, &[group, &in_row("Responsible").replace(">r<", ">q<")].concat()),
            1,
            "the row has it by another id",
        ),
        (file(clerk, team), 1, "no row says the role with an expression"),
        (old.clone(), 0, "the same"),
    ];
    for (new, lacking, what) in cases {
        let said = if lacking == 0 { Vec::new() } else { vec!["1 technical detail".to_owned()] };
        assert_eq!(words(&old, &new, true), said, "{what}: {new}");
    }
}

/// The id of a lane set is a detail while something names it. Once the person took out what named it, nothing lacks, whatever id the new file has there. While it is named, the
/// name would lead nowhere.
#[test]
fn an_id_that_nothing_names_any_more_is_not_asked_about() {
    let file = |set: &str, names: &str| {
        let lanes = format!(r#"<laneSet{set}><lane id="l"><flowNodeRef>t</flowNodeRef></lane></laneSet>"#);
        process(&format!(r#"{lanes}<task id="t"/>{names}"#))
    };
    let set = r#" id="Ls""#;
    let by_value = r#"<task id="u"><extensionElements><x:look xmlns:x="urn:x" at="Ls"/></extensionElements></task>"#;
    let by_text = r#"<task id="u"><extensionElements><x:look xmlns:x="urn:x">Ls</x:look></extensionElements></task>"#;
    for names in [by_value, by_text] {
        let old = file(set, names);
        assert_eq!(words(&old, &file(set, ""), true), [""; 0], "the id is there: {names}");
        assert_eq!(words(&old, &file("", ""), true), [""; 0], "the id went with what named it: {names}");
        assert_eq!(words(&old, &file("", names), true), ["1 technical detail"], "the name leads nowhere: {names}");
        assert_eq!(words(&old, &old, true), [""; 0]);
    }
}

/// The lines stand in the order of the table, whatever the order of the file.
#[test]
fn the_lines_stand_in_the_order_of_the_table() {
    let body = format!(
        r#"<import location="o.bpmn"/><process id="p" isExecutable="true"><choreographyTask id="c"/><task id="t" xmlns:x="urn:x" x:a="1"/><task id="u"/></process>{}"#,
        diagram(&["t"])
    );
    let lines = said(&body);
    assert_eq!(
        lines,
        [
            "settings of another program: urn:x",
            "2 technical details",
            "1 element that no diagram shows",
            "1 element of a kind DiaCraft does not draw: choreographyTask",
        ]
    );
}

/// The first five cases of a line are named, and a mark says that there are more.
#[test]
fn a_line_names_the_first_five_cases_and_marks_the_rest() {
    let attributes: String = (1..=6).map(|n| format!(r#" xmlns:x{n}="urn:{n}" x{n}:a="1""#)).collect();
    let body = process(&format!(r#"<task id="t"{attributes}/>"#));
    assert_eq!(said(&body), ["settings of 6 other programs: urn:1, urn:2, urn:3, urn:4, urn:5, \u{2026}"]);
}

/// A program is one program, whether its settings are kept, left out, too large or all of these.
#[test]
fn a_program_that_several_notes_name_is_counted_once() {
    let spaces = r#"xmlns:x="urn:x" xmlns:y="urn:y""#;
    let large = "n".repeat((1 << 20) + 1);
    let kept = r#"<task id="t" x:a="1"/>"#;
    let left = |by: &str| format!("<{by}:out {spaces}/>");
    let too_large = format!(r#"<task id="u"><extensionElements><x:big>{large}</x:big></extensionElements></task>"#);
    let whole = |body: &str| format!(r#"<process id="p" {spaces}>{body}</process>"#);
    assert_eq!(said(&whole(&format!("{kept}{}{too_large}", left("x")))), ["settings of another program: urn:x"]);
    assert_eq!(said(&whole(&format!("{kept}{}{too_large}", left("y")))), ["settings of 2 other programs: urn:x, urn:y"]);
    assert_eq!(said(&whole(&too_large)), ["settings of another program: urn:x"]);
}

/// The words of a refusal, with the list and the ways out.
#[test]
fn the_refusal_says_the_file_the_list_and_what_a_person_can_do() {
    let lines = ["1 technical detail".to_owned(), "1 element that no diagram shows".to_owned()];
    assert_eq!(
        refusal(&heading("m.bpmn"), &lines),
        "m.bpmn holds things that DiaCraft did not open, and this save would remove them: 1 technical detail; 1 element that no diagram shows. \
         Give another name, or say drop_unread: true."
    );
}

/// Another program's model, whose ids the new file has none of, is no earlier form of it.
#[test]
fn a_model_whose_ids_the_new_file_lacks_is_no_earlier_form_of_it() {
    assert!(!is_earlier_form(&read(&process(r#"<task id="t"/>"#)), &Ids::default()));
}

/// A process whose task `t` keeps the elements `elements` of the program `urn:x`.
fn kept(elements: &str) -> String {
    process(&format!(r#"<task id="t" xmlns:x="urn:x"><extensionElements>{elements}</extensionElements></task>"#))
}

/// A process with the task `t`, which has `attributes` of the program `urn:x`.
fn attributed(attributes: &str) -> String {
    process(&format!(r#"<task id="t" xmlns:x="urn:x" {attributes}/>"#))
}

/// The lines about settings alone, for two files that hold them with their details.
fn settings_of(old: &str, new: &str) -> Vec<String> {
    words(old, new, true)
}

/// A setting that the new file has on the same element, whatever way it is written, is not asked about.
#[test]
fn a_setting_that_came_through_is_not_asked_about() {
    let element = r#"<x:a n="1" m="2">text</x:a><x:b/>"#;
    let attributes = attributed(r#"x:a="1" x:b="2""#);
    let cases = [
        (kept(element), kept(element), "the same"),
        (kept(element), kept(r#"<x:b/><x:a m="2" n="1"><![CDATA[text]]></x:a>"#), "another order, and CDATA"),
        (kept(element), kept(r#"<x:a n="1" m="2">text</x:a><x:b/><x:c/>"#), "the new file has more"),
        (attributes.clone(), attributed(r#"x:b="2" x:a="1""#), "another order of attributes"),
        (attributes, process(r#"<task id="t" xmlns:y="urn:x" y:a="1" y:b="2"/>"#), "another prefix"),
    ];
    for (old, new, what) in cases {
        assert_eq!(settings_of(&old, &new), Vec::<String>::new(), "{what}: {old}");
    }
}

/// One that the new file lacks on that element, or holds in another form, counts its program.
#[test]
fn a_setting_that_the_new_file_lacks_counts_its_program() {
    let cases = [
        (kept(r#"<x:a n="pay"/>"#), kept(r#"<x:a n="paz"/>"#), "one letter of a value"),
        (kept("<x:a>pay</x:a>"), kept("<x:a>paz</x:a>"), "one letter of a text"),
        (kept("<x:a/><x:b/>"), kept("<x:a/>"), "one more element in the same extensionElements"),
        (attributed(r#"x:a="1""#), attributed(r#"x:a="2""#), "an attribute that changed"),
        (attributed(r#"x:a="1""#), process(r#"<task id="t"/>"#), "an attribute that went"),
        (attributed(r#"x:a="1""#), process(r#"<task id="t"/><task id="v" xmlns:x="urn:x" x:a="1"/>"#), "it stands on another task"),
    ];
    for (old, new, what) in cases {
        assert_eq!(settings_of(&old, &new), ASKED, "{what}: {old}");
    }
}

/// The person took out an element that the new file lacks, whatever it held.
#[test]
fn a_setting_on_an_element_that_the_new_file_lacks_is_not_asked_about() {
    let both = |second: &str| process(&format!(r#"<task id="t"/><task id="v" xmlns:x="urn:x"{second}/>"#));
    assert_eq!(settings_of(&both(r#" x:a="1""#), &process(r#"<task id="t"/>"#)), Vec::<String>::new());
    assert_eq!(settings_of(&both(r#" x:a="1""#), &both("")), ASKED, "the element stays and its setting went");
}

/// An element without an id is matched by its settings alone.
#[test]
fn a_setting_on_an_element_without_an_id_is_matched_by_what_it_says() {
    let lane = |id: &str, setting: &str| process(&format!(r#"<laneSet><lane{id} name="B" xmlns:x="urn:x"{setting}/></laneSet><task id="t"/>"#));
    assert_eq!(settings_of(&lane("", r#" x:a="1""#), &lane(r#" id="l""#, r#" x:a="1""#)), Vec::<String>::new());
    assert_eq!(settings_of(&lane("", r#" x:a="1""#), &lane(r#" id="l""#, r#" x:a="2""#)), ASKED);
    assert_eq!(settings_of(&lane("", r#" x:a="1""#), &lane(r#" id="l""#, "")), ASKED);
}

/// The root of a file answers to the root of the new one, whatever their ids.
#[test]
fn the_settings_of_definitions_answer_to_definitions() {
    let root = |id: &str, more: &str| {
        let text = format!(
            r#"<definitions {NAMESPACES} targetNamespace="urn:t" id="{id}" xmlns:x="urn:x"{more}><process id="p"><task id="t"/></process></definitions>"#
        );
        diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap()
    };
    let asked = |old: &str, new: &str| lost(&root("one", old), &root("two", new), true).iter().map(Line::words).collect::<Vec<_>>();
    assert_eq!(asked(r#" x:a="1""#, r#" x:a="1""#), Vec::<String>::new());
    assert_eq!(asked(r#" x:a="1""#, ""), ASKED);
}

/// A resource has no id that a reading keeps: it is matched by what it says, and one that the new file has no name of was taken out.
#[test]
fn a_resource_is_matched_by_what_it_says_and_taken_out_by_its_name() {
    let file = |name: &str, value: &str| format!(r#"<resource id="r" name="{name}" xmlns:x="urn:x" x:a="{value}"/>{}"#, process(r#"<task id="t"/>"#));
    let old = file("Clerk", "1");
    assert_eq!(settings_of(&old, &file("Teller", "1")), Vec::<String>::new(), "renamed");
    assert_eq!(settings_of(&old, &process(r#"<task id="t"/>"#)), Vec::<String>::new(), "taken out");
    assert_eq!(settings_of(&old, &file("Clerk", "2")), ASKED, "changed");
    assert_eq!(settings_of(&old, &format!(r#"<resource id="r" name="Clerk"/>{}"#, process(r#"<task id="t"/>"#))), ASKED, "gone from it");
}

/// What no holder has in the old file is in no new one, though another setting of its program came through.
#[test]
fn what_nothing_holds_is_asked_about_though_the_rest_came_through() {
    let held = r#"<task id="t" xmlns:x="urn:x" x:a="1"/>"#;
    let old = process(&format!(r#"{held}<x:out xmlns:x="urn:x"/>"#));
    assert_eq!(settings_of(&old, &process(held)), ASKED);
}

/// A setting inside a technical detail is looked for in the details of that element: those of a message at the root of the file, and those in the data of a task.
#[test]
fn a_setting_inside_a_technical_detail_is_asked_about() {
    let message = |more: &str| {
        let event = r#"<startEvent id="t"><messageEventDefinition messageRef="m"/></startEvent>"#;
        format!(r#"<message id="m" name="Order" xmlns:x="urn:x"{more}/>{}"#, process(event))
    };
    assert_eq!(settings_of(&message(r#" x:a="1""#), &message("")), ASKED);
    assert_eq!(settings_of(&message(""), &message("")), Vec::<String>::new());
    let task = |held: &str| process(&format!(r#"<task id="t"><property id="q" name="n" xmlns:x="urn:x">{held}</property></task>"#));
    let element = "<extensionElements><x:a/></extensionElements>";
    assert_eq!(settings_of(&task(element), &process(r#"<task id="t"/>"#)), [ASKED[0], "1 technical detail"]);
}

/// `details` false writes no setting, and every one of the old file counts, on what is gone too.
#[test]
fn every_setting_counts_when_the_details_are_left_out() {
    let old = process(r#"<task id="t"/><task id="v" xmlns:x="urn:x" x:a="1"/>"#);
    assert_eq!(words(&old, &process(r#"<task id="t"/>"#), false), ASKED);
    assert_eq!(words(&attributed(r#"x:a="1""#), &attributed(r#"x:a="1""#), false), ASKED);
}

/// The settings of a task are told apart in work that grows as their number does, not as its square.
#[test]
fn twice_the_settings_take_at_most_a_little_more_than_twice_the_work() {
    let files = |number: u32| {
        let elements = |changed: u32| (0..number).map(|n| format!(r#"<x:e n="{}"/>"#, if n % 2 == 0 { n } else { n + changed })).collect::<String>();
        (read(&kept(&elements(0))), read(&kept(&elements(number))))
    };
    let work = |number: u32| {
        let (old, new) = files(number);
        let (spaces, work) = settings::missing(&old, &new);
        assert_eq!(spaces, ["urn:x"]);
        work
    };
    let (once, twice) = (work(5_000), work(10_000));
    assert!(once >= 5_000, "no work counted: {once}");
    assert!(twice <= once * 22 / 10, "{once} and {twice}");
}

/// The same for the technical details: a file with thousands of them is compared in work that grows as their number does.
#[test]
fn twice_the_details_take_at_most_a_little_more_than_twice_the_work() {
    // A drawing holds at most 5,000 shapes.
    let file = |number: u32, changed: u32| {
        let quantity = |n: u32| if n.is_multiple_of(2) { 2 } else { 2 + changed };
        let tasks: String = (0..number).map(|n| format!(r#"<task id="t{n}" startQuantity="{}"/>"#, quantity(n))).collect();
        read(&process(&tasks))
    };
    let work = |number: u32| {
        let (lacking, work) = details::missing(&file(number, 0), &file(number, 1));
        assert_eq!(lacking, u64::from(number / 2));
        work
    };
    // A drawing holds 5,000 shapes at most.
    let (once, twice) = (work(2_500), work(5_000));
    assert!(once >= 5_000, "no work counted: {once}");
    assert!(twice <= once * 22 / 10, "{once} and {twice}");
}
