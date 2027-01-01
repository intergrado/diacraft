//! How a script is cut into statements, and which of them are passed over.

use diacraft_sql::notes::class;
use diacraft_sql::{Dialect, Error, Passed, Schema};

use crate::support::{auto, is_clean, names, noted, problems, read_as, rows, table, try_read_as};

#[test]
fn a_statement_ends_at_a_line_that_starts_the_next_one_in_every_dialect() {
    let script = "CREATE TABLE a (id INT)\nCREATE TABLE b (id INT)\nGO\nALTER TABLE a\n  ALTER COLUMN id SET NOT NULL\nALTER TABLE b ADD x INT\nCREATE TABLE c (id INT)";
    for dialect in Dialect::ALL {
        let schema = read_as(dialect, script);
        assert_eq!(names(&schema), ["a", "b", "c"], "{dialect:?}");
        assert_eq!((rows(&schema, "a"), rows(&schema, "b").len()), (vec!["id : INT !".to_owned()], 2), "{dialect:?}");
        is_clean(&schema);
    }
}

#[test]
fn a_column_called_create_ends_nothing() {
    let schema = auto("CREATE TABLE a (\n  create TIMESTAMP,\n  id INT,\n  alter TABLE_NAME\n);\nCREATE TABLE b (id INT);");
    assert_eq!(names(&schema), ["a", "b"]);
    assert_eq!(rows(&schema, "a"), ["create : TIMESTAMP", "id : INT", "alter : TABLE_NAME"]);
    is_clean(&schema);
}

#[test]
fn an_open_parenthesis_before_a_new_table_is_told() {
    let schema = auto("INSERT INTO a VALUES (1, 2\nCREATE OR REPLACE GLOBAL TEMPORARY TABLE b (id INT);");
    assert_eq!(names(&schema), ["b"]);
    assert_eq!(problems(&schema), [(1, "parenthesis_not_closed", "", "INSERT INTO a VALUES (1, 2")]);
}

#[test]
fn a_semicolon_ends_a_statement_whatever_is_open() {
    let schema = auto("CREATE TABLE a (id INT, b VARCHAR(20;\nCREATE TABLE b (id INT);");
    assert_eq!((names(&schema), rows(&schema, "a")), (vec!["a".to_owned(), "b".to_owned()], vec!["id : INT".to_owned(), "b : VARCHAR".to_owned()]));
    assert_eq!(problems(&schema), [(1, "list_not_closed", "a", "")]);
}

#[test]
fn sql_server_batches_end_at_go_with_a_count_and_a_comment() {
    let script = "CREATE PROCEDURE p AS\nCREATE TABLE inner_one (id int);\nSELECT 1;\n  go 5 -- again\nCREATE TABLE a (go int)\nGO/* x */\nCREATE TABLE b (\n  id int\n)\nGo\n";
    let schema = read_as(Dialect::SqlServer, script);
    assert_eq!(names(&schema), ["a", "b"]);
    assert_eq!((rows(&schema, "a"), schema.passed.routine), (vec!["go : int".to_owned()], 1));
    is_clean(&schema);
}

#[test]
fn mysql_statements_end_at_the_delimiter_the_script_sets() {
    let script = "delimiter //\nCREATE PROCEDURE p() BEGIN\n  CREATE TABLE inner_one (id INT);\nEND//\nCREATE TABLE a (id INT)//\nDELIMITER $$\nCREATE FUNCTION f() RETURNS INT RETURN 1$$\nDELIMITER ;\nCREATE TABLE b (\n  delimiter CHAR(1)\n);";
    let schema = read_as(Dialect::MySql, script);
    assert_eq!((names(&schema), schema.passed.routine), (vec!["a".to_owned(), "b".to_owned()], 2));
    assert_eq!(rows(&schema, "b"), ["delimiter : CHAR(1)"]);
    is_clean(&schema);
}

#[test]
fn a_routine_ends_where_its_blocks_do() {
    let script = "CREATE DEFINER=`root`@`localhost` PROCEDURE p(x INT)\nBEGIN\n  IF x THEN SELECT 1; END IF;\n  CASE x WHEN 1 THEN SELECT NEW.begin; END CASE;\n  \
        w: WHILE x DO SET x = CASE WHEN 1 THEN 2 END; END WHILE;\n  CREATE TABLE inner_one (id INT);\nEND;\nCREATE TABLE a (id INT);";
    let schema = read_as(Dialect::MySql, script);
    assert_eq!((names(&schema), schema.passed.routine), (vec!["a".to_owned()], 1));
    is_clean(&schema);
}

#[test]
fn an_oracle_block_ends_at_a_line_of_one_slash() {
    let script = "CREATE TABLE a (id NUMBER, half NUMBER DEFAULT 1\n/\n2);\nBEGIN\n  EXECUTE IMMEDIATE 'x'; CREATE TABLE inner_one (id NUMBER);\nEND;\n  /  \nCREATE OR REPLACE EDITIONABLE PACKAGE BODY p AS\n  CREATE TABLE inner_two (id NUMBER);\nEND;\n/\nDECLARE x NUMBER; BEGIN NULL; END;\n/\nCREATE TABLE b (id NUMBER)\n/\n";
    let schema = read_as(Dialect::Oracle, script);
    assert_eq!((names(&schema), schema.passed.routine), (vec!["a".to_owned(), "b".to_owned()], 3));
    assert_eq!(problems(&schema), [(1, "list_not_closed", "a", "")], "the slash ends the statement even here");
    let schema = read_as(Dialect::Other, "CREATE TABLE a (id NUMBER DEFAULT 1\n/\n2);");
    assert_eq!(table(&schema, "a").columns[0].default.as_deref(), Some("1 / 2"));
}

#[test]
fn a_type_body_and_a_trigger_with_words_before_it_are_routines() {
    let script =
        "CREATE TYPE pair AS OBJECT (a NUMBER);\n/\nCREATE TYPE BODY pair AS CREATE TABLE x (id NUMBER); END;\n/\nCREATE TABLE a (id NUMBER);";
    let schema = read_as(Dialect::Oracle, script);
    assert_eq!((names(&schema), schema.passed.routine, schema.passed.other), (vec!["a".to_owned()], 1, 1));
    let script = "CREATE CONSTRAINT TRIGGER t AFTER INSERT ON a EXECUTE FUNCTION f();\nCREATE TABLE a (id int);";
    let schema = read_as(Dialect::PostgreSql, script);
    assert_eq!((names(&schema), schema.passed.routine), (vec!["a".to_owned()], 1));
}

#[test]
fn client_commands_stand_between_statements_only() {
    let script = ".tables 'x\n# a note; CREATE TABLE no (id INT)\nCREATE TABLE a (\n  id INT DEFAULT\n  .5\n);\n.quit";
    let schema = read_as(Dialect::Sqlite, script);
    assert_eq!((names(&schema), table(&schema, "a").columns[0].default.as_deref()), (vec!["a".to_owned()], Some(".5")));
    is_clean(&schema);
    let script = "\\set x 'y\nCREATE TABLE a (id int);\n  \\echo CREATE TABLE no (id int);\n";
    assert_eq!(names(&read_as(Dialect::PostgreSql, script)), ["a"]);
}

#[test]
fn copy_data_is_passed_over_up_to_its_last_line() {
    let script = "COPY a (b) FROM stdin WITH (FORMAT csv);\nit's; \\.\n\\.x\nCREATE TABLE no (id int);\n\\.\nCREATE TABLE a (b int);\nCOPY a TO stdout;\nCREATE TABLE b (c int);";
    let schema = read_as(Dialect::PostgreSql, script);
    assert_eq!((names(&schema), schema.passed.copy), (vec!["a".to_owned(), "b".to_owned()], 2));
    is_clean(&schema);
}

#[test]
fn a_repeated_escape_string_and_a_continued_one_are_one_string() {
    let script = "CREATE TABLE a (b text DEFAULT E'it\\'s; (', c text DEFAULT 'one;'\n  'two(');\nCOMMENT ON COLUMN a.c IS 'one '\n 'two';";
    let schema = read_as(Dialect::PostgreSql, script);
    let columns = &table(&schema, "a").columns;
    assert_eq!((columns[0].default.as_deref(), columns[1].comment.as_deref()), (Some("E'it\\'s; ('"), Some("one two")));
    is_clean(&schema);
}

#[test]
fn statements_passed_over_are_counted_by_kind() {
    let script = "SET x = 1; INSERT INTO a VALUES (1); INSERT INTO a SELECT 1; CREATE VIEW v AS SELECT 1; CREATE INDEX i ON a (b);;\nCREATE SEQUENCE s;\nGRANT ALL ON a TO b;\nCREATE TABLE a (id INT);";
    let schema = auto(script);
    assert_eq!(schema.passed, Passed { insert: 2, copy: 0, view: 1, index: 1, routine: 0, other: 3 });
    assert_eq!(schema.passed.data(), 2);
}

#[test]
fn a_view_is_told_once_by_its_name() {
    let script = "/*!50001 CREATE VIEW `v` AS SELECT 1 AS `a`*/;\nCREATE TABLE a (id INT);\n/*!50001 DROP VIEW IF EXISTS `v`*/;\n/*!50001 CREATE ALGORITHM=UNDEFINED */\n\
        /*!50013 DEFINER=`root`@`localhost` SQL SECURITY DEFINER */\n/*!50001 VIEW `v` AS select 1 AS `a` */;\nCREATE OR REPLACE VIEW s.w AS SELECT 2;";
    let schema = auto(script);
    assert_eq!((schema.dialect, noted(&schema)), (Dialect::MySql, vec![(class::VIEWS_PASSED, 2, vec!["v", "w"])]));
    let schema = read_as(
        Dialect::PostgreSql,
        "CREATE MATERIALIZED VIEW IF NOT EXISTS m AS SELECT 1;\nCREATE UNIQUE INDEX i ON m (a);\nCREATE TABLE a (id int);",
    );
    assert_eq!((noted(&schema), problems(&schema).len()), (vec![(class::VIEWS_PASSED, 1, vec!["m"])], 0));
}

#[test]
fn a_statement_about_a_table_of_another_kind_makes_none() {
    let script = "CREATE PUBLICATION p FOR TABLE a;\nCREATE TABLESPACE s;\nCREAT TABLE no (id INT);\nCREATE TABLE a (id INT);";
    let schema = auto(script);
    assert_eq!((names(&schema), schema.passed.other), (vec!["a".to_owned()], 3));
    is_clean(&schema);
}

#[test]
fn a_versioned_comment_left_open_is_told_and_what_it_holds_is_read() {
    let schema = read_as(Dialect::MySql, "CREATE TABLE a (id INT);\n/*!50000 CREATE TABLE b (id INT /* x */);\nCREATE TABLE c (id INT);");
    assert_eq!(names(&schema), ["a", "b", "c"]);
    assert_eq!(problems(&schema), [(2, "comment_not_closed", "", "/*!50000 CREATE TABLE b (id INT /* x */)")]);
}

#[test]
fn a_dash_comment_of_mysql_needs_a_space() {
    let script = "CREATE TABLE a (b INT DEFAULT 1--1, c INT -- , d INT\n, e INT --\n);";
    assert_eq!(rows(&read_as(Dialect::MySql, script), "a"), ["b : INT", "c : INT", "e : INT"]);
    assert_eq!(rows(&read_as(Dialect::Oracle, script), "a"), ["b : INT", "e : INT"]);
}

fn refused_schema(dialect: Dialect, script: &str) -> Schema {
    match try_read_as(dialect, script) {
        Err(Error::NoTables(schema)) => *schema,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_table_with_no_name_or_no_list_is_left_out_and_told() {
    let schema = refused_schema(
        Dialect::Other,
        "CREATE TABLE a;\nCREATE TABLE 'b' (id INT);\nCREATE TABLE;\nCREATE TABLE \"\" (id INT);\nCREATE TABLE a.b. (id INT);",
    );
    let expected = [
        (1, "no_column_list", "a", ""),
        (2, "string_for_name", "", "'b'"),
        (3, "no_table_name", "", ""),
        (4, "no_table_name", "", "\"\""),
        (5, "no_table_name", "", "("),
    ];
    assert_eq!(problems(&schema), expected);
}
