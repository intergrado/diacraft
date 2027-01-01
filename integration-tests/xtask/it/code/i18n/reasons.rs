//! The reasons of `cargo xtask i18n`: which literals of the engine and the window are the words of a reason, the rows they make, and what is refused.

use std::path::Path;

use xtask::code::i18n::areas::{Line, lines};
use xtask::code::i18n::reasons::{Lists, REASON, REASON_COUNT, Reasons};

/// A source of the engine.
const ENGINE: &str = "crates/engine/src/cmd/example.rs";

/// A file that defines errors.
const ERRORS: &str = "crates/opc/src/error.rs";

/// The reasons of the source `text`, with nothing in the lists.
fn read(text: &str) -> Reasons {
    read_with(ENGINE, text, &Lists::default())
}

fn read_with(path: &str, text: &str, lists: &Lists) -> Reasons {
    Reasons::of(&[(path.to_owned(), text.to_owned())], lists).expect("the lists read")
}

/// The reasons of the file `text` whose errors' own words are read.
fn read_errors(text: &str) -> Reasons {
    read_with(ERRORS, text, &Lists { files: lines("i18n/app/reasons.txt", ERRORS), ..Lists::default() })
}

/// The rows, each as its context and its English text.
fn rows(reasons: &Reasons) -> Vec<(&str, &str)> {
    reasons.rows.keys().map(|(context, english)| (context.as_str(), english.as_str())).collect()
}

/// The English texts of the rows of `text`, all of the context of a reason. Nothing may be wrong with it.
fn texts(text: &str) -> Vec<String> {
    let reasons = read(text);
    assert_eq!(reasons.problems, Vec::<String>::new());
    rows(&reasons).into_iter().map(|(context, english)| (context == REASON).then(|| english.to_owned()).expect("a row of another context")).collect()
}

/// What is wrong with the one text of `reasons`, without its place.
fn faults(reasons: &Reasons) -> Vec<&str> {
    assert!(reasons.rows.is_empty(), "a text with a fault makes no row: {:?}", reasons.rows);
    reasons.problems.iter().map(|problem| problem.split_once("`: ").map_or(problem.as_str(), |(_, fault)| fault)).collect()
}

fn not_yet(prefix: &str) -> Vec<Line> {
    lines("i18n/app/not-yet/reasons-cmd.txt", prefix)
}

#[test]
fn the_words_of_every_reason_call_are_a_row() {
    for call in ["bad", "failed", "Problem::bad", "Problem::failed", "cannot_open", "stencil_unavailable", "not_loaded", "changed_on_disk", "Err"] {
        assert_eq!(texts(&format!("fn f() {{ {call}(\"x\", \"the page has no shapes\") }}")), ["the page has no shapes"], "{call}");
    }
    for call in ["ok_or", "ok_or_else", "map_err"] {
        assert_eq!(texts(&format!("fn f() {{ found.{call}(|| \"the page has no shapes\")? }}")), ["the page has no shapes"], "{call}");
    }
}

#[test]
fn a_reason_is_found_through_the_calls_that_only_pass_it_on() {
    for words in [
        "\"the page has no shapes\".to_owned()",
        "\"the page has no shapes\".into()",
        "String::from(\"the page has no shapes\")",
        "format!(\"the page has no shapes\")",
        "Some(\"the page has no shapes\")",
        "Refusal::Asked(\"the page has no shapes\")",
        "empty.then(|| \"the page has no shapes\")",
        "if a { \"the page has no shapes\" } else { b }",
        "match a { A::B => \"the page has no shapes\", _ => b }",
    ] {
        assert_eq!(texts(&format!("fn f() {{ Err({words}) }}")), ["the page has no shapes"], "{words}");
    }
}

#[test]
fn a_text_that_goes_to_another_call_is_no_reason() {
    for source in [
        "fn f() { log(\"the page has no shapes\") }",
        "fn f() { Err(lookup(\"the page has no shapes\")) }",
        "fn f() { Err(format!(\"{}\", lookup(\"the page has no shapes\"))) }",
        "fn f() { Err({ let part = \"the page has no shapes\"; part.len() }) }",
        "fn f() { if why == \"the page has no shapes\" { Err(why) } }",
        "fn f() { Err(match why { \"the page has no shapes\" => 1, _ => 2 }) }",
        "#[cfg(test)] mod tests { fn f() { Err(\"the page has no shapes\") } }",
    ] {
        assert_eq!(texts(source), Vec::<String>::new(), "{source}");
    }
}

#[test]
fn the_reason_and_msg_fields_of_an_error_are_rows_and_a_bug_s_words_are_none() {
    let of = |variant: &str, field: &str| {
        texts(&format!("fn f() {{ g(EngineError::{variant} {{ cmd, {field}: \"the page has no shapes\".to_owned() }}) }}"))
    };
    assert_eq!(of("Failed", "msg"), ["the page has no shapes"]);
    assert_eq!(of("BadParams", "reason"), ["the page has no shapes"]);
    assert_eq!(of("Failed", "log"), Vec::<String>::new());
    assert_eq!(of("Internal", "msg"), Vec::<String>::new());
    assert_eq!(texts("fn f() { Err(EngineError::Internal(\"the page has no shapes\")) }"), Vec::<String>::new());
}

#[test]
fn an_error_attribute_and_the_words_of_a_display_are_rows_in_a_listed_file_alone() {
    let attribute = r#"
        enum E {
            #[error("the archive is damaged: {why}")]
            Damaged { why: String },
            #[error("the archive holds more than {0} parts")]
            Parts(u32),
        }"#;
    let display = r#"
        impl fmt::Display for E {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    E::A(part) => write!(f, "the part {} has no type", part.name()),
                    E::B => f.write_str("the archive has no parts"),
                }
            }
        }"#;
    assert_eq!(rows(&read_errors(attribute)), [(REASON, "the archive holds more than {value} parts"), (REASON, "the archive is damaged: {why}")]);
    assert_eq!(rows(&read_errors(display)), [(REASON, "the archive has no parts"), (REASON, "the part {name} has no type")]);
    assert_eq!(texts(attribute), Vec::<String>::new());
    assert_eq!(texts(display), Vec::<String>::new());
    assert!(rows(&read_errors("fn f() { write!(f, \"the archive has no parts\") }")).is_empty());
}

#[test]
fn the_marker_of_a_text_and_the_marker_of_a_count_make_rows_wherever_they_stand() {
    let text = r#"
        const NOTE: &str = said!("the shadows of the shapes are left out");
        const WORD: &str = said!("shadows");
        fn f() { note(counted!(left, "{n} shape of {page} was left out", "{n} shapes of {page} were left out", page = name)) }"#;
    assert_eq!(
        rows(&read(text)),
        [
            (REASON, "shadows"),
            (REASON, "the shadows of the shapes are left out"),
            (REASON_COUNT, "{n} shape of {page} was left out|{n} shapes of {page} were left out"),
        ]
    );
}

#[test]
fn the_pair_of_a_table_is_one_row_of_a_count() {
    let text = r#"
        const CLASSES: &[(&str, (&str, &str))] = &[("a", counted!("{n} picture is not shown", "{n} pictures are not shown"))];
        fn says() -> (&'static str, &'static str) { counted!("{n} row is left out", "{n} rows are left out",) }"#;
    assert_eq!(
        rows(&read(text)),
        [(REASON_COUNT, "{n} picture is not shown|{n} pictures are not shown"), (REASON_COUNT, "{n} row is left out|{n} rows are left out")]
    );
}

#[test]
fn a_constant_that_stands_for_a_reason_gives_its_text() {
    assert_eq!(texts("const TOO_BIG: &str = \"the drawing is too big\"; fn f() { Err(TOO_BIG) }"), ["the drawing is too big"]);
    assert_eq!(texts("const TOO_BIG: &str = \"the drawing is too big\"; fn f() { g(TOO_BIG) }"), Vec::<String>::new());

    let file = |path: &str, text: &str| (path.to_owned(), text.to_owned());
    let user = file("crates/engine/src/a.rs", "fn f() { Err(TOO_BIG) }");
    let held = file("crates/engine/src/b.rs", "pub const TOO_BIG: &str = \"the drawing is too big\";");
    let other = file("crates/engine/src/c.rs", "pub const TOO_BIG: &str = \"the picture is too big\";");
    let read = |files: &[(String, String)]| Reasons::of(files, &Lists::default()).expect("the lists read").rows.len();
    assert_eq!(read(&[user.clone(), held.clone()]), 1);
    assert_eq!(read(&[user, held, other]), 0, "of two constants of one name in other files neither is the one meant");
}

#[test]
fn a_place_has_the_name_of_what_stands_in_it() {
    let found = texts(
        r#"fn f() {
            bad(format!("the page {name} has no shapes"));
            bad(format!("the layer {} has no shapes, and {} has none", layer.name().to_owned(), other.name()));
            bad(format!("the picture was not read: {}", shown(e)));
            bad(format!("the theme was not read: {e}", e = shown(e)));
            bad(format!("the style {} was not read", 1));
        }"#,
    );
    assert_eq!(
        found,
        [
            "the layer {name} has no shapes, and {name2} has none",
            "the page {name} has no shapes",
            "the picture was not read: {e}",
            "the style {value} was not read",
            "the theme was not read: {e}",
        ]
    );
}

#[test]
fn a_brace_of_the_words_is_written_twice() {
    assert_eq!(texts("fn f() { Err(\"a field stands between { and }\") }"), ["a field stands between {{ and }}"]);
    assert_eq!(texts("fn f() { Err(format!(\"a field of {name} stands between {{ and }}\")) }"), ["a field of {name} stands between {{ and }}"]);
}

#[test]
fn two_texts_that_differ_in_the_names_of_their_places_alone_are_one_row() {
    assert_eq!(
        texts("fn f() { bad(format!(\"no page is called {name}\")); bad(format!(\"no page is called {given}\")) }"),
        ["no page is called {name}"]
    );
}

#[test]
fn a_text_that_names_a_parameter_is_no_row_and_one_with_a_value_in_backticks_is() {
    assert_eq!(texts("fn f() { bad(\"`on` must be true or false\") }"), Vec::<String>::new());
    assert_eq!(texts("fn f() { bad(format!(\"`page` {id} is not in the drawing\")) }"), Vec::<String>::new());
    assert_eq!(texts("fn f() { bad(format!(\"`{name}` is not in the drawing\")) }"), ["`{name}` is not in the drawing"]);
}

#[test]
fn two_places_side_by_side_are_refused() {
    let reasons = read("\nfn f() { bad(format!(\"the page has no shape {name}{id}\")) }");
    assert_eq!(
        reasons.problems,
        [format!(
            "{ENGINE}:2: `the page has no shape {{name}}{{id}}`: two places stand side by side, so where the first value ends is not known: put words between them"
        )]
    );
    assert!(reasons.rows.is_empty());
}

#[test]
fn more_than_five_places_are_refused() {
    let with = |places: usize| {
        let named: Vec<String> = (0..places).map(|at| format!("{{p{at}}}")).collect();
        read(&format!("fn f() {{ bad(format!(\"these are not in the drawing: {}\")) }}", named.join(", ")))
    };
    assert_eq!(faults(&with(6)), ["it has 6 places, and a row has at most 5"]);
    assert_eq!(rows(&with(5)).len(), 1);
}

#[test]
fn fewer_than_ten_letters_beside_a_place_are_refused() {
    let few = read("fn f() { bad(format!(\"{name} is not text\")) }");
    assert_eq!(
        faults(&few),
        [
            "it has 9 letters of its own, fewer than 10, and would fit other texts: say more, or list it in i18n/app/english/ when only programs meet it"
        ]
    );
    assert_eq!(texts("fn f() { bad(format!(\"{name} is no number\")) }"), ["{name} is no number"]);
    assert_eq!(texts("fn f() { bad(\"not text\") }"), ["not text"], "a text with no place fits itself alone");
}

#[test]
fn a_text_with_few_letters_is_a_row_when_each_place_is_checked_or_quoted() {
    let row_of = |text: &str| read(&format!("fn f() {{ bad(format!(\"{text}\")) }}"));
    for text in ["link {n}: {why}", "field {n2}: {message}", "{why} (shape {id})", "it is {why}", "The cell is {cell}", "\\\"{name}\\\": {message}"] {
        let reasons = row_of(text);
        assert_eq!((reasons.rows.len(), reasons.problems.len()), (1, 0), "{text}: {:?}", reasons.problems);
    }
    for text in ["{name}: {why}", "link {label}: {why}"] {
        assert!(row_of(text).rows.is_empty(), "{text}: a name that is no number and is not quoted");
    }
}

#[test]
fn a_plural_made_by_hand_is_refused() {
    let fault = ["its words are chosen by a count: write two whole sentences in `counted!(n, …, …)`"];
    for source in [
        "fn f() { bad(format!(\"{n} shape{s} cannot be moved\")) }",
        "fn f() { bad(format!(\"{n} shapes {are} not in the drawing\")) }",
        "fn f() { let end = if n == 1 { \"\" } else { \"s\" }; bad(format!(\"{n} shape{end} cannot be moved\")) }",
        "fn f() { bad(format!(\"{n} {} cannot be moved\", if n == 1 { \"shape\" } else { \"shapes\" })) }",
    ] {
        let reasons = read(source);
        assert!(reasons.problems.iter().any(|problem| problem.ends_with(fault[0])), "{source}: {:?}", reasons.problems);
        assert!(reasons.rows.is_empty(), "{source}");
    }
    let arms = read("fn f() { bad(if n == 1 { \"one shape cannot be moved\".to_owned() } else { format!(\"{n} shapes cannot be moved\") }) }");
    assert_eq!(faults(&arms), [fault[0]; 2]);
    let guard = "fn f() { if shapes.len() != 1 { return Err(\"select one shape first\") } }";
    assert_eq!(texts(guard), ["select one shape first"], "a refusal for another number than one is no plural");
}

#[test]
fn the_two_texts_of_a_count_have_the_same_places() {
    let of = |one: &str, other: &str| read(&format!("fn f() {{ counted!(n, \"{one}\", \"{other}\") }}"));
    assert_eq!(
        faults(&of("{n} shape of {page} was left out", "{n} shapes were left out")),
        ["the two texts of the count have other places: both hold `{n}` and the same others"]
    );
    assert_eq!(faults(&of("the shape {id} was left out", "the shapes {id} were left out")), ["the texts of the count have no place `{n}`"]);
    assert_eq!(
        faults(&of("{n} shape was | left out", "{n} shapes were left out")),
        ["a form of the count holds a `|`, which parts the two forms in its row"]
    );
}

#[test]
fn a_place_for_a_noun_makes_a_row_for_each_noun_of_its_comment_and_is_refused_without_one() {
    let bare = read("fn f() { bad(format!(\"the drawing has no {what} of this name\")) }");
    assert_eq!(faults(&bare), ["`{what}` is a noun the code chooses: name each one above the text, `// i18n: what = page | layer | shape`"]);
    let named = "fn f() {\n    // i18n: what = page | layer | shape\n    bad(format!(\"the drawing has no {what} of this name\"))\n}";
    assert_eq!(
        texts(named),
        ["the drawing has no layer of this name", "the drawing has no page of this name", "the drawing has no shape of this name"]
    );
    assert_eq!(
        texts("fn f() { bad(format!(\"`{what}` is not in the drawing\")) }"),
        ["`{what}` is not in the drawing"],
        "a value in marks is shown as it is"
    );
}

#[test]
fn a_part_of_a_sentence_is_refused() {
    let part = read("fn f() { Err(format!(\"the picture was not read: \")) }");
    assert_eq!(faults(&part), ["it begins or ends with a blank, so it is a part of a sentence: write the whole one"]);
}

#[test]
fn a_text_of_the_english_list_is_no_row_and_one_that_no_source_holds_is_refused() {
    let list = "i18n/app/english/engine-cmd.txt";
    let source = "fn f() { bad(format!(\"{name} is not text\")) }";
    let held = Lists { english: lines(list, "# a program's value\n{} is not text\n"), ..Lists::default() };
    assert_eq!(read_with(ENGINE, source, &held), Reasons::default(), "the names of the places do not count");
    let more = Lists { english: lines(list, "{name} is not text\n{name} is no number\n"), ..Lists::default() };
    assert_eq!(read_with(ENGINE, source, &more).problems, [format!("{list}:2: no source holds `{{name}} is no number`: take the line out")]);
}

#[test]
fn a_place_not_done_yet_names_no_fault_and_a_prefix_with_none_is_refused() {
    let source = "fn f() { bad(format!(\"{name} is not text\")); bad(\"the page has no shapes\") }";
    let waiting = Lists { not_yet: not_yet("crates/engine/src/cmd"), ..Lists::default() };
    let reasons = read_with(ENGINE, source, &waiting);
    assert_eq!(reasons.problems, Vec::<String>::new());
    assert_eq!(rows(&reasons), [(REASON, "the page has no shapes")], "a text with no fault is a row there too");
    let mended = "fn f() { bad(\"the page has no shapes\") }";
    assert_eq!(
        read_with(ENGINE, mended, &waiting).problems,
        ["i18n/app/not-yet/reasons-cmd.txt:1: nothing is wrong with a reason under `crates/engine/src/cmd`: take the line out"]
    );
}

#[test]
fn the_lists_are_read_from_their_folders_and_a_misspelled_one_is_an_error() {
    let dir = crate::TempDir::new("i18n-reasons");
    dir.write(ENGINE, "fn f() { bad(format!(\"{name} is not text\")); bad(format!(\"{name} is a word\")) }");
    dir.write(ERRORS, "enum E { #[error(\"the archive has no parts\")] A }");
    dir.write("i18n/app/reasons.txt", &format!("# the errors\n{ERRORS}\n"));
    dir.write("i18n/app/english/engine-cmd.txt", "{} is not text\n");
    dir.write("i18n/app/not-yet/reasons-cmd.txt", "crates/engine/src/cmd\n");
    dir.write("i18n/app/not-yet/dialogs.txt", "dialogs/\n");
    let reasons = Reasons::read(dir.path()).expect("the lists read");
    assert_eq!(reasons.problems, Vec::<String>::new());
    assert_eq!(rows(&reasons), [(REASON, "the archive has no parts")]);

    dir.write("i18n/app/english/engin-cmd.txt", "");
    let error = Reasons::read(dir.path()).expect_err("a list that nothing reads");
    assert!(error.contains("engin-cmd.txt"), "{error}");
}

#[test]
fn a_file_of_errors_that_is_not_there_is_an_error() {
    let dir = crate::TempDir::new("i18n-reasons-gone");
    dir.write("i18n/app/reasons.txt", "crates/gone/src/error.rs\n");
    let error = Reasons::read(dir.path()).expect_err("no such file");
    assert!(error.starts_with("i18n/app/reasons.txt:1: crates/gone/src/error.rs: "), "{error}");
}

/// Ten reasons of the tree, one from each folder of the commands, the stencils, the templates, the themes and the window, are rows with the places of their files, and no list
/// of places left to do stands for the commands or the window.
#[test]
fn the_reasons_of_the_commands_are_listed() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let reasons = Reasons::read(root).expect("the lists read");
    let listed = |context: &str, english: &str| reasons.rows.get(&(context.to_owned(), english.to_owned()));
    let expected = [
        (
            REASON_COUNT,
            "the history holds {n} step to undo, fewer than the {steps} asked for|the history holds {n} steps to undo, fewer than the {steps} asked for",
            "crates/engine/src/cmd/app/edit.rs",
        ),
        (
            REASON_COUNT,
            "{n} SETF call was dropped: one edit makes at most {MAX_SETF_WRITES} SETF writes and {MAX_SETF_ROUNDS} rounds of them, so a SETF that sets itself off again stops there|{n} SETF calls were dropped: one edit makes at most {MAX_SETF_WRITES} SETF writes and {MAX_SETF_ROUNDS} rounds of them, so a SETF that sets itself off again stops there",
            "crates/engine/src/session/setf_note.rs",
        ),
        (REASON, "the drawing already holds as many masters as it can", "crates/engine/src/stencil/store/bring/refusal.rs"),
        (REASON, "This build does not provide {command}.", "crates/engine/src/template/startup_wizard.rs"),
        (
            REASON,
            "{name} is an effect and connector scheme, not a theme: use theme.effects or theme.connectors",
            "crates/engine/src/theme/schemes.rs",
        ),
        (
            REASON,
            "page {page} has no shape {id} with nth {nth} (the shapes of one ID are counted from 0)",
            "crates/engine/src/language/proof/edits.rs",
        ),
        (REASON, "An instance cannot be changed: {why}", "crates/engine/src/master_window/gone.rs"),
        (REASON, "a Quick Style is put on at most {MAX_QUICK_SHAPES} shapes at a time; {len} were named", "crates/engine/src/formatting/quick.rs"),
        (REASON, "A blur is from 0 to {most} pt.", "crates/ui-egui/src/panes/format_shape.rs"),
        (REASON, "the initials must not be blank", "crates/engine/src/cmd/comment.rs"),
    ];
    for (context, english, place) in expected {
        let row = listed(context, english).unwrap_or_else(|| panic!("no row of {context} `{english}`"));
        assert!(row.places.contains(place), "`{english}` is from {:?}, not {place}", row.places);
    }
    for list in ["i18n/app/not-yet/reasons-cmd.txt", "i18n/app/not-yet/reasons-window.txt"] {
        assert!(!root.join(list).exists(), "{list} is still there");
    }
}

/// One text of each of the twelve largest folders of the drawing is a row of the list, with the file it stands in, and nothing is left to mend of them.
#[test]
fn the_reasons_of_drawing_are_listed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let reasons = Reasons::read(root).expect("the lists read");
    let listed = [
        ("data/shapedata/typed.rs", REASON, "{text} is not a date (2026-03-04, 3/4/2026, and a time may follow: 3/4/2026 2:30 pm)"),
        (
            "container/held_by_lock.rs",
            REASON,
            "shape {member} is a member of the locked container {container}, so it cannot be disbanded: unlock the container first",
        ),
        (
            "page/layers/words.rs",
            REASON,
            "shape {id} is on layer {ix} (\"{name}\"), which is locked: a shape on a locked layer is not selected, moved or edited; unlock the layer first",
        ),
        ("connect/conn_points/words.rs", REASON, "shape {id}: its connection points are numbered past what a row can hold"),
        (
            "copy/clipboard/page_ties.rs",
            REASON_COUNT,
            "{n} shape was left out of the paste: the drawing lacks the control it shows|{n} shapes were left out of the paste: the drawing lacks the controls they show",
        ),
        ("data_graphic/data_fields.rs", REASON, "every shape with the field `{label}` is on a locked layer"),
        (
            "pen/vertices/read.rs",
            REASON,
            "shape {id} is part of a data graphic and cannot be reshaped: take the data graphic off instead (No Data Graphic, data_graphic.remove)",
        ),
        ("group/convert_group.rs", REASON, "its size is not one its SVG can be laid on"),
        ("shapeops/operand.rs", REASON, "shape {id} is on a locked layer"),
        ("sheet/sheet_rows/words.rs", REASON, "{label} rows cannot be added or deleted here"),
        ("relayout/org_style.rs", REASON, "{name}: `{cell}` is protected by GUARD, so a style cannot change it: nothing was changed"),
    ];
    for (file, context, english) in listed {
        let row = reasons.rows.get(&(context.to_owned(), english.to_owned()));
        let file = format!("crates/engine/src/draw/{file}");
        assert!(row.is_some_and(|row| row.places.contains(&file)), "no row of {file}: {english}");
    }
    let solutions = reasons.rows.get(&(REASON.to_owned(), "No sequence flow leads into a start event.".to_owned()));
    assert!(solutions.is_some_and(|row| row.places.contains("crates/engine/src/solutions/process/may_join/reason.rs")), "no row of the flows");
    assert!(!root.join("i18n/app/not-yet/reasons-draw.txt").exists(), "the drawing has nothing left to mend");
    assert_eq!(reasons.problems, Vec::<String>::new());
}
