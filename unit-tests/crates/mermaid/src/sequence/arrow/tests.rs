use super::{ARROWS, find, starting};
use crate::sequence::{Head, Line};

#[test]
fn the_table_has_26_arrows_each_written_another_way() {
    let mut written: Vec<&str> = ARROWS.iter().map(|arrow| arrow.written).collect();
    written.sort_unstable();
    written.dedup();
    assert_eq!(written.len(), 26);
}

/// Each row of the table, with the line it draws and whether it is approximate.
#[test]
fn every_arrow_draws_its_row() {
    use Head::{Cross, Filled, None as Bare, Open};
    use Line::{Call, Reply, Signal};
    let rows: [(&str, Line, Head, Head, bool); 26] = [
        ("->>", Call, Bare, Filled, false),
        ("-->>", Reply, Bare, Open, false),
        ("->", Call, Bare, Bare, false),
        ("-->", Reply, Bare, Bare, false),
        ("-)", Signal, Bare, Open, false),
        ("--)", Reply, Bare, Open, false),
        ("-x", Call, Bare, Cross, true),
        ("--x", Reply, Bare, Cross, true),
        ("<<->>", Call, Filled, Filled, false),
        ("<<-->>", Reply, Open, Open, false),
        (r"-|\", Call, Bare, Filled, true),
        ("-|/", Call, Bare, Filled, true),
        (r"-\\", Signal, Bare, Open, true),
        ("-//", Signal, Bare, Open, true),
        ("/|-", Call, Filled, Bare, true),
        (r"\|-", Call, Filled, Bare, true),
        ("//-", Signal, Open, Bare, true),
        (r"\\-", Signal, Open, Bare, true),
        (r"--|\", Reply, Bare, Open, true),
        ("--|/", Reply, Bare, Open, true),
        (r"--\\", Reply, Bare, Open, true),
        ("--//", Reply, Bare, Open, true),
        ("/|--", Reply, Open, Bare, true),
        (r"\|--", Reply, Open, Bare, true),
        ("//--", Reply, Open, Bare, true),
        (r"\\--", Reply, Open, Bare, true),
    ];
    for (written, line, begin, end, is_approximate) in rows {
        let arrow = starting(written.as_bytes()).unwrap_or_else(|| panic!("{written} is no arrow"));
        assert_eq!((arrow.written, arrow.line, arrow.begin, arrow.end, arrow.is_approximate), (written, line, begin, end, is_approximate));
        let text = format!("A{written}B");
        let found = find(&text).map(|(at, arrow)| (at, arrow.written));
        assert_eq!(found, Some((1, written)), "{text}");
    }
}

/// An id ends where an arrow starts, and the longest arrow of the table at that place is taken.
#[test]
fn an_id_ends_where_the_first_arrow_starts() {
    for (text, id, written) in [
        ("A-B->>C", "A-B", "->>"),
        ("B-->>-xA", "B", "-->>"),
        ("A-xB", "A", "-x"),
        (r"A--|\B", "A", r"--|\"),
        ("A-)B", "A", "-)"),
        ("Alice Smith->>Bob", "Alice Smith", "->>"),
        ("A<<->>B", "A", "<<->>"),
        (r"A\\-B", "A", r"\\-"),
    ] {
        let (at, arrow) = find(text).unwrap_or_else(|| panic!("{text} holds no arrow"));
        assert_eq!((&text[..at], arrow.written), (id, written), "{text}");
    }
}

#[test]
fn a_text_with_no_arrow_has_none() {
    for text in ["", "A - B", "A--", "a-b", "x<y", r"a\b", "<<", "--", "é-è"] {
        assert!(find(text).is_none(), "{text}");
    }
}
