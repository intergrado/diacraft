//! Each refusal, with its line and words.

use super::{ErrorKind, read_sequence, refused};

#[test]
fn a_statement_outside_the_syntax_is_refused_on_its_line_with_what_was_expected() {
    for (body, line, words) in [
        ("stateX", 2, "arrow"),
        ("A->>B: x\n\nfoo bar: y", 4, "arrow"),
        ("->>B: x", 2, "participant"),
        ("A->>: x", 2, "participant"),
        ("A->>B", 2, "colon"),
        ("A+->>B: x", 2, "id"),
        ("A->>B/C: x", 2, "id"),
        ("A->>B[1]: x", 2, "id"),
        ("A<->>B: x", 2, "id"),
        ("participant A<B", 2, "id"),
        ("participant", 2, "participant"),
        ("participant A B:", 2, "end of the statement"),
        ("participant A @x", 2, "end of the statement"),
        ("create A", 2, "participant or actor"),
        ("A->>B: x\ncreate participant A\nB->>A: y", 3, "new"),
        ("create participant C\nA->>B: x", 2, "create"),
        ("create participant C", 2, "create"),
        ("destroy C\nA->>B: x", 2, "destroy"),
        ("A->>C: x\ndestroy C", 3, "destroy"),
        ("activate", 2, "participant"),
        ("deactivate A", 2, "no activation"),
        ("A->>-B: x", 2, "no activation"),
        ("activate A\ndeactivate A\ndeactivate A", 4, "no activation"),
        ("note A: x", 2, "left of"),
        ("note left A: x", 2, "of"),
        ("note left of A,B: x", 2, "one participant"),
        ("note over A,B,C: x", 2, "participants"),
        ("note over A", 2, "colon"),
        ("note over : x", 2, "participant"),
        ("end", 2, "closes nothing"),
        ("loop a\nend\nend", 4, "closes nothing"),
        ("else b", 2, "alt"),
        ("loop a\nelse b\nend", 3, "alt"),
        ("alt a\nand b\nend", 3, "par"),
        ("par a\noption b\nend", 3, "critical"),
        ("loop\nend x", 3, "end of the statement"),
        ("loop a\nloop b\nend", 2, "not closed"),
        ("rect red\nA->>B: x", 2, "not closed"),
        ("box B\nparticipant A", 2, "not closed"),
        ("box B\nnote over A: x\nend", 3, "participant lines"),
        ("box B\nbox C\nend\nend", 3, "participant lines"),
        ("box B\nparticipant A\nend\nbox C\nparticipant A\nend", 6, "one box"),
        ("accTitle Big", 2, "colon"),
        ("accDescr big", 2, "colon"),
        ("accDescr { open", 2, "not closed"),
        ("link A docs", 2, "colon"),
        ("A->>B: x\nautonumber nine", 3, "number"),
    ] {
        let error = refused(body);
        assert_eq!((error.kind.clone(), error.line), (ErrorKind::Syntax, Some(line)), "{body}: {error}");
        assert!(error.words.contains(words), "{body}: {error}");
    }
}

#[test]
fn another_diagram_and_no_diagram_are_refused_by_what_they_are() {
    for (text, kind) in [
        ("flowchart LR\nA-->B", ErrorKind::OtherDiagram("flowchart".to_owned())),
        ("graph of sales", ErrorKind::OtherDiagram("flowchart".to_owned())),
        ("classDiagram\nclass A", ErrorKind::OtherDiagram("classDiagram".to_owned())),
        ("gantt", ErrorKind::OtherDiagram("gantt".to_owned())),
        ("", ErrorKind::NotADiagram),
        ("# Title", ErrorKind::NotADiagram),
    ] {
        assert_eq!(read_sequence(text.as_bytes()).unwrap_err().kind, kind, "{text}");
    }
    let not_text = read_sequence(b"sequenceDiagram\nA->>B: \xff").unwrap_err();
    assert_eq!((not_text.kind, not_text.line), (ErrorKind::NotText, None));
}
