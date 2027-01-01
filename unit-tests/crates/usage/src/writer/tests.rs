//! The layout of a page, as written, wrapped and painted, on small pages made for the purpose.

use super::*;
use crate::{Joint, blank, heading, lead, para, para_goes_on, row, synopsis, usage, variable};

fn look(width: Option<usize>, colour: bool) -> Look {
    Look { width, colour }
}

fn render_of(page: &[Entry], look: Look) -> String {
    render(page, look, crate::english)
}

fn words_of(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

/// The widest line of `text`, in characters.
fn widest(text: &str) -> usize {
    text.lines().map(|line| line.chars().count()).max().unwrap_or(0)
}

// ------------------------------------------------------------------------------------------------------------------------ as written

#[test]
fn a_row_is_padded_to_its_column() {
    let page = [row("t.out", 8, "--out PATH", 24, "where to write")];
    assert_eq!(render_of(&page, look(None, false)), "        --out PATH      where to write\n");
    // A label that just fits leaves one space; the column is where the words begin, not a number of spaces.
    let page = [row("t.fonts", 8, "--bundled-fonts", 24, "the bundled faces")];
    assert_eq!(render_of(&page, look(None, false)), "        --bundled-fonts the bundled faces\n");
    // One row of the page has always been a space short of its column (`--via diacraft`, whose words begin at 23).
    let page = [row("t.via", 8, "--via diacraft", 23, "the trip")];
    assert_eq!(render_of(&page, look(None, false)), "        --via diacraft the trip\n");
}

#[test]
fn a_label_too_long_for_its_column_leaves_the_words_to_the_next_line() {
    let page = [row("t.root", 8, "--automation-read-root DIR", 24, "keep the files\nto this folder")];
    assert_eq!(
        render_of(&page, look(None, false)),
        "        --automation-read-root DIR\n                        keep the files\n                        to this folder\n"
    );
}

#[test]
fn the_lines_of_a_description_hang_at_the_column() {
    let page = [row("t.cmds", 8, "--commands SRC", 24, "a file, or - for standard input,\nholding steps")];
    assert_eq!(
        render_of(&page, look(None, false)),
        "        --commands SRC  a file, or - for standard input,\n                        holding steps\n"
    );
}

#[test]
fn a_paragraph_keeps_the_line_breaks_its_text_has_at_its_indent() {
    let page = [para("t.p", 6, "first line\nsecond line")];
    assert_eq!(render_of(&page, look(None, false)), "      first line\n      second line\n");
    let page = [blank(), heading("t.h", "Commands:"), synopsis("diacraft-cli mcp [--headless]")];
    assert_eq!(render_of(&page, look(None, false)), "\nCommands:\n  diacraft-cli mcp [--headless]\n");
}

#[test]
fn a_lead_puts_its_heading_before_its_words_and_hangs_the_rest_at_no_indent() {
    let page = [lead("t.fonts", "Fonts:", "`run` and `export` read\nthe fonts once.")];
    assert_eq!(render_of(&page, look(None, false)), "Fonts: `run` and `export` read\nthe fonts once.\n");
    let page = [usage("t.usage", "Usage:", "diacraft-cli <command> [options]")];
    assert_eq!(render_of(&page, look(None, false)), "Usage: diacraft-cli <command> [options]\n");
}

#[test]
fn an_environment_variable_is_a_row_like_an_option() {
    let page = [variable("t.env", 2, "RUST_LOG", 17, "what is logged")];
    assert_eq!(render_of(&page, look(None, false)), "  RUST_LOG       what is logged\n");
}

// ------------------------------------------------------------------------------------------------------------------------ wrapped

#[test]
fn a_paragraph_is_wrapped_at_the_width_and_keeps_its_indent() {
    let page = [para("t.p", 6, "one two three four five six seven eight nine ten\neleven twelve")];
    let wrapped = render_of(&page, look(Some(24), false));
    for line in wrapped.lines() {
        assert!(line.starts_with("      ") && !line.starts_with("       "), "{line:?}");
        assert!(line.chars().count() <= 24, "{line:?}");
    }
    assert!(wrapped.lines().count() > 2, "{wrapped}");
    assert_eq!(words_of(&wrapped), words_of("one two three four five six seven eight nine ten eleven twelve"));
    // The line break of the text is no break of the wrapped page: the words flow.
    assert_eq!(render_of(&page, look(Some(200), false)), "      one two three four five six seven eight nine ten eleven twelve\n");
}

#[test]
fn a_word_wider_than_the_room_is_left_to_overflow_on_a_line_of_its_own() {
    let page = [para("t.p", 2, "see /a/very/long/path/that/does/not/fit/anywhere now")];
    let wrapped = render_of(&page, look(Some(20), false));
    assert_eq!(wrapped, "  see\n  /a/very/long/path/that/does/not/fit/anywhere\n  now\n");
}

#[test]
fn a_wrapped_row_keeps_its_label_and_hangs_the_words_at_the_column() {
    let page = [row("t.r", 8, "--out PATH", 24, "where to write (replaced if it is there; never the drawing itself)")];
    let wrapped = render_of(&page, look(Some(50), false));
    let lines: Vec<&str> = wrapped.lines().collect();
    assert!(lines[0].starts_with("        --out PATH      where to write"), "{wrapped}");
    for line in &lines[1..] {
        assert!(line.starts_with(&" ".repeat(24)) && !line.starts_with(&" ".repeat(25)), "{line:?}");
    }
    assert!(widest(&wrapped) <= 50, "{wrapped}");
}

#[test]
fn a_wrapped_label_that_is_too_long_still_leaves_its_words_to_the_next_line() {
    let page = [row("t.r", 8, "--automation-read-root DIR", 24, "keep the files to this folder and the folders in it")];
    let wrapped = render_of(&page, look(Some(50), false));
    assert!(wrapped.starts_with("        --automation-read-root DIR\n                        keep the files"), "{wrapped}");
}

#[test]
fn a_bracket_group_of_a_usage_line_is_not_broken_and_the_rest_hangs_at_6() {
    let page = [synopsis("diacraft-cli roundtrip FILE --out PATH --via diacraft [--edit cell|move | --move DX,DY] [--bundled-fonts]")];
    let wrapped = render_of(&page, look(Some(50), false));
    assert!(wrapped.contains("[--edit cell|move | --move DX,DY]"), "a group is one word: {wrapped}");
    let lines: Vec<&str> = wrapped.lines().collect();
    assert!(lines[0].starts_with("  diacraft-cli roundtrip"), "{wrapped}");
    for line in &lines[1..] {
        assert!(line.starts_with("      ") && !line.starts_with("       "), "{line:?}");
    }
    assert!(lines.len() > 1 && widest(&wrapped) <= 50, "{wrapped}");
}

#[test]
fn a_lead_is_wrapped_after_its_heading_with_the_rest_at_no_indent() {
    let page = [lead("t.f", "Fonts:", "`run` and `export` and `convert` read the machine's fonts once, at the start")];
    let wrapped = render_of(&page, look(Some(30), false));
    assert!(wrapped.starts_with("Fonts: `run` and `export` and\n"), "{wrapped}");
    assert!(wrapped.lines().skip(1).all(|line| !line.starts_with(' ')), "{wrapped}");
}

// ------------------------------------------------------------------------------------------------------------------------ pieces that go on

#[test]
fn a_paragraph_that_goes_on_is_written_as_one_with_a_blank_or_a_line_break_between() {
    let page = [
        para_goes_on("t.a", 2, Joint::Line, "one."),
        para_goes_on("t.a.2", 2, Joint::Space, "two"),
        para("t.a.3", 2, "three"),
        para("t.b", 2, "four"),
    ];
    assert_eq!(render_of(&page, look(None, false)), "  one.\n  two three\n  four\n");
    assert_eq!(render_of(&page, look(Some(40), false)), "  one. two three\n  four\n");
    // A piece that goes on into nothing is a paragraph of its own.
    let page = [para_goes_on("t.c", 0, Joint::Line, "alone"), blank()];
    assert_eq!(render_of(&page, look(None, false)), "alone\n\n");
}

#[test]
fn two_wide_characters_stand_together_with_nothing_between_the_pieces() {
    let page = [para_goes_on("t.a", 0, Joint::Line, "図形を動かします。"), para("t.a.2", 0, "次の図形も同じです。")];
    assert_eq!(render_of(&page, look(None, false)), "図形を動かします。次の図形も同じです。\n");
}

#[test]
fn a_japanese_paragraph_is_broken_between_wide_characters_and_no_mark_is_left_on_the_wrong_side() {
    let text = "図形を右へ動かします（ここでは一つ）。次に「保存」を選びます。";
    let page = [para("t.p", 2, text)];
    for width in [8, 10, 11, 20] {
        let wrapped = render_of(&page, look(Some(width), false));
        assert!(wrapped.lines().count() > 1, "width {width}: {wrapped}");
        for line in wrapped.lines() {
            assert!(line.width() <= width, "width {width}: {line:?}");
            let words = line.trim_start();
            assert!(!words.starts_with(['。', '）', '」']), "width {width}: {line:?} begins with a closing mark");
            assert!(!words.ends_with(['（', '「']), "width {width}: {line:?} ends with an opening mark");
        }
        assert_eq!(wrapped.lines().map(str::trim_start).collect::<String>(), text, "width {width}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------ painted

#[test]
fn a_heading_is_painted_whole_and_a_backtick_name_with_its_backticks() {
    let page = [heading("t.h", "Commands:"), para("t.p", 0, "run `diacraft-cli run` or --cmd now")];
    let painted = render_of(&page, look(None, true));
    let heading_style = Palette::HEADING;
    let literal = Palette::LITERAL;
    assert!(painted.starts_with(&format!("{heading_style}Commands:{heading_style:#}\n")), "{painted:?}");
    assert!(painted.contains(&format!("{literal}`diacraft-cli run`{literal:#}")), "{painted:?}");
    assert!(painted.contains(&format!("{literal}--cmd{literal:#}")), "{painted:?}");
}
