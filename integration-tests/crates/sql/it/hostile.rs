//! Scripts made to hurt a reader: long, deep, many and never closed. Each ends in words or in tables, in steps bounded by its size.

use std::cell::Cell;
use std::fmt::Write as _;

use diacraft_sql::notes::class;
use diacraft_sql::{Dialect, Error, Limits, ReadOptions, Schema, Work, read, read_counted};

use crate::support::{names, noted, problems, rows, table};

/// Reads `script` within `limits` and holds the work to its size: at most `times` looks and bytes for each byte.
fn counted(dialect: Option<Dialect>, script: &str, limits: &Limits, times: u64) -> Result<Schema, Error> {
    let mut work = Work::default();
    let found = read_counted(script.as_bytes(), &ReadOptions { dialect, ..ReadOptions::default() }, limits, &mut work);
    let most = times * u64::try_from(script.len()).unwrap() + 64;
    assert!(work.bytes <= most && work.looks <= most, "{work:?} for {} bytes", script.len());
    found
}

fn kept(refused: Result<Schema, Error>) -> Schema {
    match refused {
        Ok(schema) => schema,
        Err(Error::NoTables(schema)) => *schema,
        Err(error) => panic!("{error:?}"),
    }
}

#[test]
fn ten_megabytes_of_parentheses_leave_the_column_before_them() {
    let script = format!("CREATE TABLE t (id INT, b INT CHECK {}", "(".repeat(10_000_000));
    let schema = counted(None, &script, &Limits::default(), 8).unwrap();
    assert_eq!(rows(&schema, "t"), ["id : INT", "b : INT"]);
    assert_eq!(problems(&schema), [(1, "statement_too_long", "t", "")]);
}

#[test]
fn a_string_that_never_ends_costs_its_statement_and_a_second_one_ends_the_reading() {
    let long = "x".repeat(4_000_000);
    let script = format!("CREATE TABLE a (id INT);\nINSERT INTO a VALUES ('{long});\nCREATE TABLE b (id INT);\nCREATE TABLE c (id INT);\n");
    let schema = counted(None, &script, &Limits::default(), 8).unwrap();
    assert_eq!(names(&schema), ["a", "b", "c"]);
    assert_eq!(schema.problem_count, 1);

    let twice = "CREATE TABLE a (id INT);\nSELECT \"open;\nCREATE TABLE b (id INT);\nSELECT 'open;\nCREATE TABLE c (id INT);\nSELECT \"open;\nCREATE TABLE d (id INT);\n";
    let schema = counted(None, twice, &Limits::default(), 16).unwrap();
    assert_eq!(names(&schema), ["a", "d"], "the first open quote runs to the second one of its kind");
    let script = twice.replacen('"', "`", 1);
    let schema = counted(None, &script, &Limits::default(), 16).unwrap();
    assert_eq!(names(&schema), ["a", "b", "c", "d"]);
    let told: Vec<(usize, &str)> = schema.problems.iter().map(|problem| (problem.line, problem.code.name())).collect();
    assert_eq!(told, [(2, "quote_not_closed"), (4, "quote_not_closed"), (6, "quote_not_closed")]);
}

#[test]
fn a_second_quote_of_one_kind_that_is_never_closed_ends_the_reading() {
    // In PostgreSQL the first tag is never written again, and neither is the second.
    let script = "CREATE TABLE a (id INT);\nSELECT $x$;\nCREATE TABLE b (id INT);\nSELECT $y$;\nCREATE TABLE c (id INT);\n";
    let schema = counted(Some(Dialect::PostgreSql), script, &Limits::default(), 16).unwrap();
    assert_eq!(names(&schema), ["a", "b"]);
    assert_eq!(problems(&schema), [(2, "quote_not_closed", "", "$x$;"), (4, "reading_stopped", "", "$y$;")]);
}

#[test]
fn a_hundred_thousand_tables_are_refused_while_reading() {
    let mut script = String::new();
    for at in 0..100_000 {
        writeln!(script, "CREATE TABLE t{at} (id INT);").unwrap();
    }
    let limits = Limits::default();
    let mut work = Work::default();
    let refused = read_counted(script.as_bytes(), &ReadOptions::default(), &limits, &mut work).unwrap_err();
    assert_eq!(refused, Error::TooManyTables { limit: 20_000 });
    assert_eq!(refused.to_string(), "the script has too many tables: DiaCraft reads at most 20000");
    assert!(work.bytes < u64::try_from(script.len()).unwrap(), "{work:?}: the read goes on to the end");
}

#[test]
fn a_dollar_quote_that_never_closes_and_near_ends_of_its_tag_are_passed_over_once() {
    let tag = "a".repeat(200_000);
    let near = format!("${}b$", "a".repeat(1_000)).repeat(2_000);
    let script = format!("CREATE TABLE a (id INT);\nSELECT ${tag}$ {near}\nCREATE TABLE b (id INT);\n");
    let schema = counted(Some(Dialect::PostgreSql), &script, &Limits::default(), 16).unwrap();
    assert_eq!(names(&schema), ["a", "b"]);
    assert_eq!(schema.problem_count, 1);
}

#[test]
fn nested_comments_are_counted_and_not_followed_down() {
    let script = format!("{}{} CREATE TABLE a (id INT);", "/*".repeat(500_000), "*/".repeat(500_000));
    for dialect in [Dialect::PostgreSql, Dialect::SqlServer] {
        assert_eq!(names(&counted(Some(dialect), &script, &Limits::default(), 8).unwrap()), ["a"]);
    }
}

#[test]
fn a_name_of_a_mebibyte_is_cut_and_told() {
    let long = "n".repeat(1 << 20);
    let script = format!("CREATE TABLE t (\"{long}\" INT, b {long} DEFAULT {long});\nCREATE TABLE [{long}] (id INT);");
    let schema = counted(None, &script, &Limits::default(), 8).unwrap();
    let limits = Limits::default();
    let of_t = table(&schema, "t");
    assert_eq!(of_t.columns[0].name.len(), limits.name_chars);
    assert_eq!((of_t.columns[1].data_type.len(), of_t.columns[1].default.as_ref().unwrap().len()), (limits.text_chars, limits.text_chars));
    assert_eq!(schema.tables[1].name.len(), limits.name_chars);
    assert_eq!(schema.notes.get(class::TEXT_CUT).unwrap().count, 4);
}

#[test]
fn what_is_past_a_limit_of_a_table_is_left_out_and_told() {
    let limits = Limits { table_columns: 3, table_foreign_keys: 2, table_keys: 2, key_columns: 2, ..Limits::default() };
    let script = "CREATE TABLE p (a INT PRIMARY KEY);\n\
        CREATE TABLE t (a INT REFERENCES p, b INT REFERENCES p, c INT REFERENCES p, d INT);\n\
        CREATE TABLE u (a INT UNIQUE, b INT UNIQUE, c INT UNIQUE, UNIQUE (a, b, c), PRIMARY KEY (a, b, c));";
    let schema = counted(None, script, &limits, 32).unwrap();
    assert_eq!(rows(&schema, "t"), ["FK a : INT", "FK b : INT", "c : INT"]);
    assert_eq!((table(&schema, "u").unique_keys.clone(), table(&schema, "u").primary_key.len()), (vec![vec![0], vec![1]], 0));
    let told: Vec<_> = problems(&schema).into_iter().map(|(line, code, of, _)| (line, code, of.to_owned())).collect();
    let expected = [
        (2, "too_many_foreign_keys", "t"),
        (2, "too_many_columns", "t"),
        (3, "too_many_keys", "u"),
        (3, "key_too_long", "u"),
        (3, "key_too_long", "u"),
    ];
    assert_eq!(told, expected.map(|(line, code, of)| (line, code, of.to_owned())));
}

#[test]
fn limits_of_the_whole_read_refuse_in_words() {
    let script = "CREATE TABLE a (a INT, b INT);\nCREATE TABLE b (a INT, b INT REFERENCES a);\nCREATE TABLE c (a INT REFERENCES a);";
    let within = |limits: Limits| read(script.as_bytes(), &ReadOptions::default(), &limits);
    let error = within(Limits { file_bytes: script.len() - 1, ..Limits::default() }).unwrap_err();
    assert_eq!(error, Error::TooLarge { limit: script.len() - 1 });
    assert_eq!(Error::TooLarge { limit: 64 << 20 }.to_string(), "the script is larger than DiaCraft reads (64 MiB)");
    assert!(within(Limits { file_bytes: script.len(), ..Limits::default() }).is_ok());
    let error = within(Limits { tables: 2, ..Limits::default() }).unwrap_err();
    assert_eq!(error, Error::TooManyTables { limit: 2 });
    assert!(within(Limits { tables: 3, ..Limits::default() }).is_ok());
    let error = within(Limits { columns: 4, ..Limits::default() }).unwrap_err();
    assert_eq!(error, Error::TooManyColumns { limit: 4 });
    assert_eq!(error.to_string(), "the tables of the script have too many columns: DiaCraft reads at most 4");
    let error = within(Limits { memory: 600, ..Limits::default() }).unwrap_err();
    assert_eq!((error.to_string().as_str(), error), ("there is not enough memory left for this script", Error::OutOfMemory));
    let schema = within(Limits { foreign_keys: 1, ..Limits::default() }).unwrap();
    assert_eq!((schema.foreign_keys.len(), problems(&schema)), (1, vec![(3, "too_many_foreign_keys", "c", "")]));
}

#[test]
fn memory_is_counted_for_what_a_short_script_makes_many_of() {
    // Eight bytes make a column; the memory allowed holds the file and a tenth of them.
    let mut script = String::from("CREATE TABLE t0 (a INT);");
    for table in 1..2_000 {
        write!(script, "CREATE TABLE t{table} (a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u,v,w,x,y,z);").unwrap();
    }
    let limits = Limits { memory: script.len() + (1 << 20), ..Limits::default() };
    assert_eq!(counted(None, &script, &limits, 32), Err(Error::OutOfMemory));
    assert_eq!(counted(None, &script, &Limits::default(), 32).unwrap().tables.len(), 2_000);
}

#[test]
fn memory_is_counted_for_each_copy_of_the_names_of_a_wide_parent_key() {
    // Three words of the script make a foreign key, which holds the names of all the columns of the parent's primary key.
    let names: Vec<String> = (0..32).map(|at| format!("c{at:0>250}")).collect();
    let mut script = format!("CREATE TABLE p ({} INT, PRIMARY KEY ({}));\n", names.join(" INT, "), names.join(", "));
    for table in 0..8 {
        let columns: Vec<String> = (0..250).map(|at| format!("c{at} INT REFERENCES p")).collect();
        writeln!(script, "CREATE TABLE t{table} ({});", columns.join(", ")).unwrap();
    }
    let limits = Limits { memory: 8 << 20, ..Limits::default() };
    // Without the schema in the message: it is long.
    assert_eq!(counted(None, &script, &limits, 32).err(), Some(Error::OutOfMemory));
    let schema = counted(None, &script, &Limits::default(), 32).unwrap();
    assert_eq!((schema.foreign_keys.len(), schema.foreign_keys[0].parent_columns.len()), (2_000, 32));
}

#[test]
fn every_problem_is_counted_and_the_first_are_kept_in_order() {
    let mut script = String::from("CREATE TABLE a (id INT, PRIMARY KEY (nope));\n");
    for _ in 0..500 {
        script.push_str("CREATE TABLE (id INT);\n");
    }
    let schema = counted(None, &script, &Limits::default(), 16).unwrap();
    assert_eq!((schema.problem_count, schema.problems.len()), (501, 100));
    // The first is found when the whole script is read, and stands first all the same.
    assert_eq!(problems(&schema)[0], (1, "primary_key_column_unknown", "a", "nope"));
    assert_eq!(schema.problems.iter().map(|problem| problem.line).collect::<Vec<_>>(), (1..=100).collect::<Vec<_>>());
    assert_eq!(noted(&schema)[0].1, 500);
}

#[test]
fn many_changes_to_one_wide_table_do_not_walk_it_each_time() {
    let mut script = String::from("CREATE TABLE t (c0 INT);\n");
    for at in 1..4_096 {
        writeln!(script, "ALTER TABLE t ADD c{at} INT AFTER c0;").unwrap();
    }
    for at in 1..4_096 {
        writeln!(script, "ALTER TABLE t MODIFY c{at} TEXT;").unwrap();
    }
    let schema = counted(Some(Dialect::MySql), &script, &Limits::default(), 16).unwrap();
    let columns = &schema.tables[0].columns;
    assert_eq!((columns.len(), columns[0].name.as_str(), columns[1].name.as_str(), columns[4_095].name.as_str()), (4_096, "c0", "c4095", "c1"));
    assert!(columns.iter().skip(1).all(|column| column.data_type == "TEXT"));
}

#[test]
fn many_tables_of_names_that_differ_in_case_alone_are_not_compared_each_with_each() {
    let mut script = String::new();
    // Every way to write fourteen letters in two cases, up to ten thousand of them.
    let variant = |bits: usize| (0..14).map(|at| if (bits >> at) & 1 == 1 { 'A' } else { 'a' }).collect::<String>();
    for bits in 0..10_000 {
        writeln!(script, "CREATE TABLE \"{}\" (id INT PRIMARY KEY, p INT REFERENCES \"AAAAAAAAAAAAAAa\");", variant(bits)).unwrap();
    }
    let schema = counted(None, &script, &Limits::default(), 8).unwrap();
    assert_eq!((schema.tables.len(), schema.foreign_keys.len()), (10_000, 10_000));
    assert!(schema.foreign_keys.iter().all(|key| key.parent.is_none()));
}

#[test]
fn the_keys_of_a_table_are_set_against_each_other_within_bounds() {
    let mut script = String::from("CREATE TABLE t (");
    (0..32).for_each(|at| write!(script, "c{at} INT,").unwrap());
    let all: Vec<String> = (0..32).map(|at| format!("c{at}")).collect();
    (0..64).for_each(|_| write!(script, "UNIQUE({}),", all.join(",")).unwrap());
    (0..256).for_each(|_| write!(script, "FOREIGN KEY({}) REFERENCES t({}),", all.join(","), all.join(",")).unwrap());
    script.push_str("PRIMARY KEY (c0));");
    let schema = counted(None, &script, &Limits::default(), 40).unwrap();
    assert_eq!((schema.foreign_keys.len(), schema.foreign_keys[0].unique), (1, true), "the same key again is one");
}

#[test]
fn a_read_ends_when_its_caller_says_so() {
    let asked = Cell::new(0_u32);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() > 2
    };
    let options = ReadOptions { stop: Some(&stop), ..ReadOptions::default() };
    let refused = read("CREATE TABLE a (id INT);\n".repeat(9).as_bytes(), &options, &Limits::default()).unwrap_err();
    assert_eq!((refused.to_string().as_str(), refused, asked.get()), ("the reading was stopped", Error::Stopped, 3));
}

#[test]
fn a_routine_and_a_copy_that_never_end_are_told_at_their_start() {
    let routine = "CREATE TABLE a (id INT);\nCREATE PROCEDURE p() BEGIN SELECT 1;\nCREATE TABLE b (id INT);\n";
    let schema = counted(Some(Dialect::MySql), routine, &Limits::default(), 16).unwrap();
    assert_eq!((names(&schema), schema.problems[0].line), (vec!["a".to_owned()], 2));
    assert_eq!(schema.problems[0].code.name(), "routine_not_ended");
    let copy = "CREATE TABLE a (id INT);\nCOPY a (id) FROM stdin;\n1\n2\nCREATE TABLE b (id INT);\n";
    let schema = counted(Some(Dialect::PostgreSql), copy, &Limits::default(), 16).unwrap();
    assert_eq!((names(&schema), problems(&schema)), (vec!["a".to_owned()], vec![(2, "copy_not_ended", "", "COPY a (id) FROM stdin;")]));
}

#[test]
fn nothing_read_is_kept_when_there_is_no_table() {
    let schema = kept(counted(None, "CREATE TEMPORARY TABLE a (id INT);\nCREATE TABLE b (id INT);\nDROP TABLE b;", &Limits::default(), 32));
    assert_eq!((schema.tables.len(), noted(&schema)), (0, vec![(class::TEMPORARY_PASSED, 1, vec!["a"])]));
}
