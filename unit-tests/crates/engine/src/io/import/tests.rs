use super::*;

fn card(name: &str) -> Vec<String> {
    words(&Imported { name: name.to_owned(), notes: Vec::new(), routed: 0, left_unrouted: 0 })
}

#[test]
fn the_import_card_of_dot_and_graphml_says_the_file_stays_as_it_is() {
    let read_only = card("a.bpmn")[0].clone();
    for name in ["graph.dot", "graph.gv", "graph.graphml", "graph.GRAPHML"] {
        let said = card(name);
        assert_eq!(said.len(), 1, "{name}: {said:?}");
        assert_eq!(said[0], read_only.replace("a.bpmn", name), "{name}");
        assert!(!said[0].contains("replaces"), "{name}: {}", said[0]);
    }
}

/// Every class of every table, with 1 and 2 and with and without names, says what it said before its words became two whole sentences each: `every_note.tsv` holds those
/// sentences as the tables of the base said them, and for a class that has been given other words since, those.
#[test]
fn every_note_of_an_open_says_what_it_said() {
    let mut seen = 0;
    for line in include_str!("every_note.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [kind, class, count, named, expected] = fields[..] else { panic!("a line of five fields: {line}") };
        let count: u64 = count.parse().unwrap();
        let cases = if named == "1" { vec!["alpha".to_owned(), "beta (x)".to_owned()] } else { Vec::new() };
        let note = Note { class: class.to_owned(), count, cases, libraries: Vec::new() };
        assert_eq!(said(kind, note).as_deref(), Some(expected), "{kind} {class} {count} {named}");
        seen += 1;
    }
    assert!(seen > 1300, "{seen}");
}

/// What the table of `kind` says of `note`.
fn said(kind: &str, note: Note) -> Option<String> {
    let whole = |parts: Option<SentenceParts>| parts.map(|parts| parts.whole());
    match kind {
        "drawio" => what_changed(&Imported { name: String::new(), notes: vec![note], routed: 0, left_unrouted: 0 }).pop(),
        "legacy" => whole(crate::legacyxmlfile::words::parts(&note)),
        "scene" => whole(crate::scenejsonfile::words::parts(&note)),
        "dot" => whole(crate::dotfile::words::parts(&note)),
        "graphml" => whole(crate::graphmlfile::words::parts(&note)),
        "mermaid" => whole(crate::mermaidfile::words::parts(&note)),
        "bpmn" | "xpdl" => whole(crate::bpmnfile::words::parts(&note)),
        "check" => crate::check::Class::of_id(&note.class).map(|class| class.words(note.count)),
        _ => written_words(kind, note),
    }
}

/// What a write says of `note`, the last of its sentences.
fn written_words(kind: &str, note: Note) -> Option<String> {
    let written = crate::drawiofile::written::Written {
        name: "a".to_owned(),
        pages: 1,
        scene: kind == "written-scene" || kind == "written-copy",
        mermaid: kind == "written-mermaid",
        bpmn_details: (kind == "written-bpmn").then_some(true),
        notes: vec![note],
    };
    if kind == "written-copy" { crate::drawiofile::written::copied_words(&written).pop() } else { crate::drawiofile::written::words(&written).pop() }
}
