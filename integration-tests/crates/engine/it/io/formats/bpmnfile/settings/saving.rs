//! What a Save and an Export as BPMN write of the settings that a drawing keeps, and what they say of them.

use diacraft_engine::bpmnfile::written::words;
use diacraft_engine::drawiofile::Written;

use super::opening::{FILE, shapes, told};
use super::*;

/// The file with another program's settings, without them.
const PLAIN: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" id="Defs" targetNamespace="http://example.com/pay">
  <bpmn:process id="Proc">
    <bpmn:startEvent id="S"/>
    <bpmn:serviceTask id="T" name="Pay">
      <bpmn:multiInstanceLoopCharacteristics/>
    </bpmn:serviceTask>
    <bpmn:sequenceFlow id="F" sourceRef="S" targetRef="T"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia">
    <bpmndi:BPMNPlane id="Pla" bpmnElement="Proc">
      <bpmndi:BPMNShape id="S_1" bpmnElement="S"><dc:Bounds x="100" y="100" width="36" height="36"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="T_1" bpmnElement="T"><dc:Bounds x="200" y="78" width="100" height="80"/></bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="F_1" bpmnElement="F">
        <di:waypoint x="136" y="118"/>
        <di:waypoint x="200" y="118"/>
      </bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"##;

/// A file of one process, with a namespace of another program, that holds `inside`.
fn process_of(inside: &str) -> String {
    let start = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay">"#;
    format!(r#"{start}<process id="Proc">{inside}</process></definitions>"#)
}

/// Saves the drawing of `s` as the BPMN file `name`. → the file's text and the answer.
fn save(s: &mut Session, dir: &Dir, name: &str) -> (String, Json) {
    let answer = run(s, "file.save_as", json!({"path": dir.path(name)}));
    (String::from_utf8(dir.read(name)).unwrap(), answer)
}

/// The classes of the summary that are about settings, with their counts.
fn settings_classes(answer: &Json) -> Vec<(String, u64)> {
    let notes = answer["written"]["notes"].as_array().unwrap().iter();
    let ours = notes.filter(|note| note["class"].as_str().unwrap().starts_with("bpmn_write_settings_"));
    ours.map(|note| (note["class"].as_str().unwrap().to_owned(), note["count"].as_u64().unwrap())).collect()
}

fn class(word: &str, count: u64) -> (String, u64) {
    (format!("bpmn_write_settings_{word}"), count)
}

/// The cases that the class `word` of the settings names.
fn cases(answer: &Json, word: &str) -> Vec<String> {
    let class = format!("bpmn_write_settings_{word}");
    let note = answer["written"]["notes"].as_array().unwrap().iter().find(|note| note["class"] == class.as_str()).unwrap();
    note["cases"].as_array().unwrap().iter().map(|case| case.as_str().unwrap().to_owned()).collect()
}

fn sentences(answer: &Json) -> Vec<String> {
    words(&Written::from_json(&answer["written"]).unwrap())
}

fn set(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
}

/// The line of `file` that holds `word`.
#[track_caller]
fn line<'a>(file: &'a str, word: &str) -> &'a str {
    file.lines().find(|line| line.contains(word)).unwrap_or_else(|| panic!("no {word} in {file}"))
}

/// `text` with `new` in the place of `old`, which stands in it once.
#[track_caller]
fn replaced_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old} in {text}");
    text.replacen(old, new, 1)
}

/// The shape of page 1 that the file called `element` by.
fn shape_of(doc: &Document, element: &str) -> u32 {
    shapes(doc, [element; 3])[0]
}

/// Holds the entries `inside` in the drawing of `s`, in the place of those it has.
fn hold_text(s: &mut Session, inside: &str) {
    let data = raw_element(&parse(data(inside).as_bytes()).unwrap());
    let Some(RawNode::Element(settings)) = data.children.into_iter().next() else { panic!("no element") };
    s.edit("test: entries", |doc| {
        assert!(doc.set_diacraft_child_as_given("bpmn_settings", Some(settings.children)));
        Ok(())
    })
    .unwrap();
}

/// The whole file, byte for byte, is the file of the drawing without the settings with each of them in its place, and the summary says whose they are.
#[test]
fn bpmnkeep_v1_a_save_writes_each_setting_where_it_stood_and_names_the_programs() {
    let dir = Dir::new();
    let (mut without, _) = told(&dir, PLAIN);
    let (plain, plain_answer) = save(&mut without, &dir, "plain.bpmn");
    assert_eq!(settings_classes(&plain_answer), []);
    assert!(!plain.contains("acme") && !plain.contains("beta"), "{plain}");

    let (mut s, _) = told(&dir, FILE);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    let version = env!("CARGO_PKG_VERSION");
    let inside = concat!(
        "      <bpmn:extensionElements>\n        <acme:inputs>\n          <acme:input name=\"token\">s3cret</acme:input>\n          <!-- set by the team -->\n",
        "          <acme:input name=\"rule\">a &lt; b &amp;&amp; c</acme:input>\n        </acme:inputs>\n",
        "        <beta:note xml:space=\"preserve\">  two  </beta:note>\n        <acme:retry times=\"3\"/>\n      </bpmn:extensionElements>"
    );
    let places = [
        (
            r#"xmlns="http://example.com/pay""#.to_owned(),
            r#"xmlns="http://example.com/pay" xmlns:acme="urn:example:acme" xmlns:beta="urn:example:beta""#.to_owned(),
        ),
        (format!(r#"exporterVersion="{version}">"#), format!(r#"exporterVersion="{version}" acme:platform="Engine 8">"#)),
        (
            r#"isExecutable="false">"#.to_owned(),
            concat!(
                r#"isExecutable="false" acme:history="30">"#,
                "\n    <bpmn:extensionElements>\n      <acme:start by=\"web\"/>\n    </bpmn:extensionElements>"
            )
            .to_owned(),
        ),
        (r#"<bpmn:serviceTask id="T" name="Pay">"#.to_owned(), format!("<bpmn:serviceTask id=\"T\" name=\"Pay\" acme:topic=\"pay\">\n{inside}")),
        ("<bpmn:multiInstanceLoopCharacteristics/>".to_owned(), r#"<bpmn:multiInstanceLoopCharacteristics acme:collection="orders"/>"#.to_owned()),
        (
            r#"<bpmn:sequenceFlow id="F" sourceRef="S" targetRef="T"/>"#.to_owned(),
            concat!(
                r#"<bpmn:sequenceFlow id="F" sourceRef="S" targetRef="T">"#,
                "\n      <bpmn:extensionElements>\n        <acme:listener event=\"take\"/>\n      </bpmn:extensionElements>\n    </bpmn:sequenceFlow>"
            )
            .to_owned(),
        ),
        (
            r#"<bpmndi:BPMNShape id="T_di" bpmnElement="T">"#.to_owned(),
            r##"<bpmndi:BPMNShape id="T_di" bpmnElement="T" beta:tint="#abc">"##.to_owned(),
        ),
        (
            r#"<bpmndi:BPMNEdge id="F_di" bpmnElement="F">"#.to_owned(),
            concat!(
                r#"<bpmndi:BPMNEdge id="F_di" bpmnElement="F">"#,
                "\n        <di:extension>\n          <beta:route kind=\"hand\"/>\n        </di:extension>"
            )
            .to_owned(),
        ),
    ];
    let expected = places.iter().fold(plain, |file, (old, new)| replaced_once(&file, old, new));
    assert_eq!(file, expected);

    assert_eq!(settings_classes(&answer), [class("written", 2)]);
    let said = "The file holds settings of 2 other programs, kept from an opened file: urn:example:acme, urn:example:beta.";
    assert_eq!(sentences(&answer).iter().skip(1).map(String::as_str).collect::<Vec<_>>(), [said]);
    assert!(!answer.to_string().contains(SECRET), "{answer}");

    let (mut again, _) = told(&dir, &file);
    let (second, _) = save(&mut again, &dir, "again.bpmn");
    assert_eq!(second, file, "opened and saved again");
}

#[test]
fn bpmnkeep_v6_the_settings_stay_on_a_step_of_another_kind_and_a_loop_that_is_gone_is_counted() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, FILE);
    let [_, task, _] = shapes(doc(&s), ["S", "T", "F"]);
    let all_there = |file: &str, element: &str| {
        let start = line(file, &format!("<bpmn:{element} id=\"T\""));
        assert!(start.contains(r#"acme:topic="pay""#), "{start}");
        for setting in ["<acme:inputs>", "<beta:note", r#"<acme:retry times="3"/>"#] {
            assert!(file.contains(setting), "{element}: {setting}");
        }
    };
    set(&mut s, task, "BpmnTaskType", "User");
    let (file, _) = save(&mut s, &dir, "user.bpmn");
    all_there(&file, "userTask");
    assert!(line(&file, "multiInstanceLoopCharacteristics").contains(r#"acme:collection="orders""#));

    set(&mut s, task, "BpmnActivityType", "Sub-Process");
    set(&mut s, task, "BpmnIsCollapsed", "TRUE");
    let (file, _) = save(&mut s, &dir, "sub.bpmn");
    all_there(&file, "subProcess");
    assert!(line(&file, "multiInstanceLoopCharacteristics").contains(r#"acme:collection="orders""#));

    set(&mut s, task, "BpmnLoopType", "None");
    let (file, answer) = save(&mut s, &dir, "once.bpmn");
    assert_eq!(settings_classes(&answer), [class("written", 2), class("left_out", 1)]);
    assert_eq!(cases(&answer, "left_out"), ["Pay"]);
    assert!(!file.contains("acme:collection"), "{file}");
    all_there(&file, "subProcess");

    set(&mut s, task, "BpmnLoopType", "Standard");
    let (file, answer) = save(&mut s, &dir, "loop.bpmn");
    assert_eq!(settings_classes(&answer), [class("written", 2)]);
    assert!(line(&file, "standardLoopCharacteristics").contains(r#"acme:collection="orders""#), "{file}");
}

#[test]
fn bpmnkeep_v7_each_definition_has_its_settings_until_the_event_has_another_trigger() {
    let dir = Dir::new();
    let event = concat!(
        r#"<intermediateCatchEvent id="E"><messageEventDefinition acme:channel="in"/><timerEventDefinition acme:zone="UTC"/>"#,
        "</intermediateCatchEvent>"
    );
    let (mut s, _) = told(&dir, &process_of(event));
    let id = shape_of(doc(&s), "E");
    let each_there = |file: &str| {
        assert!(line(file, "messageEventDefinition").contains(r#"acme:channel="in""#), "{file}");
        assert!(line(file, "timerEventDefinition").contains(r#"acme:zone="UTC""#), "{file}");
    };
    let (file, answer) = save(&mut s, &dir, "both.bpmn");
    each_there(&file);
    assert_eq!(settings_classes(&answer), [class("written", 1)]);

    set(&mut s, id, "BpmnTriggerOrResult", "Timer");
    let (file, answer) = save(&mut s, &dir, "timer.bpmn");
    assert_eq!(settings_classes(&answer), [class("left_out", 1)]);
    assert!(!file.contains("acme:"), "a definition of another kind has no place: {file}");

    run(&mut s, "edit.undo", json!({}));
    let (file, _) = save(&mut s, &dir, "undone.bpmn");
    each_there(&file);
}

#[test]
fn bpmnkeep_v11_one_large_entry_of_many_copies_goes_into_as_many_as_the_limit_takes() {
    let dir = Dir::new();
    let big = format!(r#"<task id="T" name="Pay"><extensionElements><acme:big>{}</acme:big></extensionElements></task>"#, "x".repeat(1_000_000));
    let (mut s, _) = told(&dir, &process_of(&big));
    let task = shape_of(doc(&s), "T");
    let grid = json!({"page": 1, "ids": [task], "rows": 3, "row_spacing": 1, "columns": 7, "column_spacing": 1.5, "between": "centers", "match_rotation": false});
    assert_eq!(ids(&run(&mut s, "shape.array", grid)).len(), 20);
    assert_eq!(keys(doc(&s)).len(), 1, "one entry for all of them");
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(file.matches("<acme:big>").count(), 8);
    assert_eq!(settings_classes(&answer), [class("written", 1), class("left_out", 13)]);
    assert!(file.len() < 16 << 20, "{}", file.len());
}

#[test]
fn bpmnkeep_v13_the_settings_stay_as_they_are_and_a_copy_that_names_its_original_is_counted() {
    let dir = Dir::new();
    let tasks = concat!(
        r#"<task id="T" name="Pay"><extensionElements><acme:self task="T"/></extensionElements></task>"#,
        r#"<task id="U" name="Ship"><extensionElements><acme:after task="T"/></extensionElements></task>"#
    );
    let file = process_of(tasks);
    let (mut s, _) = told(&dir, &file);
    let (written, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(written.contains(r#"<acme:self task="T"/>"#) && written.contains(r#"<acme:after task="T"/>"#), "{written}");
    assert_eq!(settings_classes(&answer), [class("written", 1)]);

    let original = shape_of(doc(&s), "T");
    run(&mut s, "shape.duplicate", json!({"page": 1, "ids": [original]}));
    let (written, answer) = save(&mut s, &dir, "copy.bpmn");
    assert_eq!(written.matches(r#"<acme:self task="T"/>"#).count(), 2, "{written}");
    assert_eq!(settings_classes(&answer), [class("written", 1), class("names", 1)]);
    assert_eq!(cases(&answer, "names"), ["Pay"]);

    let (mut s, _) = told(&dir, &file);
    let both = [shape_of(doc(&s), "T"), shape_of(doc(&s), "U")];
    run(&mut s, "shape.duplicate", json!({"page": 1, "ids": both}));
    let (_, answer) = save(&mut s, &dir, "copies.bpmn");
    assert_eq!(settings_classes(&answer), [class("written", 1), class("names", 2)]);
}

/// An id that stands in a setting is taken, so that a new step gets another.
#[test]
fn bpmnkeep_v13_an_id_in_a_setting_is_not_given_to_a_new_step() {
    let dir = Dir::new();
    let task = |inside: &str| process_of(&format!(r#"<task id="T" name="Pay">{inside}</task>"#));
    let (mut s, _) = told(&dir, &task(""));
    let new = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    let id = format!("activity_1_{new}");
    let (plain, _) = save(&mut s, &dir, "plain.bpmn");
    assert!(plain.contains(&format!(r#"id="{id}""#)), "{plain}");

    let (mut s, _) = told(&dir, &task(&format!(r#"<extensionElements><acme:x id="{id}"/></extensionElements>"#)));
    assert_eq!(drop_shape(&mut s, "bpmn.task", 6.0, 4.0), new);
    let (file, _) = save(&mut s, &dir, "out.bpmn");
    assert!(file.contains(&format!(r#"id="{id}_1""#)), "{file}");
}

#[test]
fn bpmnkeep_v17_a_save_of_a_drawing_without_its_entries_says_who_had_them() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, FILE);
    s.edit("test: no data", |doc| {
        assert!(doc.set_diacraft_child_as_given("bpmn_settings", None));
        Ok(())
    })
    .unwrap();
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(settings_classes(&answer), [class("missing", 4)]);
    let named = cases(&answer, "missing");
    assert_eq!(named.len(), 4, "{named:?}");
    assert_eq!(named[..2], ["the drawing".to_owned(), "Page-1".to_owned()]);
    assert!(named.contains(&"Pay".to_owned()), "{named:?}");
    assert!(!file.contains("acme") && !file.contains("beta"), "{file}");
}

#[test]
fn bpmnkeep_v21_the_color_of_the_drawing_wins_over_a_color_that_is_a_setting() {
    let dir = Dir::new();
    let colored = r##"<bpmndi:BPMNShape id="T_1" bpmnElement="T" color:background-color="#ffcc00" color:border-color="red" beta:fill="#ffcc00">"##;
    let file = FILE
        .replace(r##"<bpmndi:BPMNShape id="T_1" bpmnElement="T" beta:tint="#abc">"##, colored)
        .replace("xmlns:acme=", r#"xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0" xmlns:acme="#);
    let (mut s, _) = told(&dir, &file);
    let [_, task, _] = shapes(doc(&s), ["S", "T", "F"]);
    let (written, _) = save(&mut s, &dir, "out.bpmn");
    let shape = line(&written, r#"bpmnElement="T""#);
    for said in [r##"color:background-color="#ffcc00""##, r#"color:border-color="red""#, r##"beta:fill="#ffcc00""##] {
        assert_eq!(shape.matches(said).count(), 1, "{said}: {shape}");
    }

    // The task is a group, and the color of its line is that of the member that draws its outline.
    run(&mut s, "shape.format", json!({"ids": [task], "line": "#003366"}));
    let (written, _) = save(&mut s, &dir, "drawn.bpmn");
    let shape = line(&written, r#"bpmnElement="T""#);
    assert_eq!(shape.matches("color:border-color=").count(), 1, "{shape}");
    assert!(shape.contains(r##"color:border-color="#003366""##) && shape.contains(r##"beta:fill="#ffcc00""##), "{shape}");
}

#[test]
fn two_pages_that_show_one_step_both_write_its_settings() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, FILE);
    run(&mut s, "page.duplicate", json!({"id": 1}));
    let (file, _) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(file.matches(r#"acme:topic="pay""#).count(), 2, "{file}");
}

#[test]
fn a_resource_that_nobody_names_has_its_settings_in_the_file_and_a_part_without_a_place_is_counted() {
    let dir = Dir::new();
    let (mut s, _) = with_every_holder();
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(line(&file, "<bpmn:definitions").contains(r#"acme:topic="d""#), "{file}");
    assert!(line(&file, "<bpmn:resource ").contains(r#"acme:topic="r""#), "{file}");
    assert!(line(&file, "<bpmn:task ").contains(r#"acme:topic="t""#), "{file}");
    // A page has no element of its own for them, and `definitions` has no place for elements.
    assert!(!file.contains(r#"acme:topic="p""#) && !file.contains("s3cret d"), "{file}");
    assert_eq!(settings_classes(&answer), [class("written", 1), class("left_out", 2)]);
    assert_eq!(cases(&answer, "left_out"), ["the drawing", "Page-1"]);
    assert!(!answer.to_string().contains(SECRET), "{answer}");
}

#[test]
fn the_settings_of_the_process_of_an_empty_pool_are_counted_and_not_written() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let pool = drop_shape(&mut s, "bpmn.pool", 4.25, 2.0);
    drop_shape(&mut s, "bpmn.task", 3.0, 8.0);
    hold_text(
        &mut s,
        r#"<entry xmlns="urn:app.diacraft:extension" key="q"><part of="process"><attributes xmlns:acme="urn:example:acme" acme:q="1"/></part></entry>"#,
    );
    name(&mut s, pool, "q");
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(!file.contains("acme:q"), "{file}");
    assert_eq!(settings_classes(&answer), [class("left_out", 1)]);
}

#[test]
fn an_export_of_one_page_neither_holds_nor_counts_the_settings_of_the_other() {
    let dir = Dir::new();
    let (mut s, _) = with_a_task();
    let second = number(&run(&mut s, "page.add", json!({"name": "Second"}))["id"]);
    run(&mut s, "shape.drop", json!({"page": second, "master": "bpmn.task", "x": 3, "y": 4}));
    hold(&mut s, &["t", "u"]);
    s.edit("test: a row", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(1).unwrap());
        put(&mut Arc::make_mut(page.shapes.get_mut(0).unwrap()).sheet, ROW, "u");
        Ok(())
    })
    .unwrap();
    let answer = run(&mut s, "file.export", json!({"path": dir.path("one.bpmn"), "page": 1}));
    let file = String::from_utf8(dir.read("one.bpmn")).unwrap();
    assert!(file.contains(r#"acme:topic="t""#) && !file.contains(r#"acme:topic="u""#), "{file}");
    assert_eq!(settings_classes(&answer), [class("written", 1)]);
}

#[test]
fn an_export_without_details_has_no_setting_and_says_nothing_of_them() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, FILE);
    let answer = run(&mut s, "file.export", json!({"path": dir.path("bare.bpmn"), "details": false}));
    let file = String::from_utf8(dir.read("bare.bpmn")).unwrap();
    assert!(!file.contains("acme") && !file.contains("beta") && !file.contains(SECRET), "{file}");
    assert_eq!(settings_classes(&answer), []);
}
