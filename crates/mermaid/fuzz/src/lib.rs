//! The law of the Mermaid reader and writer for any bytes. The crate's tests include this file (`integration-tests/crates/mermaid/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the case count is bounded and fits in a u64"
)]

pub mod class_recipe;
pub mod recipe;
pub mod sequence_recipe;

use diacraft_mermaid::{
    CASES_KEPT, ClassDiagram, Dress, Error, ErrorKind, Flowchart, Form, Item, Join, MAX_ALL_MEMBERS, MAX_ANNOTATIONS, MAX_CLASS_MEMBERS,
    MAX_DIAGRAM_CLASSES, MAX_LABEL_CHARS, MAX_LINKS, MAX_MESSAGES, MAX_NAMESPACES, MAX_NODES, MAX_NOTES, MAX_PARTICIPANTS, MAX_RELATIONS,
    MAX_REMARKS, NotePlace, Notes, Page, Sequence, Step, has_header, is_plain_id, kind_of, read, read_class, read_sequence, write,
};

/// Most characters that a message's number adds to its label.
const NUMBER_CHARS: usize = 32;

/// Reads the texts `data` stands for as every type of diagram: the bytes themselves, their words as a text, and their words as the statements of a flowchart, of a sequence diagram and of a
/// class diagram.
pub fn exercise(data: &[u8]) {
    let texts = [
        data.to_vec(),
        recipe::spelled(data),
        recipe::chart(data),
        sequence_recipe::spelled(data),
        sequence_recipe::sequence(data),
        class_recipe::spelled(data),
        class_recipe::diagram(data),
    ];
    for text in texts {
        check(&text);
        check_sequence(&text);
        check_class(&text);
    }
}

/// What holds for every text: it is read the same twice, a refusal is in words with the line where it has one, and a flowchart is inside the limits with nothing in it that a drawing cannot hold.
fn check(bytes: &[u8]) {
    let found = read(bytes);
    assert_eq!(found, read(bytes), "the same bytes are read the same");
    let is_headed = std::str::from_utf8(bytes).is_ok_and(has_header);
    match found {
        Ok(chart) => {
            assert!(is_headed, "a text that is read is claimed for a flowchart");
            check_chart(&chart);
            check_written(&chart);
        }
        Err(error) => check_refusal(bytes, &error),
    }
}

/// A refusal is in words, with a line of the text where it has one.
fn check_refusal(bytes: &[u8], error: &Error) {
    assert!(!error.words.is_empty() && error.line != Some(0), "{error}");
    let is_syntax = error.kind == ErrorKind::Syntax;
    assert_eq!(error.line.is_some(), is_syntax, "{error}");
    let lines = bytes.iter().filter(|byte| matches!(byte, b'\n' | b'\r')).count();
    assert!(error.line.unwrap_or(1) <= lines + 1, "{error}");
}

/// What holds for every text read as a sequence diagram: it is read the same twice, a refusal is in words, and a diagram is inside the limits with every place inside its list.
fn check_sequence(bytes: &[u8]) {
    // Any text may be tried for a paste, whatever it holds.
    if let Ok(text) = std::str::from_utf8(bytes) {
        assert_eq!(kind_of(text), kind_of(text));
    }
    let found = read_sequence(bytes);
    assert_eq!(found, read_sequence(bytes), "the same bytes are read the same");
    match found {
        Ok(sequence) => {
            check_participants(&sequence);
            check_steps(&sequence);
            check_notes(&sequence.notes);
            sequence.heading.iter().chain(&sequence.title).chain(&sequence.description).for_each(|text| check_text(text));
        }
        Err(error) => check_refusal(bytes, &error),
    }
}

/// What holds for every text read as a class diagram: it is read the same twice, a refusal is in words, and a diagram is inside the limits with every place inside its list.
fn check_class(bytes: &[u8]) {
    let found = read_class(bytes);
    assert_eq!(found, read_class(bytes), "the same bytes are read the same");
    match found {
        Ok(diagram) => {
            check_classes(&diagram);
            check_rest(&diagram);
            check_notes(&diagram.notes);
            diagram.title.iter().chain(&diagram.description).for_each(|text| check_text(text));
        }
        Err(error) => check_refusal(bytes, &error),
    }
}

fn check_classes(diagram: &ClassDiagram) {
    assert!(diagram.classes.len() <= MAX_DIAGRAM_CLASSES);
    let mut members = 0;
    for class in &diagram.classes {
        assert!(!class.name.is_empty());
        check_text(&class.label);
        assert!(class.keywords.len() <= MAX_ANNOTATIONS);
        class.keywords.iter().for_each(|word| check_text(word));
        assert!(class.attributes.len() + class.methods.len() <= MAX_CLASS_MEMBERS);
        for member in class.attributes.iter().chain(&class.methods) {
            check_text(&member.text);
            assert!(!(member.is_static && member.is_abstract));
            members += 1;
        }
        assert!(class.namespace.is_none_or(|place| place < diagram.namespaces.len()));
        assert!(class.styles.iter().all(|style| *style < diagram.styles.len()));
    }
    assert!(members <= MAX_ALL_MEMBERS);
}

fn check_rest(diagram: &ClassDiagram) {
    assert!(diagram.relations.len() <= MAX_RELATIONS && diagram.remarks.len() <= MAX_REMARKS && diagram.namespaces.len() <= MAX_NAMESPACES);
    for relation in &diagram.relations {
        assert!(relation.left.class < diagram.classes.len() && relation.right.class < diagram.classes.len());
        check_text(&relation.label);
        check_text(&relation.left.count);
        check_text(&relation.right.count);
    }
    for (place, namespace) in diagram.namespaces.iter().enumerate() {
        assert!(namespace.parent.is_none_or(|parent| parent < place), "a parent comes before its children");
        check_text(&namespace.label);
    }
    for remark in &diagram.remarks {
        check_text(&remark.text);
        assert!(remark.class.is_none_or(|class| class < diagram.classes.len()) && !(remark.is_lost && remark.class.is_some()));
    }
    for style in &diagram.styles {
        for points in [style.stroke_width, style.letters].into_iter().flatten() {
            assert!(points.is_finite() && (0.0..=1_000.0).contains(&points));
        }
    }
}

fn check_participants(sequence: &Sequence) {
    assert!(sequence.participants.len() <= MAX_PARTICIPANTS);
    let mut ids: Vec<&str> = sequence.participants.iter().map(|participant| participant.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), sequence.participants.len(), "no two participants have one id");
    for participant in &sequence.participants {
        assert!(!participant.id.is_empty());
        check_text(&participant.label);
        assert!(participant.group.is_none_or(|group| group < sequence.groups.len()));
        for message in [participant.created_by, participant.destroyed_by].into_iter().flatten() {
            assert!(matches!(sequence.steps.get(message), Some(Step::Message(_))), "create and destroy point at messages");
        }
    }
    for group in &sequence.groups {
        check_text(&group.label);
        assert!(group.colour.as_ref().is_none_or(|colour| colour.len() <= 128));
    }
}

fn check_steps(sequence: &Sequence) {
    let inside = |place: usize| assert!(place < sequence.participants.len());
    let (mut depth, mut messages, mut notes) = (0_usize, 0, 0);
    for step in &sequence.steps {
        match step {
            Step::Message(message) => {
                inside(message.from);
                inside(message.to);
                messages += 1;
                assert!(message.label.chars().count() <= MAX_LABEL_CHARS + NUMBER_CHARS);
            }
            Step::Note(note) => {
                match note.place {
                    NotePlace::LeftOf(place) | NotePlace::RightOf(place) => inside(place),
                    NotePlace::Over(place, other) => {
                        inside(place);
                        other.into_iter().for_each(inside);
                    }
                }
                notes += 1;
                check_text(&note.label);
            }
            Step::Activate(place) | Step::Deactivate(place) => inside(*place),
            Step::Open { label, .. } => {
                depth += 1;
                check_text(label);
            }
            Step::Highlight(colour) => {
                depth += 1;
                assert!(colour.as_ref().is_none_or(|colour| colour.len() <= 128));
            }
            Step::Section(label) => {
                assert!(depth > 0, "a section stands in a block");
                check_text(label);
            }
            Step::Close => {
                assert!(depth > 0, "a block is closed only when one is open");
                depth -= 1;
            }
        }
    }
    assert_eq!(depth, 0, "every block is closed");
    assert!(messages <= MAX_MESSAGES && notes <= MAX_NOTES);
}

fn check_notes(notes: &Notes) {
    for (class, noted) in notes.iter() {
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= CASES_KEPT, "{class}: {noted:?}");
    }
}

fn check_chart(chart: &Flowchart) {
    assert!(chart.nodes.len() <= MAX_NODES && chart.links.len() <= MAX_LINKS);
    let mut ids: Vec<&str> = chart.nodes.iter().map(|node| node.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), chart.nodes.len(), "no two nodes have one id");
    for node in &chart.nodes {
        assert!(!node.id.is_empty() && node.id != "end" && !node.id.contains(char::is_whitespace));
        check_text(&node.label);
        assert!(node.styles.iter().all(|style| *style < chart.styles.len()));
    }
    for link in &chart.links {
        assert!(link.from < chart.nodes.len() && link.to < chart.nodes.len());
        assert!(link.begin.is_none() || link.begin == link.end, "the marks go together");
        check_text(&link.label);
        assert!(link.styles.iter().all(|style| *style < chart.styles.len()));
    }
    for style in &chart.styles {
        for points in [style.stroke_width, style.letters].into_iter().flatten() {
            assert!(points.is_finite() && (0.0..=1_000.0).contains(&points));
        }
    }
    chart.title.iter().chain(&chart.description).for_each(|text| check_text(text));
    check_notes(&chart.notes);
}

/// What is read is written and opens again: a page of its nodes and links, with the ids that a drawing's shapes get. The subgraphs are not in it. The writer reads its text back itself, so
/// a text that does not open as it is meant is a refusal of another kind than a limit.
fn check_written(chart: &Flowchart) {
    let items = chart.nodes.iter().enumerate().map(|(at, node)| Item {
        id: if is_plain_id(&node.id) { node.id.clone() } else { format!("n{at}") },
        label: node.label.clone(),
        parent: None,
        form: Form::Outline(node.outline),
        style: Dress::default(),
    });
    let links = chart.links.iter().map(|link| Join {
        from: link.from,
        to: link.to,
        stroke: link.stroke,
        begin: link.begin,
        end: link.end,
        label: link.label.to_string(),
        style: Dress::default(),
    });
    let page = Page {
        direction: chart.direction,
        title: chart.title.clone().unwrap_or_default(),
        description: chart.description.clone().unwrap_or_default(),
        items: items.collect(),
        links: links.collect(),
    };
    match write(&page) {
        Ok(text) => assert!(read(text.as_bytes()).is_ok(), "{text}"),
        Err(error) => assert_eq!(error.kind, ErrorKind::TooLarge, "{error}"),
    }
}

fn check_text(text: &str) {
    assert!(text.chars().count() <= MAX_LABEL_CHARS.max(1_024));
    assert!(!text.contains(|c: char| (c.is_control() && !matches!(c, '\n' | '\t')) || matches!(c, '\u{202a}'..='\u{202e}')));
}
