//! The reader's side of the specification's test vectors: what each script says of its tables, before anything is drawn.

use diacraft_sql::notes::class;
use diacraft_sql::{Action, Dialect, Encoding, Error, Limits, ProblemCode, ReadOptions, Schema, Work, read, read_counted};

use crate::fuzz::law::scripts;
use crate::support::{auto, is_clean, names, noted, pairs, problems, read_as, relationships, rows, table, try_read_as};

fn column_default<'a>(schema: &'a Schema, of: &str, name: &str) -> Option<&'a str> {
    table(schema, of).columns.iter().find(|column| column.name == name).unwrap().default.as_deref()
}

fn column_comment<'a>(schema: &'a Schema, of: &str, name: &str) -> Option<&'a str> {
    table(schema, of).columns.iter().find(|column| column.name == name).unwrap().comment.as_deref()
}

#[test]
fn v1_a_table_has_its_columns_types_and_primary_key() {
    let schema = auto(scripts::V1);
    assert_eq!((schema.dialect, schema.detected, schema.encoding), (Dialect::Other, true, Encoding::Utf8));
    assert_eq!(names(&schema), ["author"]);
    assert_eq!(rows(&schema, "author"), ["PK id : INTEGER !", "—", "name : VARCHAR(80) !", "born : DATE"]);
    assert_eq!(relationships(&schema), [""; 0]);
    is_clean(&schema);
    let told = schema.notes.get(class::DIALECT_USED).unwrap();
    assert_eq!((told.count, told.cases.as_slice()), (1, &["other".to_owned()][..]));
}

#[test]
fn v2_a_foreign_key_finds_a_parent_the_script_makes_later() {
    let schema = auto(scripts::V2);
    assert_eq!(names(&schema), ["publisher", "book", "person"]);
    assert_eq!(schema.tables.iter().map(|table| table.line).collect::<Vec<_>>(), [1, 2, 8]);
    assert_eq!(rows(&schema, "book"), ["PK isbn : CHAR(13) !", "—", "title : TEXT !", "FK publisher_id : INTEGER !", "FK editor_id : INTEGER"]);
    assert_eq!(relationships(&schema), ["book → publisher 0..n, 1, dashed", "book → person 0..n, 0..1, dashed"]);
    assert_eq!(pairs(&schema, &schema.foreign_keys[1]), "editor_id = id");
    assert_eq!((schema.foreign_keys[1].line, schema.foreign_keys[1].parent_places.as_slice()), (6, &[0][..]));
    is_clean(&schema);
}

#[test]
fn v3_a_table_that_joins_two_others_has_two_identifying_keys() {
    let schema = auto(scripts::V3);
    assert_eq!(rows(&schema, "order_item"), ["PK, FK order_id : INT !", "PK, FK product_id : INT !", "—", "quantity : INT !"]);
    assert_eq!(relationships(&schema), ["order_item → orders 0..n, 1, solid", "order_item → product 0..n, 1, solid"]);
    let facts: Vec<_> = schema.foreign_keys.iter().map(|key| (key.name.as_deref(), key.on_delete, key.on_update)).collect();
    assert_eq!(facts, [(None, Some(Action::Cascade), None), (Some("item_product"), None, Some(Action::NoAction))]);
    assert_eq!((Action::Cascade.words(), Action::NoAction.words()), ("CASCADE", "NO ACTION"));
    is_clean(&schema);
}

#[test]
fn v4_a_key_of_unique_columns_has_one_row_at_most() {
    let schema = auto(scripts::V4);
    assert_eq!(schema.dialect, Dialect::Other, "a column called number is not the type");
    assert_eq!(relationships(&schema), ["passport → person 0..1, 1, solid", "desk → person 0..1, 0..1, dashed"]);
    assert_eq!(rows(&schema, "passport"), ["PK, FK person_id : INT !", "—", "number : CHAR(9) !"]);
    is_clean(&schema);
}

#[test]
fn v5_a_key_of_two_columns_may_be_null_when_one_may_and_with_match_full_when_all_may() {
    let schema = auto(scripts::V5);
    let expected = ["booking → room 0..n, 0..1, dashed", "repair → room 0..n, 1, dashed", "lock_code → room 0..1, 0..1, dashed"];
    assert_eq!(relationships(&schema), expected);
    assert_eq!(rows(&schema, "lock_code"), ["FK building : INT", "FK number : INT", "code : TEXT"]);
    is_clean(&schema);
}

#[test]
fn v6_a_table_refers_to_itself_and_the_same_key_twice_is_one() {
    let schema = auto(scripts::V6);
    assert_eq!(relationships(&schema), ["node → node 0..n, 0..1, dashed", "link → node 0..n, 1, dashed", "link → node 0..n, 1, dashed"]);
    let of_link: Vec<String> = schema.foreign_keys.iter().skip(1).map(|key| pairs(&schema, key)).collect();
    assert_eq!(of_link, ["from_id = id", "to_id = id"]);
    is_clean(&schema);
}

#[test]
fn v7_a_postgresql_dump_is_read_past_its_commands_routines_and_data() {
    let schema = auto(scripts::V7);
    assert_eq!((schema.dialect, schema.detected), (Dialect::PostgreSql, true));
    assert_eq!(names(&schema), ["city", "street"]);
    assert!(schema.tables.iter().all(|table| table.schema.as_deref() == Some("public")));
    let city = ["PK id : integer !", "—", "name : character varying(60) !", "seen : timestamp(3) with time zone"];
    assert_eq!(rows(&schema, "city"), city);
    assert_eq!(column_default(&schema, "city", "name"), Some("'it''s; new'::character varying"));
    assert_eq!(column_comment(&schema, "city", "seen"), Some("Last visit"));
    assert_eq!(table(&schema, "city").comment.as_deref(), Some("A town or city"));
    assert_eq!(rows(&schema, "street"), ["id : bigint !", "FK city_id : integer", "tags : text[]"]);
    assert_eq!(relationships(&schema), ["street → city 0..n, 0..1, dashed"]);
    let key = &schema.foreign_keys[0];
    assert_eq!((key.name.as_deref(), key.on_delete), (Some("street_city_fk"), Some(Action::SetNull)));
    assert_eq!((schema.passed.routine, schema.passed.copy), (1, 1));
    is_clean(&schema);
}

#[test]
fn v8_a_mysql_dump_is_read_with_its_versioned_comments_and_its_delimiter() {
    let schema = auto(scripts::V8);
    assert_eq!((schema.dialect, schema.detected), (Dialect::MySql, true));
    assert_eq!(names(&schema), ["team", "player"]);
    assert_eq!(rows(&schema, "team"), ["PK id : int(10) unsigned !", "—", "name : varchar(40) !", "made : timestamp !"]);
    assert_eq!((column_default(&schema, "team", "name"), column_comment(&schema, "team", "name")), (Some("''"), Some("Shown; on the shirt")));
    assert_eq!(column_default(&schema, "team", "made"), Some("current_timestamp()"));
    assert_eq!(table(&schema, "team").comment.as_deref(), Some("Teams of the league"));
    assert_eq!(rows(&schema, "player"), ["PK id : int(10) unsigned !", "—", "FK team_id : int(10) unsigned", "kind : enum('a,b','c)') !"]);
    assert_eq!(column_default(&schema, "player", "team_id"), Some("NULL"));
    assert_eq!(relationships(&schema), ["player → team 0..n, 0..1, dashed"]);
    assert_eq!((schema.passed.routine, schema.passed.insert), (1, 1));
    is_clean(&schema);
}

#[test]
fn v9_a_sql_server_script_is_read_with_its_batches_brackets_and_properties() {
    let schema = auto(scripts::V9);
    assert_eq!((schema.dialect, schema.detected), (Dialect::SqlServer, true));
    assert_eq!(names(&schema), ["Order Line", "Order"]);
    assert_eq!(rows(&schema, "Order Line"), ["PK Id : int !", "—", "FK Order : int !", "Note]s : nvarchar(max)", "Total"]);
    assert_eq!(column_default(&schema, "Order Line", "Order"), Some("((0))"));
    assert_eq!(table(&schema, "Order Line").comment.as_deref(), Some("One line; of an order"));
    assert_eq!(rows(&schema, "Order"), ["PK Id : int !", "—", "Placed : datetime2(7) !"]);
    assert_eq!(relationships(&schema), ["Order Line → Order 0..n, 1, dashed"]);
    assert_eq!(schema.foreign_keys[0].name.as_deref(), Some("FK_Line_Order"));
    is_clean(&schema);
}

#[test]
fn v10_statements_with_no_mark_between_them_end_where_the_next_line_starts_one() {
    let schema = read_as(Dialect::SqlServer, scripts::V10);
    assert!(!schema.detected);
    assert_eq!(names(&schema), ["a", "b"]);
    assert_eq!(rows(&schema, "b"), ["PK id : int !", "—", "FK a_id : bigint"]);
    assert_eq!(relationships(&schema), ["b → a 0..n, 0..1, dashed"]);
    is_clean(&schema);
}

#[test]
fn v11_an_oracle_script_is_read_with_its_quotes_and_its_routine() {
    let schema = auto(scripts::V11);
    assert_eq!((schema.dialect, schema.detected), (Dialect::Oracle, true));
    assert_eq!(names(&schema), ["dept", "work_list", "emp"]);
    assert_eq!(rows(&schema, "dept"), ["PK deptno : NUMBER(2) !", "—", "dname : VARCHAR2(14 CHAR) !"]);
    assert_eq!(column_default(&schema, "dept", "dname"), Some("q'[it's; new]'"));
    assert_eq!(rows(&schema, "work_list"), ["id : NUMBER"]);
    assert_eq!(rows(&schema, "emp"), ["PK empno : NUMBER(4) !", "—", "FK mgr : NUMBER(4)", "FK deptno"]);
    assert_eq!(column_comment(&schema, "emp", "mgr"), Some("The manager"));
    assert_eq!(relationships(&schema), ["emp → dept 0..n, 0..1, dashed", "emp → emp 0..n, 0..1, dashed"]);
    is_clean(&schema);
}

#[test]
fn v12_an_sqlite_script_is_read_with_columns_called_as_clauses_are() {
    let schema = auto(scripts::V12);
    assert_eq!((schema.dialect, schema.detected), (Dialect::Sqlite, true));
    assert_eq!(names(&schema), ["setting", "log", "last"]);
    assert_eq!(rows(&schema, "setting"), ["PK key : TEXT !", "—", "value", "check : INT"]);
    assert_eq!(rows(&schema, "log"), ["PK id : INTEGER !", "—", "FK key : varchar(10)"]);
    assert_eq!(rows(&schema, "last"), ["x"]);
    assert_eq!(relationships(&schema), ["log → setting 0..n, 0..1, dashed"]);
    is_clean(&schema);
}

#[test]
fn v13_names_are_found_letter_for_letter_first_and_else_in_any_case() {
    let schema = auto(scripts::V13);
    assert_eq!(names(&schema), ["a \"b\"", "Item", "part", "Twin", "twin", "uses"]);
    let expected = ["Item → a \"b\" 0..n, 0..1, dashed", "part → Item 0..n, 1, dashed", "uses → twin 0..n, 0..1, dashed"];
    assert_eq!(relationships(&schema), expected);
    assert_eq!(rows(&schema, "uses"), ["FK t1 : INT", "FK t2 : INT"]);
    assert_eq!(noted(&schema), [(class::PARENT_UNKNOWN, 1, vec!["uses: TWIN"])]);
    assert_eq!(problems(&schema), []);
}

#[test]
fn v14_a_parent_is_looked_for_in_the_schema_of_its_child_first() {
    let schema = auto(scripts::V14);
    assert_eq!(names(&schema), ["sales.account", "hr.account", "hr.badge", "audit"]);
    assert_eq!(relationships(&schema), ["hr.badge → hr.account 0..n, 1, dashed", "audit → hr.badge 0..n, 0..1, dashed"]);
    assert_eq!(noted(&schema), [(class::PARENT_UNKNOWN, 1, vec!["audit: account"]), (class::PARENT_KEY_UNKNOWN, 1, vec!["audit: badge"])]);
    assert_eq!(problems(&schema), []);
}

#[test]
fn v15_the_first_table_stays_a_dropped_one_goes_and_a_replaced_one_is_the_new_one() {
    let schema = auto(scripts::V15);
    assert_eq!(names(&schema), ["a"]);
    assert_eq!(rows(&schema, "a"), ["PK id : INT !", "—", "z : INT"]);
    assert_eq!(noted(&schema), [(class::TABLE_REPEATED, 1, vec!["2: a"]), (class::COLUMN_REPEATED, 1, vec!["a.x"])]);
    assert_eq!((relationships(&schema).len(), schema.foreign_keys.len()), (0, 0));
}

#[test]
fn v16_a_mistake_costs_its_element_and_is_told_with_its_line() {
    let schema = auto(scripts::V16);
    assert_eq!(names(&schema), ["one", "two", "three"]);
    assert_eq!(rows(&schema, "one"), ["PK id : INT !", "—", "name : TEXT"]);
    assert_eq!(rows(&schema, "two"), ["PK id : INT !", "—", "FK one_id : INT"]);
    assert_eq!(rows(&schema, "three"), ["PK id : INT !", "—", "one_id : INT"]);
    assert_eq!(relationships(&schema), ["two → one 0..n, 0..1, dashed"]);
    let expected = [
        (1, "empty_element", "one", ","),
        (2, "no_table_name", "", "("),
        (3, "list_not_closed", "two", ""),
        (6, "second_primary_key", "three", "PRIMARY KEY (one_id)"),
        (6, "unique_column_unknown", "three", "nope"),
    ];
    assert_eq!(problems(&schema), expected);
    let columns: Vec<usize> = schema.problems.iter().map(|problem| problem.column).collect();
    assert_eq!(columns, [39, 14, 1, 53, 75], "the place of the element at fault");
    assert_eq!(schema.problem_count, 5);
    assert_eq!(noted(&schema), [(class::PROBLEMS, 4, vec![]), (class::KEY_COLUMN_UNKNOWN, 1, vec!["three.nope"])]);
}

#[test]
fn v17_parents_that_are_not_there_or_do_not_fit_are_told() {
    let schema = auto(scripts::V17);
    assert_eq!(names(&schema), ["base", "c1", "c2", "c3", "c4"]);
    assert_eq!(relationships(&schema), ["c2 → base 0..n, 1, dashed", "c3 → base 0..n, 1, dashed"]);
    assert_eq!((rows(&schema, "c1"), rows(&schema, "c4")), (vec!["FK x : INT".to_owned()], vec!["x : INT".to_owned()]));
    let expected = [
        (class::KEY_COLUMN_UNKNOWN, 1, vec!["c4.y"]),
        (class::PARENT_UNKNOWN, 1, vec!["c1: missing"]),
        (class::PARENT_KEY_UNKNOWN, 2, vec!["c2: base", "c3: base"]),
    ];
    assert_eq!(noted(&schema), expected);
    assert_eq!(problems(&schema), [(5, "foreign_key_column_unknown", "c4", "y")]);
}

#[test]
fn v18_tables_that_are_no_lists_of_columns_are_told() {
    let schema = read_as(Dialect::PostgreSql, scripts::V18);
    assert_eq!(names(&schema), ["copy_of", "like_it", "son", "quick"]);
    assert_eq!(rows(&schema, "copy_of"), [""; 0]);
    assert_eq!(rows(&schema, "like_it"), ["extra : INT"]);
    assert_eq!(rows(&schema, "son"), ["own : INT"]);
    let expected = [
        (class::COLUMNS_UNKNOWN, 3, vec!["copy_of", "like_it", "son"]),
        (class::TEMPORARY_PASSED, 1, vec!["scratch"]),
        (class::PARTITIONS_PASSED, 1, vec!["part_1"]),
        (class::VIEWS_PASSED, 1, vec!["v"]),
    ];
    assert_eq!(noted(&schema), expected);
    assert_eq!((problems(&schema).len(), schema.passed.view), (0, 1));
}

#[test]
fn v19_a_comment_nests_in_two_dialects_only() {
    for dialect in [Dialect::MySql, Dialect::Sqlite, Dialect::Oracle, Dialect::Other] {
        let schema = read_as(dialect, scripts::V19);
        assert_eq!(names(&schema), ["a", "b"], "{dialect:?}");
        is_clean(&schema);
    }
    for dialect in [Dialect::PostgreSql, Dialect::SqlServer] {
        let schema = read_as(dialect, scripts::V19);
        assert_eq!(names(&schema), ["b"], "{dialect:?}");
        is_clean(&schema);
    }
}

#[test]
fn v20_changes_and_unique_indexes_take_effect_and_a_rename_is_told() {
    let schema = auto(scripts::V20);
    assert_eq!(rows(&schema, "p"), ["PK id : INT !", "—", "code : CHAR(3)"]);
    assert_eq!(rows(&schema, "q"), ["FK p_id : INT !", "FK r_id : INT !", "code : TEXT", "note : TEXT"]);
    assert_eq!(column_default(&schema, "q", "note"), Some("'n'"));
    assert_eq!(relationships(&schema), ["q → p 0..1, 1, dashed", "q → p 0..n, 1, dashed"]);
    let expected = [(class::TABLE_UNKNOWN, 1, vec!["8: nowhere"]), (class::CHANGE_NOT_FOLLOWED, 1, vec!["6: RENAME COLUMN code TO short"])];
    assert_eq!(noted(&schema), expected);
    assert_eq!(problems(&schema), [(8, "table_unknown", "", "nowhere")]);
}

#[test]
fn v21_the_dialect_is_told_by_its_marks() {
    let expected = [Dialect::PostgreSql, Dialect::Oracle, Dialect::MySql, Dialect::SqlServer, Dialect::Other, Dialect::Other];
    for (script, dialect) in scripts::MARKS.iter().zip(expected) {
        let schema = auto(script);
        assert_eq!((schema.dialect, schema.detected), (dialect, true), "{script}");
        assert_eq!(schema.notes.get(class::DIALECT_USED).unwrap().cases, [dialect.name()]);
    }
}

#[test]
fn v22_a_script_is_read_in_its_encoding_or_in_the_one_chosen() {
    let limits = Limits::default();
    let chosen = |encoding| ReadOptions { encoding: Some(encoding), ..ReadOptions::default() };
    let utf16: Vec<u8> = scripts::V1.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let marked = [&[0xFF, 0xFE][..], &utf16].concat();
    let same = |schema: &Schema| assert_eq!(rows(schema, "author"), rows(&auto(scripts::V1), "author"));

    let schema = read(&marked, &ReadOptions::default(), &limits).unwrap();
    assert_eq!(schema.encoding, Encoding::Utf16);
    same(&schema);
    is_clean(&schema);

    let western = [b"CREATE TABLE caf".as_slice(), &[0xE9], b" (id INT);"].concat();
    let schema = read(&western, &ReadOptions::default(), &limits).unwrap();
    assert_eq!((names(&schema), schema.encoding), (vec!["caf\u{e9}".to_owned()], Encoding::Windows1252));
    assert_eq!(noted(&schema), [(class::ENCODING_GUESSED, 1, vec![])]);

    let schema = read(&western, &chosen(Encoding::Utf8), &limits).unwrap();
    assert_eq!(names(&schema), ["caf\u{fffd}"]);
    assert_eq!(noted(&schema), [(class::TEXT_NOT_VALID, 1, vec!["1"])]);

    assert_eq!(read(&utf16, &ReadOptions::default(), &limits), Err(Error::NotText));
    same(&read(&utf16, &chosen(Encoding::Utf16), &limits).unwrap());
}

#[test]
fn v23_a_script_of_data_and_an_empty_one_are_refused() {
    let refused = |script: &str| read(script.as_bytes(), &ReadOptions::default(), &Limits::default()).unwrap_err();
    let data = refused(scripts::DATA_ONLY);
    let Error::NoTables(schema) = &data else { panic!("{data:?}") };
    assert_eq!((schema.passed.data(), schema.problem_count), (1, 0));
    assert_eq!(data.to_string(), "the script has no CREATE TABLE statement that DiaCraft can read: it holds data only");
    for script in ["", "-- nothing\n/* at all */"] {
        let empty = refused(script);
        assert!(matches!(&empty, Error::NoTables(schema) if schema.passed.data() == 0), "{empty:?}");
        assert_eq!(empty.to_string(), "the script has no CREATE TABLE statement that DiaCraft can read");
    }
}

#[test]
fn v24_hostile_scripts_end_in_steps_bounded_by_their_size() {
    const MANY: usize = 1_000_000;
    let counted = |dialect: Dialect, script: &str| {
        let mut work = Work::default();
        let options = ReadOptions { dialect: Some(dialect), ..ReadOptions::default() };
        let found = read_counted(script.as_bytes(), &options, &Limits::default(), &mut work);
        let most = 16 * u64::try_from(script.len()).unwrap();
        assert!(work.bytes <= most && work.looks <= most, "{work:?} for {} bytes", script.len());
        found
    };
    let open = counted(Dialect::Other, &format!("CREATE TABLE t (id INT DEFAULT {}", "(".repeat(MANY))).unwrap();
    assert_eq!((rows(&open, "t"), column_default(&open, "t", "id")), (vec!["id : INT".to_owned()], None));
    assert_eq!(problems(&open), [(1, "list_not_closed", "t", "")]);

    let comments = counted(Dialect::PostgreSql, &"/*".repeat(MANY)).unwrap_err();
    let Error::NoTables(schema) = comments else { panic!("{comments:?}") };
    assert_eq!(problems(&schema), [(1, "comment_not_closed", "", "/*".repeat(20).as_str())]);

    for dialect in Dialect::ALL {
        assert!(matches!(counted(dialect, &"'a\n".repeat(MANY)), Err(Error::NoTables(_))));
    }
    let routine = counted(Dialect::Sqlite, &format!("CREATE TRIGGER t {}", "BEGIN ".repeat(MANY))).unwrap_err();
    let Error::NoTables(schema) = routine else { panic!("{routine:?}") };
    assert_eq!(problems(&schema), [(1, "routine_not_ended", "", "CREATE TRIGGER t BEGIN BEGIN BEGIN BEGIN")]);

    let long = counted(Dialect::Other, &format!("CREATE TABLE {}(id INT);", "n".repeat(10 * MANY))).unwrap();
    assert_eq!(long.tables[0].name, "n".repeat(Limits::default().name_chars));
    assert_eq!(noted(&long)[0].1, 1);
    assert_eq!(noted(&long)[0].0, class::TEXT_CUT);
}

#[test]
fn v25_a_quote_that_is_never_closed_costs_its_statement() {
    let schema = auto(scripts::V25);
    assert_eq!(names(&schema), ["a", "b"]);
    assert_eq!(problems(&schema), [(2, "quote_not_closed", "", "'open);")]);
    assert_eq!((schema.problems[0].code, schema.problems[0].column), (ProblemCode::QuoteNotClosed, 23));
    assert!(try_read_as(Dialect::Other, scripts::V25).is_ok());
}
