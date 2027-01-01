//! Each mark of a dialect, alone.

use super::*;
use crate::Limits;

fn detected(text: &str) -> Dialect {
    detect(text, &mut Ledger::new(&Limits::default()))
}

#[test]
fn each_mark_tells_its_dialect() {
    let marks: [(Dialect, &[&str]); 5] = [
        (
            Dialect::PostgreSql,
            &[
                "AS $$ x $$",
                "$a_1$",
                "'x'::text",
                "COPY t (a) FROM stdin;",
                "SET a;\n\\x",
                "ALTER TABLE ONLY t",
                "(a serial)",
                "(a int, \"b\" BIGSERIAL)",
                "ADD a smallserial",
            ],
        ),
        (Dialect::MySql, &["`a`", "a AUTO_INCREMENT", "ENGINE = x", "delimiter ;;", "/*!50001 x */", "/*M! x */"]),
        (Dialect::Sqlite, &["AUTOINCREMENT", "WITHOUT ROWID", "x; PRAGMA a", ".tables"]),
        (
            Dialect::SqlServer,
            &[
                "x\nGO\ny",
                "x\n go -- z",
                "CREATE TABLE [a]",
                "ALTER TABLE [a]",
                "IDENTITY(1,1)",
                "NONCLUSTERED",
                "SET QUOTED_IDENTIFIER ON",
                "sp_addextendedproperty",
                "[sp_addextendedproperty]",
                "([a] [nvarchar](3))",
            ],
        ),
        (Dialect::Oracle, &["VARCHAR2(3)", "(a NUMBER)", "MODIFY a number(3)", "x\n/\ny", "q'[a]'"]),
    ];
    for (dialect, scripts) in marks {
        for script in scripts {
            assert_eq!(detected(script), dialect, "{script}");
        }
    }
}

#[test]
fn what_only_looks_like_a_mark_tells_nothing() {
    let scripts = [
        "",
        "'`a`'",
        "-- `a`",
        "\"AUTO_INCREMENT\"",
        "a : : b",
        "$1 $a",
        "(serial int)",
        "number NUMBER",
        "a / b\n/ c",
        "x PRAGMA",
        "SELECT a\n.b",
        "a\n\\b",
        "GO home",
        "TABLE [a]",
        "FROM stdin",
    ];
    for script in scripts {
        assert_eq!(detected(script), Dialect::Other, "{script}");
    }
}

#[test]
fn the_dialect_with_the_most_marks_is_taken_and_none_of_two_equal_ones() {
    assert_eq!(detected("`a` `b` `c`; PRAGMA a; WITHOUT ROWID"), Dialect::Sqlite, "a mark counts once");
    assert_eq!(detected("`a`; PRAGMA a"), Dialect::Other);
    let late = format!("{}`a`", " ".repeat(LOOKED_AT));
    assert_eq!(detected(&late), Dialect::Other);
    assert_eq!(detected(&late[1..]), Dialect::Other, "the name is not whole in the part that is looked at");
}
