//! The shift of a diagram's places follows the place as the writer rounds it to thousandths.

use std::sync::Arc;

use diacraft_bpmn::write::Ids;
use diacraft_bpmn::write::model::{
    Bounds, Common, Diagram, File, Key, Look, Node, NodeKind, Page, Plane, Process, Repeats, Scope, Shape, Task, Text, Work,
};
use diacraft_container::xml::{El, parse};

use super::*;

/// A diagram whose least place on both axes is `least`.
fn diagram_at(least: f64) -> Diagram {
    let key = Key::Shape { page: 1, shape: 1 };
    Diagram {
        name: Text::from("Page-1"),
        documentation: Text::default(),
        resolution: 96.0,
        page: Bounds { x: least, y: least, width: 800.0, height: 600.0 },
        shapes: vec![Shape {
            of: key,
            bounds: Bounds { x: least, y: least, width: 80.0, height: 60.0 },
            is_horizontal: None,
            is_expanded: None,
            has_marker: None,
            label: None,
            look: Look::default(),
        }],
        edges: Vec::new(),
    }
}

/// A file of one page whose task is drawn as `diagram` says.
fn file_of(diagram: Diagram) -> File {
    let common = |key: Key| Common {
        key,
        name: Text::default(),
        documentation: Text::default(),
        categories: Vec::new(),
        rows: Vec::new(),
        settings: Arc::default(),
    };
    let node = Node {
        common: common(Key::Shape { page: 1, shape: 1 }),
        kind: NodeKind::Activity { work: Work::Task { task: Task::Plain, script: Text::default() }, repeats: Repeats::No, is_compensation: false },
        roles: Vec::new(),
        default: None,
        inputs: Vec::new(),
        outputs: Vec::new(),
    };
    let process = Process {
        common: common(Key::PageProcess(1)),
        is_public: None,
        content: Scope { nodes: vec![node], ..Scope::default() },
        page_rows: Vec::new(),
    };
    let page = Page { page: 1, plane: Plane::Process, collaboration: None, processes: vec![process], diagram, settings: Arc::default() };
    File { version: Text::from("0.3.1"), pages: vec![page], ..File::default() }
}

/// The text of the file of `diagram`.
fn written(diagram: Diagram) -> String {
    let file = file_of(diagram);
    let written = diacraft_bpmn::write(&file, &Ids::of(&file), None).unwrap();
    String::from_utf8(written.bytes).unwrap()
}

/// The attributes of `el` and its descendants whose values are numbers below zero.
fn negative_numbers(el: &El, found: &mut Vec<String>) {
    for (name, value) in &el.attrs {
        if value.strip_prefix('-').is_some_and(|rest| rest.parse::<f64>().is_ok()) {
            found.push(format!("{name}={value}"));
        }
    }
    for child in el.elements() {
        negative_numbers(child, found);
    }
}

/// The least places -17952.0, -17952.0001 and -17951.9999 round to -17952, -17952.4 rounds to -17952.4, and -0.0004 rounds to 0.
#[test]
fn the_shift_follows_the_least_place_as_the_file_rounds_it() {
    for (least, shift) in
        [(-17952.0, 17952.0), (-17952.0001, 17952.0), (-17951.9999, 17952.0), (-17952.4, 17953.0), (-0.0004, 0.0), (0.0, 0.0), (5.0, 0.0)]
    {
        let mut diagram = diagram_at(least);
        settle(&mut diagram);
        assert_eq!(diagram.page.x, least + shift, "least {least}");
        assert_eq!(diagram.page.y, least + shift, "least {least}");
    }
}

/// With a least place of -17952.0004 the shift leaves less than half a thousandth below zero, written as 0 with no minus sign.
#[test]
fn a_place_a_hair_below_zero_is_written_as_zero_without_a_minus_sign() {
    let mut diagram = diagram_at(-17952.0004);
    settle(&mut diagram);
    let text = written(diagram);
    let root = parse(text.as_bytes()).unwrap();
    let mut found = Vec::new();
    negative_numbers(&root, &mut found);
    assert!(found.is_empty(), "{found:?}\n{text}");
    assert!(text.contains("diacraft:pageX=\"0\""), "{text}");
    assert!(text.contains("<dc:Bounds x=\"0\" y=\"0\" width=\"80\" height=\"60\"/>"), "{text}");
}
