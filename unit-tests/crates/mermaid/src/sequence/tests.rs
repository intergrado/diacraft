//! The reader of a sequence diagram held to its test vectors as far as they end in values. The engine's tests hold the drawings.

mod edges;
mod limits;
mod refusals;

use crate::{Block, Error, ErrorKind, Head, Kind, Line, Message, NotePlace, Sequence, Step, kind_of, read_sequence};

/// The diagram of the header and `body`.
fn sequence(body: &str) -> Sequence {
    whole(&format!("sequenceDiagram\n{body}"))
}

fn whole(text: &str) -> Sequence {
    read_sequence(text.as_bytes()).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn refused(body: &str) -> Error {
    let text = format!("sequenceDiagram\n{body}");
    read_sequence(text.as_bytes()).map(|_| ()).expect_err(&text)
}

/// The count of `class` and its cases.
fn noted(sequence: &Sequence, class: &str) -> (u64, Vec<String>) {
    sequence.notes.get(class).map(|noted| (noted.count, noted.cases.clone())).unwrap_or_default()
}

fn messages(sequence: &Sequence) -> Vec<&Message> {
    sequence.steps.iter().filter_map(|step| if let Step::Message(message) = step { Some(message) } else { None }).collect()
}

fn texts(sequence: &Sequence) -> Vec<&str> {
    messages(sequence).iter().map(|message| message.label.as_str()).collect()
}

fn ids(sequence: &Sequence) -> Vec<&str> {
    sequence.participants.iter().map(|participant| participant.id.as_str()).collect()
}

#[test]
fn participants_stand_in_the_order_they_are_named_with_their_labels_and_kinds() {
    let found = sequence("participant Bob\nactor A as Alice<br>Smith\nBob->>A: Hi\nA->>Alice Jones: Hi");
    assert_eq!(ids(&found), ["Bob", "A", "Alice Jones"]);
    let actor = &found.participants[1];
    assert_eq!((actor.is_actor, actor.label.as_str()), (true, "Alice\nSmith"));
    assert!(!found.participants[0].is_actor && !found.participants[2].is_actor);
    assert_eq!(found.participants[2].label, "Alice Jones");
    assert_eq!(messages(&found).iter().map(|message| (message.from, message.to)).collect::<Vec<_>>(), [(0, 1), (1, 2)]);
}

#[test]
fn a_hash_that_starts_no_entity_code_begins_a_comment() {
    let error = read_sequence(b"sequencediagram\nA->>B: x").unwrap_err();
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(1)));
    assert!(error.words.contains("sequenceDiagram"), "{}", error.words);
    let found = sequence("PARTICIPANT A\nA->>A: item #5 more\nA->>A: a#59;b #9829;");
    assert_eq!(texts(&found), ["item", "a;b ♥"]);
    assert_eq!(ids(&found), ["A"]);
}

#[test]
fn each_of_the_first_ten_arrows_gives_its_line_and_ends() {
    let arrows = ["->>", "-->>", "->", "-->", "-)", "--)", "-x", "--x", "<<->>", "<<-->>"];
    let found = sequence(&arrows.map(|arrow| format!("A{arrow}B:x")).join("\n"));
    let code = |head: Head| match head {
        Head::None => 0,
        Head::Filled => 4,
        Head::Open => 3,
        Head::Cross => 23,
    };
    let ends: Vec<_> = messages(&found).iter().map(|message| (code(message.begin), code(message.end))).collect();
    assert_eq!(ends, [(0, 4), (0, 3), (0, 0), (0, 0), (0, 3), (0, 3), (0, 23), (0, 23), (4, 4), (3, 3)]);
    let is_dotted: Vec<_> = messages(&found).iter().map(|message| message.line == Line::Reply).collect();
    assert_eq!(is_dotted, [false, true, false, true, false, true, false, true, false, true]);
    assert_eq!(messages(&found)[4].line, Line::Signal);
    assert_eq!(noted(&found, "mermaid_arrow_approximated"), (2, vec!["-x".to_owned(), "--x".to_owned()]));
}

#[test]
fn half_heads_are_drawn_whole_and_counted() {
    let found = sequence("A-|\\B:x\nA--//B:x\nA/|-B:x");
    let drawn: Vec<_> = messages(&found).iter().map(|message| (message.line, message.begin, message.end)).collect();
    assert_eq!(drawn, [(Line::Call, Head::None, Head::Filled), (Line::Reply, Head::None, Head::Open), (Line::Call, Head::Filled, Head::None)]);
    assert_eq!(noted(&found, "mermaid_arrow_approximated").0, 3);
}

#[test]
fn autonumber_counts_every_message_and_shows_its_number_while_it_is_on() {
    let found = sequence("autonumber\nA->>B: x\nautonumber 10 5\nA->>B:\nautonumber off\nA->>B: y\nautonumber\nA->>B: z");
    assert_eq!(texts(&found), ["1. x", "10.", "y", "20. z"]);
    assert_eq!(texts(&sequence("autonumber 1 .1\nA->>B:\nA->>B:")), ["1.", "1.1."]);
}

#[test]
fn a_start_alone_puts_the_step_back_and_a_zero_changes_nothing() {
    let found = sequence("autonumber 5 10\nA->>B:\nautonumber 20\nA->>B:\nA->>B:\nautonumber 0 0\nA->>B:\nautonumber 0 2\nA->>B:\nA->>B:");
    assert_eq!(texts(&found), ["5.", "20.", "21.", "22.", "23.", "25."]);
    assert_eq!(texts(&sequence("autonumber 1.05 0.01\nA->>B:\nA->>B:")), ["1.05.", "1.06."]);
}

#[test]
fn a_number_past_the_most_is_refused_where_it_would_be_shown() {
    assert_eq!(texts(&sequence("autonumber 1000000000\nA->>B:")), ["1000000000."]);
    let error = refused("autonumber 1000000000\nA->>B:\nA->>B:");
    assert_eq!((error.kind, error.line), (ErrorKind::TooLarge, None));
    assert_eq!(refused("autonumber 1000000001").kind, ErrorKind::TooLarge);
    assert_eq!(refused("autonumber 99999999999999999999").kind, ErrorKind::TooLarge);
    for body in ["autonumber x", "autonumber -1", "autonumber 1.234", "autonumber 1 2 3", "autonumber 1.", "autonumber off 1"] {
        let error = refused(body);
        assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(2)), "{body}");
    }
}

#[test]
fn a_block_with_a_section_is_divided() {
    let found = sequence("par [one]\nA->>B: x\nand [two]\nA->>B: y\nend\ncritical c\nA->>B: x\nend");
    let opens: Vec<_> = found
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Open { block, label, is_divided } => Some((*block, label.as_str(), *is_divided)),
            _ => None,
        })
        .collect();
    assert_eq!(opens, [(Block::Parallel, "[one]", true), (Block::Critical, "c", false)]);
    assert!(found.steps.contains(&Step::Section("[two]".to_owned())));
    assert_eq!(found.steps.iter().filter(|step| **step == Step::Close).count(), 2);
    let error = refused("loop a\nelse b\nend");
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(3)));
}

#[test]
fn every_block_word_opens_its_block_and_is_divided_by_its_own_word() {
    for (word, block, section) in [
        ("loop", Block::Loop, None),
        ("opt", Block::Optional, None),
        ("break", Block::Break, None),
        ("alt", Block::Alternative, Some("else")),
        ("par", Block::Parallel, Some("and")),
        ("par_over", Block::Parallel, Some("and")),
        ("critical", Block::Critical, Some("option")),
    ] {
        let body = format!("{word} t\nend");
        let found = sequence(&body);
        assert_eq!(found.steps, [Step::Open { block, label: "t".to_owned(), is_divided: false }, Step::Close], "{word}");
        if let Some(section) = section {
            let found = sequence(&format!("{word} t\n{section} u\n{section}\nend"));
            assert_eq!(found.steps[0], Step::Open { block, label: "t".to_owned(), is_divided: true }, "{word}");
            assert_eq!(found.steps[1..], [Step::Section("u".to_owned()), Step::Section(String::new()), Step::Close], "{word}");
        }
    }
}

#[test]
fn create_and_destroy_mark_the_message_that_does_it() {
    let found = sequence("A->>B: 1\ncreate participant C\nA->>C: 2\ndestroy C\nA->>C: 3\nB->>A: 4");
    let created = &found.participants[2];
    assert_eq!((created.id.as_str(), created.created_by, created.destroyed_by), ("C", Some(1), Some(2)));
    assert_eq!(found.participants[0].created_by, None);
    let error = refused("create participant C\nA->>B: x");
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(2)));
}

#[test]
fn a_box_has_a_colour_and_a_title_and_holds_its_participants() {
    let found = sequence("box Aqua Group one\nparticipant A\nparticipant B\nend\nA->>B: x");
    assert_eq!(found.groups.len(), 1);
    assert_eq!((found.groups[0].label.as_str(), found.groups[0].colour.as_deref()), ("Group one", Some("Aqua")));
    assert_eq!(found.participants.iter().map(|participant| participant.group).collect::<Vec<_>>(), [Some(0), Some(0)]);
    for (header, colour, label) in [
        ("box transparent Aqua", None, "Aqua"),
        ("box rgb(33, 66, 99) Team", Some("rgb(33, 66, 99)"), "Team"),
        ("box hsla(0, 100%, 50%, 0.5)", Some("hsla(0, 100%, 50%, 0.5)"), ""),
        ("box Our team", None, "Our team"),
        ("box", None, ""),
    ] {
        let found = sequence(&format!("{header}\nend"));
        assert_eq!((found.groups[0].colour.as_deref(), found.groups[0].label.as_str()), (colour, label), "{header}");
    }
    let error = refused("box B\nparticipant A\nA->>B: x\nend");
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(4)));
}

#[test]
fn a_paste_claims_the_text_of_a_vector_and_refuses_a_message_with_no_colon() {
    assert_eq!(kind_of("sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye"), Some(Kind::Sequence));
    assert_eq!(kind_of("sequenceDiagram shows calls"), None);
    assert_eq!(kind_of("sequenceDiagram\nA->>B"), Some(Kind::Sequence));
    let error = refused("A->>B");
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(2)));
    assert!(error.words.contains("colon"), "{}", error.words);
}

#[test]
fn a_participant_type_and_a_menu_are_read_and_counted() {
    let found = sequence("participant D@{ \"type\": \"database\", \"alias\": \"Store\" }\nlink D: Docs @ https://example.com\nD->>D: x");
    assert_eq!((found.participants[0].label.as_str(), found.participants[0].is_actor), ("Store", false));
    assert_eq!(noted(&found, "mermaid_participant_type_ignored"), (1, vec!["database".to_owned()]));
    assert_eq!(noted(&found, "mermaid_click_ignored"), (1, vec!["D".to_owned()]));
    assert!(!format!("{found:?}").contains("example"));
}

#[test]
fn a_label_after_as_wins_over_the_alias_and_an_actor_type_draws_the_actor() {
    let found = sequence("participant A@{ \"type\": \"actor\", \"alias\": \"x\", \"colour\": 1 } as Ann\nactor B@{ type: queue }");
    let [ann, other] = &found.participants[..] else { panic!("two participants") };
    assert_eq!((ann.label.as_str(), ann.is_actor), ("Ann", true));
    assert_eq!((other.label.as_str(), other.is_actor), ("B", false));
    assert_eq!(noted(&found, "mermaid_metadata_ignored"), (1, vec!["colour".to_owned()]));
    assert_eq!(noted(&found, "mermaid_participant_type_ignored"), (1, vec!["queue".to_owned()]));
}

#[test]
fn a_wrap_prefix_is_taken_off_and_counted() {
    let found = sequence("A->>B:wrap: one<br>two\nNote over A:nowrap: n");
    assert_eq!(texts(&found), ["one\ntwo"]);
    assert_eq!(noted(&found, "mermaid_wrap_ignored"), (2, Vec::new()));
    let Some(Step::Note(note)) = found.steps.last() else { panic!("a note") };
    assert_eq!((&note.place, note.label.as_str()), (&NotePlace::Over(0, None), "n"));
}

#[test]
fn a_keyword_that_starts_a_message_is_that_statement() {
    let error = refused("loop->>A: x");
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(2)));
    assert!(error.words.contains("not closed"), "{}", error.words);
    for (body, line) in [("Note->>A: x", 2), ("end->>A: x", 2), ("participant->>A: x", 2)] {
        let error = refused(body);
        assert_eq!(error.line, Some(line), "{body}");
        assert!(error.words.contains("as"), "{body}: {}", error.words);
    }
    let error = refused("A->>B: x\nstateX");
    assert_eq!(error.line, Some(3));
    assert!(error.words.contains("arrow"), "{}", error.words);
}

#[test]
fn front_matter_configuration_is_counted_and_the_accessible_title_is_kept() {
    let found = whole("---\nconfig:\n  mirrorActors: false\n---\nsequenceDiagram\naccTitle: T\nA->>B: x");
    assert_eq!((found.title.as_deref(), found.heading.as_deref()), (Some("T"), None));
    assert_eq!(noted(&found, "mermaid_config_ignored"), (1, vec!["config".to_owned()]));
}
