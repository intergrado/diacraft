//! What a table's list, options and keys say.

use diacraft_sql::notes::class;
use diacraft_sql::{Action, Dialect, Schema};

use crate::support::{auto, is_clean, names, noted, pairs, problems, read_as, relationships, rows, table};

fn defaults(schema: &Schema, of: &str) -> Vec<Option<String>> {
    table(schema, of).columns.iter().map(|column| column.default.clone()).collect()
}

fn texts(expected: &[&str]) -> Vec<Option<String>> {
    expected.iter().map(|text| Some((*text).to_owned())).collect()
}

#[test]
fn quoted_names_have_their_closing_mark_doubled() {
    let schema = read_as(Dialect::Sqlite, "CREATE TABLE [a b] (`c``d` INT, \"e\"\"f\" INT, 'g''h' INT, [i[j]]k] INT);");
    assert_eq!(
        (names(&schema), rows(&schema, "a b")),
        (vec!["a b".to_owned()], ["c`d : INT", "e\"f : INT", "g'h : INT", "i[j]k : INT"].map(str::to_owned).to_vec())
    );
    is_clean(&schema);
    let schema = read_as(Dialect::Other, "CREATE TABLE [dbo].[a b] ([c d] [int], e int[], f text [3], g ARRAY[1], h [my type](3));");
    assert_eq!(rows(&schema, "a b"), ["c d : int", "e : int[]", "f : text[3]", "g : ARRAY[1]", "h : my type(3)"]);
    assert_eq!(table(&schema, "a b").schema.as_deref(), Some("dbo"));
    let schema = read_as(Dialect::PostgreSql, "CREATE TABLE U&\"d\\0061t\" (a \"char\", b \"pg_catalog\".\"int4\", $1 int, c int);");
    assert_eq!(
        (names(&schema), rows(&schema, "d\\0061t")),
        (vec!["d\\0061t".to_owned()], ["a : char", "b : pg_catalog.int4", "c : int"].map(str::to_owned).to_vec())
    );
    assert_eq!(problems(&schema), [(1, "element_not_read", "d\\0061t", "$1 int")]);
}

#[test]
fn a_string_is_a_name_in_sqlite_only() {
    let script = "CREATE TABLE a ('b' INT, c INT);";
    assert_eq!(rows(&read_as(Dialect::Sqlite, script), "a"), ["b : INT", "c : INT"]);
    let schema = read_as(Dialect::Other, script);
    assert_eq!((rows(&schema, "a"), problems(&schema)), (vec!["c : INT".to_owned()], vec![(1, "string_for_name", "a", "'b'")]));
}

#[test]
fn unquoted_names_take_the_characters_of_every_product() {
    let schema = read_as(Dialect::SqlServer, "CREATE TABLE Pr\u{fc}f_1$ (#a INT, @b INT, c#$1 INT, 1st INT, \u{65e5}\u{672c} INT);");
    assert_eq!(rows(&schema, "Pr\u{fc}f_1$"), ["#a : INT", "@b : INT", "c#$1 : INT", "1st : INT", "\u{65e5}\u{672c} : INT"]);
    is_clean(&schema);
}

#[test]
fn characters_that_could_make_a_name_read_as_another_are_taken_out() {
    let schema = auto("CREATE TABLE \"a\u{202e}b\nc\" (\"d\u{7}\" INT, e my\u{2066}type DEFAULT 'x\ty\n  z');");
    assert_eq!((names(&schema), rows(&schema, "abc")), (vec!["abc".to_owned()], vec!["d : INT".to_owned(), "e : mytype".to_owned()]));
    assert_eq!(table(&schema, "abc").columns[1].default.as_deref(), Some("'x y z'"));
}

#[test]
fn a_name_has_a_schema_and_a_database_and_use_sets_the_part_left_out() {
    let script =
        "USE shop;\nCREATE TABLE x (id INT);\nCREATE TABLE db . s . y (id INT);\nCREATE TABLE server.db.s.z (id INT);\nCREATE TABLE db..w (id INT);";
    let parts = |schema: &Schema| {
        let part = |text: &Option<String>| text.clone().unwrap_or_default();
        schema.tables.iter().map(|table| format!("{}|{}|{}", part(&table.database), part(&table.schema), table.name)).collect::<Vec<_>>()
    };
    assert_eq!(parts(&read_as(Dialect::SqlServer, script)), ["shop||x", "db|s|y", "db|s|z", "db||w"]);
    let script = "USE `a`;\nCREATE TABLE t (id INT PRIMARY KEY);\nUSE b;\nCREATE TABLE t (id INT PRIMARY KEY, t INT REFERENCES a.t);\nALTER TABLE t ADD u INT;";
    let schema = read_as(Dialect::MySql, script);
    assert_eq!((names(&schema), schema.tables[1].columns.len()), (vec!["a.t".to_owned(), "b.t".to_owned()], 3));
    assert_eq!(relationships(&schema), ["b.t → a.t 0..n, 0..1, dashed"]);
}

#[test]
fn the_words_before_table_are_passed_over_but_those_of_a_table_that_does_not_last() {
    let script = "CREATE UNLOGGED TABLE a (id INT);\nCREATE GLOBAL TEMPORARY TABLE b (id INT);\nCREATE OR REPLACE FOREIGN TABLE c (id INT) SERVER s OPTIONS (x 'y');\n\
        CREATE LOCAL TEMP TABLE d (id INT);\nCREATE PRIVATE TEMPORARY TABLE e (id INT);\nCREATE TABLE #f (id INT);\nCREATE VIRTUAL TABLE g USING fts5(x, y);\n\
        ALTER TABLE d ADD x INT;\nCREATE UNIQUE INDEX i ON #f (id);";
    let schema = auto(script);
    assert_eq!(names(&schema), ["a", "b", "c"]);
    assert_eq!(noted(&schema), [(class::COLUMNS_UNKNOWN, 1, vec!["g"]), (class::TEMPORARY_PASSED, 3, vec!["d", "e", "#f"])]);
    assert_eq!(problems(&schema), [], "a change to a table that is not drawn is not a mistake");
}

#[test]
fn a_table_can_have_no_column() {
    let schema = auto("CREATE TABLE t ();");
    assert_eq!((names(&schema), rows(&schema, "t").len()), (vec!["t".to_owned()], 0));
    is_clean(&schema);
}

#[test]
fn columns_may_be_called_as_clauses_are() {
    let script = "CREATE TABLE t (key INT, check INT, period INT, index VARCHAR(3), unique INT, like_it INT, foreign INT, primary INT, spatial TEXT, exclude INT, KEY varchar (10), not_null INT);";
    let schema = auto(script);
    let called: Vec<&str> = table(&schema, "t").columns.iter().map(|column| column.name.as_str()).collect();
    assert_eq!(called, ["key", "check", "period", "index", "unique", "like_it", "foreign", "primary", "spatial", "exclude", "not_null"]);
    assert_eq!(noted(&schema), [(class::COLUMN_REPEATED, 1, vec!["t.KEY"])], "KEY and a type with a length is a column");
}

#[test]
fn table_constraints_and_indexes_are_no_columns() {
    let script = "CREATE TABLE t (a INT, b INT, c INT,\n  CONSTRAINT x CHECK (a > 1), CHECK (b > 1), CHECK NOT FOR REPLICATION (c > 1), EXCLUDE USING gist (a WITH =),\n  \
        INDEX i (a), KEY k USING BTREE (b), INDEX (c), KEY j (a DESC, b), FULLTEXT KEY f (a), SPATIAL INDEX (b), VECTOR INDEX v (c), FULLTEXT g (a),\n  \
        PERIOD FOR SYSTEM_TIME (a, b), SUPPLEMENTAL LOG DATA (ALL) COLUMNS);";
    let schema = auto(script);
    assert_eq!(rows(&schema, "t"), ["a : INT", "b : INT", "c : INT"]);
    assert_eq!(table(&schema, "t").unique_keys, [[0; 0]; 0]);
    is_clean(&schema);
}

#[test]
fn unique_constraints_of_every_form_make_key_sets() {
    let script = "CREATE TABLE t (a INT, b INT, c INT,\n  UNIQUE (a), UNIQUE KEY (b), UNIQUE INDEX i USING HASH (c), UNIQUE k (a, b), UNIQUE NONCLUSTERED (a ASC, c DESC) WITH (x = 1),\n  \
        UNIQUE NULLS NOT DISTINCT (b, c), CONSTRAINT z UNIQUE CLUSTERED (c, b), INDEX j UNIQUE NONCLUSTERED (a, b, c), UNIQUE (b(20) COLLATE x, a), UNIQUE (lower(a)));";
    let schema = auto(script);
    let expected: [&[usize]; 9] = [&[0], &[1], &[2], &[0, 1], &[0, 2], &[1, 2], &[2, 1], &[0, 1, 2], &[1, 0]];
    assert_eq!(table(&schema, "t").unique_keys, expected);
    is_clean(&schema);
}

#[test]
fn a_constraint_may_have_no_name() {
    let schema = read_as(
        Dialect::MySql,
        "CREATE TABLE t (a INT, b INT, CONSTRAINT PRIMARY KEY (a), CONSTRAINT UNIQUE (b), CONSTRAINT FOREIGN KEY (b) REFERENCES t (a));",
    );
    assert_eq!(rows(&schema, "t"), ["PK a : INT !", "—", "FK b : INT"]);
    assert_eq!((relationships(&schema), schema.foreign_keys[0].name.as_deref()), (vec!["t → t 0..1, 0..1, dashed".to_owned()], None));
    is_clean(&schema);
}

#[test]
fn a_type_is_the_text_up_to_the_first_clause() {
    let script = "CREATE TABLE t (a DOUBLE PRECISION NOT NULL, b timestamp ( 3 ) /* x */ without  time zone, c numeric( 10 , 2 ) unsigned ZEROFILL COMMENT 'n', d character varying (5) CHARACTER SET latin1,\n  \
        e INTERVAL DAY(2) TO SECOND WITH LOCAL TIME ZONE WITHOUT SYSTEM VERSIONING, f enum('a, b' , 'c') COLLATE x, g NATIONAL CHARACTER, h dbo . thing ENCRYPT, i);";
    let schema = auto(script);
    let expected = [
        "a : DOUBLE PRECISION !",
        "b : timestamp(3) without time zone",
        "c : numeric(10, 2) unsigned ZEROFILL",
        "d : character varying(5)",
        "e : INTERVAL DAY(2) TO SECOND WITH LOCAL TIME ZONE",
        "f : enum('a, b', 'c')",
        "g : NATIONAL CHARACTER",
        "h : dbo.thing",
        "i",
    ];
    assert_eq!(rows(&schema, "t"), expected);
    is_clean(&schema);
}

#[test]
fn a_default_is_its_text_up_to_the_next_clause() {
    let script = "CREATE TABLE t (a INT DEFAULT -1 NOT NULL, b INT DEFAULT NULL UNIQUE, c TEXT DEFAULT (lower('NOT NULL') || 'x') CHECK (c <> ''), d TIMESTAMP DEFAULT now() ON UPDATE now(),\n  \
        e INT DEFAULT ON NULL 5, f INT DEFAULT nextval('s'::regclass) NOT NULL, g INT DEFAULT NOT NULL);";
    let schema = auto(script);
    let expected = texts(&["-1", "NULL", "(lower('NOT NULL') || 'x')", "now()", "5", "nextval('s'::regclass)", "NOT"]);
    assert_eq!(defaults(&schema, "t"), expected);
    let required: Vec<bool> = table(&schema, "t").columns.iter().map(|column| column.required).collect();
    assert_eq!(required, [true, false, false, false, false, true, false]);
}

#[test]
fn computed_and_identity_columns_have_the_type_they_give() {
    let script = "CREATE TABLE t (a INT GENERATED ALWAYS AS IDENTITY (START WITH 1) PRIMARY KEY, b INT GENERATED BY DEFAULT ON NULL AS IDENTITY, c AS (a + b) PERSISTED NOT NULL, d AS a * 2,\n  \
        e INT GENERATED ALWAYS AS (a * 2) STORED, f INT AS (b) VIRTUAL COMMENT 'half');";
    let schema = auto(script);
    assert_eq!(rows(&schema, "t"), ["PK a : INT !", "—", "b : INT", "c !", "d", "e : INT", "f : INT"]);
    assert_eq!((defaults(&schema, "t"), table(&schema, "t").columns[5].comment.as_deref()), (vec![None; 6], Some("half")));
    is_clean(&schema);
}

#[test]
fn key_alone_is_the_primary_key_in_mysql_only() {
    let script = "CREATE TABLE t (a INT AUTO_INCREMENT KEY, b INT UNIQUE KEY);";
    assert_eq!(rows(&read_as(Dialect::MySql, script), "t"), ["PK a : INT !", "—", "b : INT"]);
    let schema = read_as(Dialect::Other, script);
    assert_eq!((rows(&schema, "t"), &table(&schema, "t").unique_keys), (vec!["a : INT".to_owned(), "b : INT".to_owned()], &vec![vec![1]]));
}

#[test]
fn constraints_may_use_an_index_made_before() {
    let script = "CREATE TABLE t (a INT, b INT);\nCREATE UNIQUE INDEX CONCURRENTLY IF NOT EXISTS t_a ON ONLY t USING btree (a text_ops DESC NULLS LAST) INCLUDE (b);\nCREATE UNIQUE INDEX t_b ON t (b);\n\
        ALTER TABLE t ADD CONSTRAINT p PRIMARY KEY USING INDEX t_a;\nALTER TABLE t ADD UNIQUE USING INDEX T_B;\nALTER TABLE t ADD UNIQUE USING INDEX nope;";
    let schema = auto(script);
    assert_eq!(rows(&schema, "t"), ["PK a : INT !", "—", "b : INT"]);
    assert_eq!(problems(&schema), [(6, "index_unknown", "t", "nope")]);
}

#[test]
fn a_table_made_from_another_has_the_columns_its_list_names() {
    let script = "CREATE TABLE a (x, y) AS SELECT 1, 2;\nCREATE TABLE b SELECT 1;\nCREATE TABLE c LIKE a;\nCREATE TABLE d OF kind (id WITH OPTIONS);\nCREATE TABLE e ENGINE=InnoDB AS (SELECT 1);\n\
        CREATE TABLE f (id INT) WITH (fillfactor=70) AS TABLE a;\nCREATE TABLE g (id INT) PARTITION BY RANGE (id);\nCREATE TABLE h (id INT) STORED AS orc;";
    let schema = auto(script);
    assert_eq!(names(&schema), ["a", "b", "c", "d", "e", "f", "g", "h"]);
    assert_eq!((rows(&schema, "a"), rows(&schema, "d").len(), rows(&schema, "f").len()), (vec!["x".to_owned(), "y".to_owned()], 0, 1));
    assert_eq!(noted(&schema), [(class::COLUMNS_UNKNOWN, 6, vec!["a", "b", "c", "d", "e"])]);
}

#[test]
fn a_change_adds_what_its_clauses_say() {
    let script = "CREATE TABLE t (a INT);\nCREATE TABLE p (id INT PRIMARY KEY);\n\
        ALTER ONLINE IGNORE TABLE t ADD COLUMN b INT FIRST, ADD c INT AFTER a, ADD UNIQUE KEY k (c), ADD KEY (a), ENGINE=InnoDB, COMMENT='x';\n\
        ALTER TABLE IF EXISTS ONLY t * ADD d INT NOT NULL, e INT DEFAULT 1, CONSTRAINT f FOREIGN KEY (e) REFERENCES p;\n\
        ALTER TABLE t ADD (g INT, h INT UNIQUE);\nALTER TABLE t WITH NOCHECK ADD PRIMARY KEY (a);\nALTER TABLE t OWNER TO me, ENABLE KEYS, CHECK CONSTRAINT f;\nALTER TABLE t ADD PARTITION (PARTITION q VALUES LESS THAN (9));";
    let schema = auto(script);
    assert_eq!(rows(&schema, "t"), ["PK a : INT !", "—", "b : INT", "c : INT", "d : INT !", "FK e : INT", "g : INT", "h : INT"]);
    let called: Vec<&str> = table(&schema, "t").columns.iter().map(|column| column.name.as_str()).collect();
    assert_eq!(called, ["b", "a", "c", "d", "e", "g", "h"]);
    assert_eq!((relationships(&schema), &table(&schema, "t").unique_keys), (vec!["t → p 0..n, 0..1, dashed".to_owned()], &vec![vec![2], vec![6]]));
    is_clean(&schema);
}

#[test]
fn a_change_of_a_column_takes_effect() {
    let script = "CREATE TABLE t (a INT NOT NULL DEFAULT 1, b INT, c INT NOT NULL, d INT DEFAULT 2, e INT NOT NULL);\n\
        ALTER TABLE t ALTER COLUMN a DROP NOT NULL, ALTER a DROP DEFAULT, ALTER COLUMN b SET DATA TYPE varchar(3) USING b::varchar, ALTER COLUMN b SET DEFAULT 'x', ALTER b SET STATISTICS 5;\n\
        ALTER TABLE t ALTER COLUMN c bigint;\nALTER TABLE t ALTER COLUMN d decimal(5, 2) NOT NULL;\nALTER TABLE t ALTER e TYPE text COLLATE \"C\";\nALTER TABLE t ALTER INDEX i INVISIBLE;\nALTER TABLE t ALTER COLUMN nope SET NOT NULL;";
    let schema = auto(script);
    assert_eq!(rows(&schema, "t"), ["a : INT", "b : varchar(3)", "c : bigint", "d : decimal(5, 2) !", "e : text !"]);
    assert_eq!(defaults(&schema, "t"), [None, Some("'x'".to_owned()), None, Some("2".to_owned()), None]);
    assert_eq!(problems(&schema), [(7, "column_unknown", "t", "nope")]);
    // PostgreSQL's cast above makes brackets marks, so SQL Server's names in them stand in a script of their own.
    let schema = read_as(Dialect::SqlServer, "CREATE TABLE [t] ([d] [int] NOT NULL);\nALTER TABLE [t] ALTER COLUMN [d] [decimal](5, 2);");
    assert_eq!(rows(&schema, "t"), ["d : decimal(5, 2)"]);
}

#[test]
fn what_a_modified_definition_leaves_out_goes_in_mysql_and_stays_in_oracle() {
    let script = "CREATE TABLE t (id INT, a INT NOT NULL DEFAULT 1, PRIMARY KEY (id));\nALTER TABLE t MODIFY id BIGINT, MODIFY COLUMN a TEXT;";
    let schema = read_as(Dialect::MySql, script);
    assert_eq!((rows(&schema, "t"), defaults(&schema, "t")), (["PK id : BIGINT !", "—", "a : TEXT"].map(str::to_owned).to_vec(), vec![None, None]));
    let script = "CREATE TABLE t (id INT, a INT NOT NULL DEFAULT 1, b INT);\nALTER TABLE t MODIFY (a DEFAULT 2, b NOT NULL);\nALTER TABLE t MODIFY a TEXT NULL;";
    let schema = read_as(Dialect::Oracle, script);
    assert_eq!(
        (rows(&schema, "t"), defaults(&schema, "t")[1].as_deref()),
        (["id : INT", "a : TEXT", "b : INT !"].map(str::to_owned).to_vec(), Some("2"))
    );
}

#[test]
fn a_change_that_is_not_followed_is_told_and_those_beside_it_are_read() {
    let script = "CREATE TABLE t (a INT, b INT);\nALTER TABLE t DROP COLUMN a, ADD c INT, CHANGE b bb INT, DROP CONSTRAINT x, DROP PRIMARY KEY, DROP FOREIGN KEY f, SET SCHEMA s, INHERIT p, ATTACH PARTITION q FOR VALUES IN (1),\n\
        DROP INDEX i, NO INHERIT p, SET TABLESPACE z, DROP a, RENAME TO u, DROP CHECK k, ADD d INT;";
    let schema = auto(script);
    assert_eq!(rows(&schema, "t"), ["a : INT", "b : INT", "c : INT", "d : INT"]);
    let cases = vec!["2: DROP COLUMN a", "2: CHANGE b bb INT", "2: DROP CONSTRAINT x", "2: DROP PRIMARY KEY", "2: DROP FOREIGN KEY f"];
    assert_eq!(noted(&schema), [(class::CHANGE_NOT_FOLLOWED, 10, cases)]);
}

#[test]
fn a_change_to_a_table_that_is_not_there_is_told_only_when_it_would_change_the_drawing() {
    let script = "CREATE TABLE a (id INT);\nALTER TABLE seq OWNER TO me;\nALTER TABLE x.b ADD c INT, ADD d INT;\nCREATE UNIQUE INDEX i ON c (id);\nCOMMENT ON TABLE d IS 'x';\nDROP TABLE e;";
    let schema = auto(script);
    assert_eq!(noted(&schema), [(class::TABLE_UNKNOWN, 2, vec!["3: x.b", "4: c"])]);
}

#[test]
fn comments_are_set_and_taken_away_and_the_last_one_counts() {
    let script = "CREATE TABLE s.t (a INT COMMENT 'one', b INT, c INT) COMMENT 'table';\nCOMMENT ON COLUMN s.t.a IS NULL;\nCOMMENT ON COLUMN t.b IS 'first';\nCOMMENT ON COLUMN t.b IS $$it's\r\n\tthis$$;\n\
        COMMENT ON COLUMN t.nope IS 'x';\nCOMMENT ON TABLE t IS '';\nCOMMENT ON INDEX i IS 'x';";
    let schema = read_as(Dialect::PostgreSql, script);
    let comments: Vec<_> = table(&schema, "t").columns.iter().map(|column| column.comment.as_deref()).collect();
    assert_eq!((table(&schema, "t").comment.as_deref(), comments), (None, vec![None, Some("it's\n this"), None]));
    is_clean(&schema);
}

#[test]
fn extended_properties_are_read_by_place_and_by_name() {
    let script = "CREATE TABLE dbo.t (a int, b int, c int)\nGO\nEXECUTE sp_addextendedproperty 'MS_Description', 'by place', 'user', dbo, 'table', t, 'column', a\nGO\n\
        EXEC [sys].[sp_addextendedproperty] @level2name = N'b', @value = N'by ''name''', @name = N'ms_description', @level2type = N'COLUMN', @level0type = N'SCHEMA', @level0name = N'dbo', @level1type = N'TABLE', @level1name = N't'\nGO\n\
        EXEC sp_addextendedproperty N'Caption', N'no', N'SCHEMA', N'dbo', N'TABLE', N't', N'COLUMN', N'c'\nGO\nEXEC sp_addextendedproperty N'MS_Description', N'no', N'SCHEMA', N'dbo', N'VIEW', N't'\nGO\n\
        EXEC sp_addextendedproperty N'MS_Description', @v, N'SCHEMA', N'dbo', N'TABLE', N't'\nGO\nEXEC sp_help t\nGO\n";
    let schema = read_as(Dialect::SqlServer, script);
    let comments: Vec<_> = table(&schema, "t").columns.iter().map(|column| column.comment.as_deref()).collect();
    assert_eq!((comments, table(&schema, "t").comment.as_deref()), (vec![Some("by place"), Some("by 'name'"), None], None));
    is_clean(&schema);
}

#[test]
fn a_drop_takes_away_each_table_it_names() {
    let script = "CREATE TABLE a (id INT PRIMARY KEY);\nCREATE TABLE b (id INT PRIMARY KEY, a INT REFERENCES a);\nCREATE TABLE c (id INT, b INT REFERENCES b);\nDROP TABLE IF EXISTS b, nope, a CASCADE CONSTRAINTS;\nCREATE TABLE a (z INT);";
    let schema = auto(script);
    assert_eq!((names(&schema), rows(&schema, "a")), (vec!["c".to_owned(), "a".to_owned()], vec!["z : INT".to_owned()]));
    assert_eq!(noted(&schema), [(class::PARENT_UNKNOWN, 1, vec!["c: b"])]);
}

#[test]
fn a_foreign_key_has_its_clauses_in_any_order() {
    let script = "CREATE TABLE p (a INT, b INT, UNIQUE (a, b));\nCREATE TABLE c (x INT, y INT,\n  FOREIGN KEY k (x, y) REFERENCES p (a, b) NOT DEFERRABLE INITIALLY IMMEDIATE ON UPDATE SET DEFAULT MATCH FULL ON DELETE RESTRICT NOT VALID,\n  \
        z INT FOREIGN KEY REFERENCES p (a) DEFERRABLE ON DELETE NO ACTION NOT NULL);";
    let schema = auto(script);
    let facts: Vec<_> =
        schema.foreign_keys.iter().map(|key| (pairs(&schema, key), key.on_delete, key.on_update, key.optional, key.parent_places.clone())).collect();
    let expected = [
        ("z = a".to_owned(), Some(Action::NoAction), None, false, vec![0]),
        ("x, y = a, b".to_owned(), Some(Action::Restrict), Some(Action::SetDefault), true, vec![0, 1]),
    ];
    assert_eq!(facts, [expected[1].clone(), expected[0].clone()]);
    is_clean(&schema);
}

#[test]
fn a_repeated_definition_differs_only_when_a_quoted_name_does() {
    let script = "CREATE TABLE a (x INT, X INT, \"X\" INT, \"y\" INT, y INT);\nCREATE TABLE A (id INT);\nCREATE TABLE \"A\" (id INT);\nCREATE TABLE s.a (id INT);\nCREATE TABLE S.a (id INT);";
    let schema = auto(script);
    assert_eq!(schema.tables.iter().map(|table| table.line).collect::<Vec<_>>(), [1, 3, 4]);
    assert_eq!(rows(&schema, "a"), ["x : INT", "X : INT", "y : INT"]);
    assert_eq!(noted(&schema), [(class::TABLE_REPEATED, 2, vec!["2: A", "5: a"]), (class::COLUMN_REPEATED, 2, vec!["a.X", "a.y"])]);
}

#[test]
fn a_replaced_table_stands_where_the_old_one_stood() {
    let schema = auto("CREATE TABLE a (id INT PRIMARY KEY);\nCREATE TABLE b (a INT REFERENCES a);\nCREATE OR REPLACE TABLE a (id INT, UNIQUE (id));");
    assert_eq!((names(&schema), rows(&schema, "a")), (vec!["a".to_owned(), "b".to_owned()], vec!["id : INT".to_owned()]));
    assert_eq!(noted(&schema), [(class::PARENT_KEY_UNKNOWN, 1, vec!["b: a"])], "the new one has no primary key");
}

#[test]
fn a_key_keeps_the_columns_it_can() {
    let schema = auto("CREATE TABLE t (a INT, PRIMARY KEY (nope, b, a), UNIQUE (c, no), NOT NULL no);\nALTER TABLE t ADD b INT, ADD c INT;");
    assert_eq!(rows(&schema, "t"), ["PK b : INT !", "PK a : INT !", "—", "c : INT"], "a constraint may name a column made later");
    assert_eq!(table(&schema, "t").unique_keys, [[2]]);
    let told: Vec<(&str, &str)> = problems(&schema).into_iter().map(|(_, code, _, found)| (code, found)).collect();
    assert_eq!(told, [("primary_key_column_unknown", "nope"), ("unique_column_unknown", "no"), ("column_unknown", "no")]);
}
