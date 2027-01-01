//! The paint found from the words: running words, a usage line and a label.

use super::*;

fn roles(spans: &[(Role, &str)]) -> Vec<(Role, String)> {
    spans.iter().map(|(role, text)| (*role, (*text).to_owned())).collect()
}

fn pair(role: Role, text: &str) -> (Role, String) {
    (role, text.to_owned())
}

#[test]
fn prose_marks_the_options_and_the_names_in_backticks_and_nothing_else() {
    assert_eq!(
        roles(&prose("use --out PATH and `diacraft-cli run`, not -x1, a-b, non-empty, JSON-RPC, -, -- or --9")),
        [
            pair(Role::Plain, "use "),
            pair(Role::Literal, "--out"),
            pair(Role::Plain, " PATH and "),
            pair(Role::Literal, "`diacraft-cli run`"),
            pair(Role::Plain, ", not -x1, a-b, non-empty, JSON-RPC, -, -- or --9"),
        ]
    );
    assert_eq!(
        roles(&prose("(--bundled-fonts) and -h, -V.")),
        [
            pair(Role::Plain, "("),
            pair(Role::Literal, "--bundled-fonts"),
            pair(Role::Plain, ") and "),
            pair(Role::Literal, "-h"),
            pair(Role::Plain, ", "),
            pair(Role::Literal, "-V"),
            pair(Role::Plain, "."),
        ]
    );
    // `--out=PATH` is the option and then its value; a path with a dash in it is no option; a backtick with no mate marks nothing.
    assert_eq!(roles(&prose("--out=a-b ./a/--b it's `loose")), [pair(Role::Literal, "--out"), pair(Role::Plain, "=a-b ./a/--b it's `loose")]);
    assert_eq!(roles(&prose("")), []);
    assert_eq!(roles(&prose("plain words")), [pair(Role::Plain, "plain words")]);
}

#[test]
fn a_usage_line_marks_names_and_the_places_a_person_fills_in() {
    let spans = usage_spans("diacraft-cli export FILE --out PATH [--text text|outlines] DX,DY <command> [options] FILE|- REPORTS...", 2);
    let names: Vec<(Role, &str)> = spans.iter().copied().filter(|(role, _)| *role != Role::Plain).collect();
    assert_eq!(
        names,
        [
            (Role::Literal, "diacraft-cli"),
            (Role::Literal, "export"),
            (Role::Placeholder, "FILE"),
            (Role::Literal, "--out"),
            (Role::Placeholder, "PATH"),
            (Role::Literal, "--text"),
            (Role::Literal, "text"),
            (Role::Literal, "outlines"),
            (Role::Placeholder, "DX,DY"),
            (Role::Placeholder, "<command>"),
            (Role::Placeholder, "options"),
            (Role::Placeholder, "FILE"),
            (Role::Placeholder, "REPORTS"),
        ]
    );
    // The brackets, bars, dashes and dots between are plain, and the text is all there, in order.
    assert_eq!(
        spans.iter().map(|(_, text)| *text).collect::<String>(),
        "diacraft-cli export FILE --out PATH [--text text|outlines] DX,DY <command> [options] FILE|- REPORTS..."
    );
}

#[test]
fn an_option_label_marks_its_option_and_its_place_and_a_comma_is_plain() {
    let spans = usage_spans("-V, --version", 0);
    assert_eq!(roles(&spans), [pair(Role::Literal, "-V"), pair(Role::Plain, ","), pair(Role::Plain, " "), pair(Role::Literal, "--version")]);
    // A variable's name is a name, wholly, and so are two of them.
    let spans = usage_spans("A_ROOT, B_ROOT", usize::MAX);
    assert_eq!(roles(&spans), [pair(Role::Literal, "A_ROOT"), pair(Role::Plain, ","), pair(Role::Plain, " "), pair(Role::Literal, "B_ROOT")]);
}

#[test]
fn an_option_that_stands_against_a_wide_letter_is_painted() {
    assert_eq!(roles(&prose("値は--outで指定します")), [pair(Role::Plain, "値は"), pair(Role::Literal, "--out"), pair(Role::Plain, "で指定します")]);
    assert_eq!(roles(&prose("-hで")), [pair(Role::Literal, "-h"), pair(Role::Plain, "で")]);
}
