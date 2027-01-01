//! Where each statement ends, and what it is.

use super::*;
use crate::Limits;

/// The statements of `text`, each as what it is, how it ended and the words of it that are kept.
fn statements(dialect: Dialect, text: &str) -> Vec<(What, Ending, String)> {
    let source = Source { text, dialect };
    let mut ledger = Ledger::new(&Limits::default());
    let mut splitter = Splitter::new(source, 40);
    let mut found = Vec::new();
    while let Some(statement) = splitter.next(&mut ledger).unwrap() {
        let words: Vec<&str> = splitter.tokens().iter().map(|token| source.raw(token)).collect();
        found.push((statement.what, statement.ending, words.join(" ")));
    }
    found
}

fn whats(dialect: Dialect, text: &str) -> Vec<What> {
    statements(dialect, text).into_iter().map(|(what, ..)| what).collect()
}

#[test]
fn the_first_words_say_what_a_statement_is() {
    let expected = [
        ("CREATE OR REPLACE GLOBAL TEMPORARY TABLE t", What::Table),
        ("ALTER ONLINE IGNORE TABLE t", What::Alter),
        ("ALTER INDEX i", What::Other),
        ("CREATE UNIQUE CLUSTERED INDEX i", What::UniqueIndex),
        ("CREATE BITMAP INDEX i", What::Index),
        ("COMMENT ON COLUMN t.c IS 'x'", What::Comment),
        ("COMMENT ON VIEW v IS 'x'", What::Other),
        ("EXEC [sys] . sp_addextendedproperty 'x'", What::Property),
        ("EXECUTE sp_help", What::Other),
        ("DROP TABLE t", What::DropTable),
        ("DROP VIEW v", What::Other),
        ("USE a", What::Use),
        ("REPLACE INTO t VALUES (1)", What::Insert),
        ("COPY t FROM stdin", What::Copy),
        ("CREATE ALGORITHM = UNDEFINED DEFINER = `a`@`b` SQL SECURITY DEFINER VIEW v AS SELECT 1", What::View),
        ("CREATE DEFINER = a@b PROCEDURE p() SELECT 1", What::Routine),
        ("CREATE TYPE BODY b", What::Routine),
        ("CREATE TYPE b AS TABLE", What::Other),
        ("CREATE DATABASE TRIGGER", What::Other),
        ("CREATE UNLOGGED FUNCTION f", What::Other),
        ("CREATE PUBLICATION p FOR TABLE t", What::Other),
        ("CREATE", What::Other),
        ("WITH x AS (SELECT 1) SELECT 1", What::Other),
    ];
    for (text, what) in expected {
        assert_eq!(whats(Dialect::Other, text), [what], "{text}");
    }
    assert_eq!(whats(Dialect::Oracle, "DECLARE x; BEGIN y; END;\n/\nUSE a"), [What::Routine, What::Use]);
    assert_eq!(whats(Dialect::Other, &format!("CREATE {}TABLE t", "a ".repeat(100))), [What::Other]);
}

#[test]
fn the_blocks_of_a_routine_are_counted() {
    let routine = |body: &str| whats(Dialect::Other, &format!("CREATE TRIGGER t {body}; USE a"));
    let whole = [What::Routine, What::Use];
    assert_eq!(routine("EXECUTE f()"), whole);
    assert_eq!(routine("BEGIN a; IF b THEN c; END IF; LOOP d; END LOOP; END"), whole);
    assert_eq!(routine("BEGIN CASE a WHEN b THEN c; END CASE; x = CASE WHEN 1 THEN 2 END; END"), whole);
    assert_eq!(routine("BEGIN NEW.begin = OLD.case; END"), whole);
    assert_eq!(routine("BEGIN a; END WHILE"), [What::Routine], "nothing closes the block");
    assert_eq!(routine("END IF"), whole, "an end with nothing open closes nothing");
}

#[test]
fn a_statement_ends_as_its_ending_says() {
    let endings = |dialect, text| statements(dialect, text).into_iter().map(|(_, ending, words)| (ending, words)).collect::<Vec<_>>();
    let a = || (Ending::Whole, "USE a".to_owned());
    assert_eq!(
        endings(Dialect::Other, "USE (\nCREATE TABLE t; USE a"),
        [(Ending::Interrupted, "USE (".to_owned()), (Ending::Whole, "CREATE TABLE t".to_owned()), a()]
    );
    assert_eq!(endings(Dialect::Other, "USE b 'c\nUSE a"), [(Ending::Broken, "USE b".to_owned()), a()]);
    let long = format!("USE {};USE a", "b ".repeat(50));
    assert_eq!(endings(Dialect::Other, &long), [(Ending::TooLong, format!("USE {}", ["b"; 39].join(" "))), a()]);
    assert_eq!(endings(Dialect::Other, "USE b\nALTER x\nUSE a\nGO\nUSE a")[1..], [a()], "an ALTER of no table starts no statement");
}
