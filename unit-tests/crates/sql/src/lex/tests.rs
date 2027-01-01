//! How each dialect cuts a text into words, quoted texts, comments and marks.

use super::*;

/// The tokens of `text`, each as its kind and its text, up to its end or a text that is never closed.
fn tokens(dialect: Dialect, text: &str) -> Vec<(Kind, &str)> {
    let source = Source { text, dialect };
    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();
    loop {
        let token = lexer.next();
        if token.kind == Kind::End {
            return tokens;
        }
        tokens.push((token.kind, source.raw(&token)));
        if matches!(token.kind, Kind::Unclosed(_)) {
            return tokens;
        }
    }
}

fn texts(dialect: Dialect, text: &str) -> Vec<&str> {
    tokens(dialect, text).into_iter().map(|(_, text)| text).collect()
}

/// What the one token of `text` stands for.
fn value(dialect: Dialect, text: &str) -> String {
    let source = Source { text, dialect };
    let token = Lexer::new(source).next();
    assert_eq!(source.raw(&token), text);
    source.characters(&token).collect()
}

#[test]
fn words_numbers_and_marks_stand_apart() {
    use Kind::{Close, Comma, Delimiter, Equals, Mark, Number, Open, Period, Word};
    let found = tokens(Dialect::Other, "a_1.b$ = (12, 1st) <\u{e9}a@#;");
    let expected = [
        (Word, "a_1"),
        (Period, "."),
        (Word, "b$"),
        (Equals, "="),
        (Open, "("),
        (Number, "12"),
        (Comma, ","),
        (Word, "1st"),
        (Close, ")"),
        (Mark, "<"),
        (Word, "\u{e9}a@#"),
        (Delimiter, ";"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_token_has_its_line_and_whether_it_is_the_first_of_it() {
    let mut lexer = Lexer::new(Source { text: "a 'x\r\ny' b\r/* c\n*/ d\n\n  e", dialect: Dialect::Other });
    let found: Vec<(usize, bool)> = (0..5).map(|_| lexer.next()).map(|token| (token.line, token.first)).collect();
    assert_eq!(found, [(1, true), (1, false), (2, false), (4, true), (6, true)]);
    assert_eq!((lexer.next().kind, lexer.next().kind), (Kind::End, Kind::End));
}

#[test]
fn comments_are_white_space_in_the_way_of_each_dialect() {
    let text = "a --b\nc # d\ne /* f /* g */ h */ i";
    let of = |dialect| texts(dialect, text).join(" ");
    assert_eq!(of(Dialect::PostgreSql), "a c # d e i");
    assert_eq!(of(Dialect::SqlServer), "a c # d e i");
    assert_eq!(of(Dialect::Sqlite), "a c # d e h * / i");
    assert_eq!(of(Dialect::Oracle), "a c # d e h * / i");
    assert_eq!(of(Dialect::Other), "a c # d e h * / i");
    assert_eq!(of(Dialect::MySql), "a - - b c e h * / i");
    assert_eq!(texts(Dialect::MySql, "a -- b\n--\nc--"), ["a", "c"]);
}

#[test]
fn a_versioned_comment_is_text_of_the_script_in_mysql_only() {
    let text = "/*!50001 a */ /*M!100100 b */ /*! c /* d */ */ e */";
    assert_eq!(texts(Dialect::MySql, text), ["a", "b", "c", "e", "*", "/"]);
    assert_eq!(texts(Dialect::MySql, "/*!5000012 */"), ["2"], "a version has six digits at most");
    assert_eq!(texts(Dialect::PostgreSql, "/*!50001 a */ b"), ["b"]);
    let mut lexer = Lexer::new(Source { text: "/*! a", dialect: Dialect::MySql });
    lexer.next();
    assert_eq!(lexer.open_versioned().map(|open| (open.start, open.line)), Some((0, 1)));
}

#[test]
fn a_string_ends_where_its_dialect_says() {
    for dialect in Dialect::ALL {
        assert_eq!(value(dialect, "'it''s'"), "it's", "{dialect:?}");
        assert_eq!(value(dialect, "N'a'"), "a", "{dialect:?}");
        assert_eq!(value(dialect, "_utf8'a'"), "a", "{dialect:?}");
        assert_eq!(value(dialect, "U&'a'"), "a", "{dialect:?}");
    }
    assert_eq!(value(Dialect::MySql, r"'it\'s\n\\'"), "it's\n\\");
    assert_eq!(value(Dialect::MySql, r#""it\"s""#), "it\"s");
    assert_eq!(texts(Dialect::Other, r"'a\' b"), [r"'a\'", "b"]);
    assert_eq!(texts(Dialect::PostgreSql, r"'a\' E'b\' c' d"), [r"'a\'", r"E'b\' c'", "d"]);
    assert_eq!(value(Dialect::PostgreSql, r"E'b\' c'"), "b' c");
    assert_eq!(texts(Dialect::Other, "date'x' 'y''"), ["date", "'x'", "'y''"]);
    assert_eq!(tokens(Dialect::Other, "'y''").last().map(|(kind, _)| *kind), Some(Kind::Unclosed(Quote::Single)));
}

#[test]
fn a_string_goes_on_after_a_line_end_in_postgresql_only() {
    assert_eq!(value(Dialect::PostgreSql, "'a''b' \n 'c' \r\n\t'd'"), "a'bcd");
    assert_eq!(texts(Dialect::PostgreSql, "'a' 'b'"), ["'a'", "'b'"]);
    assert_eq!(texts(Dialect::Other, "'a'\n'b'"), ["'a'", "'b'"]);
    let open = tokens(Dialect::PostgreSql, "'a'\n'b");
    assert_eq!(open, [(Kind::String, "'a'"), (Kind::Unclosed(Quote::Single), "'b")]);
}

#[test]
fn a_dollar_quote_holds_any_text_in_postgresql() {
    assert_eq!(value(Dialect::PostgreSql, "$$it's; $x$ --$$"), "it's; $x$ --");
    assert_eq!(value(Dialect::PostgreSql, "$a_1$ $$ $A_1$ $a_1$"), " $$ $A_1$ ");
    assert_eq!(texts(Dialect::PostgreSql, "a$b$c $1 $ $x"), ["a$b$c", "$", "1", "$", "$", "x"]);
    assert_eq!(tokens(Dialect::PostgreSql, "$x$ $y$").last().map(|(kind, _)| *kind), Some(Kind::Unclosed(Quote::Dollar)));
    assert_eq!(texts(Dialect::Other, "$$a$$"), ["$", "$", "a$$"]);
}

#[test]
fn an_alternative_quote_holds_quotes_in_oracle() {
    for (text, inside) in
        [("q'[it's]'", "it's"), ("Q'{a}b}'", "a}b"), ("nq'<a>'", "a"), ("q'(a)'", "a"), ("q'!it's!'", "it's"), ("q'\u{e9}a\u{e9}'", "a")]
    {
        assert_eq!(value(Dialect::Oracle, text), inside);
    }
    assert_eq!(texts(Dialect::Other, "q'[a]'"), ["q", "'[a]'"]);
    assert_eq!(tokens(Dialect::Oracle, "q'[a").last().map(|(kind, _)| *kind), Some(Kind::Unclosed(Quote::Single)));
}

#[test]
fn a_name_in_quotes_has_its_closing_mark_doubled() {
    for dialect in Dialect::ALL {
        assert_eq!(value(dialect, "\"a \"\"b\"\"\""), "a \"b\"", "{dialect:?}");
        assert_eq!(value(dialect, "`a``b`"), "a`b", "{dialect:?}");
    }
    for dialect in [Dialect::SqlServer, Dialect::Sqlite, Dialect::Other] {
        assert_eq!(value(dialect, "[a]]b [c]"), "a]b [c", "{dialect:?}");
    }
    assert_eq!(value(Dialect::PostgreSql, "U&\"d\\0061t\""), "d\\0061t", "the escapes stay as they stand");
}

#[test]
fn a_bracket_is_a_mark_where_no_name_may_stand() {
    for dialect in [Dialect::PostgreSql, Dialect::MySql, Dialect::Oracle] {
        assert_eq!(texts(dialect, "[a]"), ["[", "a", "]"], "{dialect:?}");
    }
    assert_eq!(texts(Dialect::SqlServer, "a[] TABLE[b].[c]"), ["a", "[", "]", "TABLE", "[b]", ".", "[c]"]);
    assert_eq!(
        texts(Dialect::Other, "a[] a[b] f(x)[c] TABLE[b].[c] d [3] ([e]"),
        ["a", "[", "]", "a", "[", "b", "]", "f", "(", "x", ")", "[", "c", "]", "TABLE", "[b]", ".", "[c]", "d", "[", "3", "]", "(", "[e]"]
    );
}

#[test]
fn a_delimiter_that_was_set_ends_a_word() {
    let source = Source { text: "END$$ a; b$$c", dialect: Dialect::MySql };
    let long = "\u{e9}".repeat(100);
    let mut lexer = Lexer::new(source);
    lexer.set_delimiter("$$");
    let found: Vec<(Kind, &str)> = (0..7).map(|_| lexer.next()).map(|token| (token.kind, source.raw(&token))).collect();
    let expected = [
        (Kind::Word, "END"),
        (Kind::Delimiter, "$$"),
        (Kind::Word, "a"),
        (Kind::Mark, ";"),
        (Kind::Word, "b"),
        (Kind::Delimiter, "$$"),
        (Kind::Word, "c"),
    ];
    assert_eq!(found, expected);
    lexer.set_delimiter(";");
    assert!(!lexer.delimiter_changed());
    lexer.set_delimiter(&long);
    assert!(lexer.delimiter_changed(), "a long one is cut between characters");
}

#[test]
fn the_reading_goes_on_once_for_each_kind_of_quote() {
    // The line of each quote that is never closed, and whether the reading went on after it.
    let of = |dialect, text| {
        let mut lexer = Lexer::new(Source { text, dialect });
        let mut restarts = Restarts::default();
        let mut found = Vec::new();
        loop {
            let token = lexer.next();
            match token.kind {
                Kind::Unclosed(quote) => {
                    let again = restarts.go_on(&mut lexer, &token, quote);
                    found.push((token.line, again));
                    if !again {
                        return found;
                    }
                }
                Kind::End => return found,
                _ => {}
            }
        }
    };
    assert_eq!(of(Dialect::Other, "a 'b\nc \"d\ne 'f\ng"), [], "a quote closes at the next of its kind, on whatever line");
    assert_eq!(of(Dialect::Other, "a \"b\nc 'd\ne"), [(1, true), (2, true)]);
    assert_eq!(of(Dialect::MySql, "a 'b\nc \\'d \"e\nf"), [(1, true), (2, false)], "an escaped quote closes none, and opens one after a restart");
}

#[test]
fn a_go_line_may_have_a_count_and_a_comment() {
    let is_go = |text: &str| {
        let mut lexer = Lexer::new(Source { text, dialect: Dialect::SqlServer });
        lexer.next();
        lexer.is_go_line()
    };
    assert!(["GO", "go ", "Go 5", "GO -- x", "GO 2 /* x */ ", "GO /* x\n */ a", "GO\r\na"].into_iter().all(is_go));
    assert!(!["GO a", "GO 5 a", "GO /* x */ a", "GO;"].into_iter().any(is_go));
}

#[test]
fn lines_are_taken_whole_up_to_each_kind_of_line_end() {
    let mut lexer = Lexer::new(Source { text: "a\nb\r\n\rc", dialect: Dialect::Other });
    let lines: Vec<&str> = std::iter::from_fn(|| lexer.take_line()).collect();
    assert_eq!((lines, lexer.line), (vec!["a", "b", "", "c"], 4));
}
