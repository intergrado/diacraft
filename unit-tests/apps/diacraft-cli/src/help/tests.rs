//! The help page of the command line: its words, and how they are written, wrapped and painted. The layout itself is tested in `diacraft-usage`, on small pages.

use super::*;
use diacraft_i18n::{Catalogs, HELP_CONTEXT, one_line};
use diacraft_usage::{Joint, Palette};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

/// Eight pieces of the page in German.
const GERMAN: &[(&str, &str)] = &[
    ("commands", "Befehle:"),
    ("mcp.about", "Betreibt den MCP-Server an Standardeingabe und Standardausgabe (JSON-RPC-Zeilen; siehe docs/mcp.md)."),
    ("mcp.headless", "eine eigene Sitzung ohne Fenster"),
    ("mcp.connect", "der Steuerkanal der laufenden Anwendung, etwa 127.0.0.1:7997"),
    (
        "mcp.automation-read-root",
        "die Dateien, die die Befehle lesen, auf diesen Ordner und seine Unterordner beschränken. Wird mit --connect abgewiesen (die Anwendung bleibt bei den Ordnern, mit denen sie gestartet wurde: `diacraft --control <port> --automation-read-root DIR`)",
    ),
    (
        "run.about",
        "Führt Befehle nacheinander in einer neuen Sitzung ohne Fenster aus und schreibt je Befehl eine JSON-Zeile. Am Anfang ist kein Dokument offen, also mit --cmd file.new beginnen.",
    ),
    ("run.cmd", "eine Befehlskennung, etwa file.new oder page.add"),
    ("run.params", "ein JSON-Objekt: die Parameter des --cmd unmittelbar davor"),
];

const JAPANESE: &str = "--headless も --connect も指定しない場合は、127.0.0.1:7997 でアプリを一度だけ探し、DiaCraft が応答すればそれを使います。応答がないか、別のプログラムが応答した場合は、ウィンドウなしで実行します。ほかのプログラムを操作することは決してありません（終了ステータスは 1 です）。";

fn look(width: Option<usize>, colour: bool) -> Look {
    Look { width, colour }
}

/// The text without its colour codes (`ESC [ ... letter`).
fn strip(text: &str) -> String {
    let mut plain = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for d in chars.by_ref() {
                if ('@'..='~').contains(&d) {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    plain
}

fn words_of(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

/// The widest line of `text`, in characters.
fn widest(text: &str) -> usize {
    text.lines().map(|line| line.chars().count()).max().unwrap_or(0)
}

// ------------------------------------------------------------------------------------------------------------------------ the English pages

/// The length and the SHA-256 of `text`: a page is held to its bytes, and a change of its words or of its layout changes these two numbers.
fn bytes_of(text: &str) -> (usize, String) {
    (text.len(), Sha256::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The page a pipe gets, and a terminal of 80 columns, plain and painted, are these bytes. A change of the help on purpose writes the new length and digest here.
#[test]
fn the_english_page_is_the_page_of_before() {
    for (look, length, digest) in [
        (look(None, false), 33_588, "994d28c60f357fe9c099c7c623fb31e563e62e278e5f9f851214069502227060"),
        (look(Some(80), false), 36_776, "b4de9edc76792be8c26e6381a8cf25958e71cf319d79a5c7d1431ee172cb9d50"),
        (look(Some(80), true), 43_049, "ee78b9afc331acec0f37b08217901c96e413b4012867a4dfb0c99f7d8558ad8b"),
    ] {
        let page = render(PAGE, look);
        assert_eq!(bytes_of(&page), (length, digest.to_owned()), "the page at {look:?} is:\n{page}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------ as written

/// The page as it is written is the entries' own text, line by line, which is what a pipe has always been given.
#[test]
fn the_real_page_as_written_has_the_text_of_every_entry_in_order() {
    let mut expected = String::new();
    let mut open = String::new(); // a paragraph as far as its pieces have gone
    for entry in PAGE {
        match *entry {
            Entry::Blank => expected.push('\n'),
            Entry::Heading { text, .. } => expected.push_str(&format!("{text}\n")),
            Entry::Lead { label, text, .. } => expected.push_str(&format!("{label} {text}\n")),
            Entry::Synopsis { text } => expected.push_str(&format!("  {text}\n")),
            Entry::Para { indent, text, goes_on, .. } => {
                open.push_str(text);
                match goes_on {
                    Some(Joint::Space) => open.push(' '),
                    Some(Joint::Line) => open.push('\n'),
                    None => {
                        for line in std::mem::take(&mut open).split('\n') {
                            expected.push_str(&format!("{}{line}\n", " ".repeat(usize::from(indent))));
                        }
                    }
                }
            }
            Entry::Row { indent, label, col, text, .. } => {
                let first = indent as usize + label.chars().count();
                let mut lines = text.split('\n');
                let head = if first < usize::from(col) {
                    format!("{}{label}{}{}", " ".repeat(indent as usize), " ".repeat(usize::from(col) - first), lines.next().unwrap_or(""))
                } else {
                    format!("{}{label}\n{}{}", " ".repeat(indent as usize), " ".repeat(usize::from(col)), lines.next().unwrap_or(""))
                };
                expected.push_str(&format!("{head}\n"));
                for line in lines {
                    expected.push_str(&format!("{}{line}\n", " ".repeat(usize::from(col))));
                }
            }
        }
    }
    assert_eq!(plain(), expected);
    assert!(plain().starts_with("Usage: diacraft-cli <command> [options]\n\nCommands:\n  diacraft-cli mcp "), "{}", plain());
    assert!(!plain().contains('\u{1b}') && plain().ends_with("\n") && !plain().ends_with("\n\n"));
}

// ------------------------------------------------------------------------------------------------------------------------ wrapped

#[test]
fn the_real_page_wrapped_has_the_words_of_the_page_and_fits_the_width() {
    let plain = plain();
    // Down to 40 columns the words are the page's; from 60 no line is wider than the terminal (the longest word of the page, a group of a usage line, is 51 columns and its indent 6).
    for width in [40, 60, 80, 100, 120] {
        let wrapped = render(PAGE, look(Some(width), false));
        assert_eq!(words_of(&wrapped), words_of(&plain), "width {width}");
        if width >= 60 {
            assert!(widest(&wrapped) <= width, "width {width}: a line of {}", widest(&wrapped));
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------ painted

#[test]
fn painting_adds_codes_and_only_codes() {
    let plain = plain();
    let painted = render(PAGE, look(None, true));
    assert!(painted.contains('\u{1b}'), "no colour");
    assert_eq!(strip(&painted), plain);
    for width in [40, 80, 120] {
        assert_eq!(strip(&render(PAGE, look(Some(width), true))), render(PAGE, look(Some(width), false)), "width {width}");
    }
    // Headings, names and places are each painted somewhere on the page.
    for style in [Palette::HEADING, Palette::LITERAL, Palette::PLACEHOLDER] {
        assert!(painted.contains(&format!("{style}")), "{style:?}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------ the table

#[test]
fn every_keyed_piece_has_its_own_key() {
    let mut seen = std::collections::HashSet::new();
    for entry in PAGE {
        let key = match *entry {
            Entry::Heading { key, .. } | Entry::Lead { key, .. } | Entry::Para { key, .. } | Entry::Row { key, .. } => key,
            Entry::Blank | Entry::Synopsis { .. } => continue,
        };
        assert!(!key.is_empty() && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-')), "{key:?}");
        assert!(seen.insert(key), "the key {key} is used twice");
    }
    assert!(seen.len() > 60, "{} keyed pieces", seen.len());
}

#[test]
fn a_row_begins_its_words_after_its_label_and_a_text_has_no_stray_spaces() {
    for entry in PAGE {
        let (text, label, indent, col) = match *entry {
            Entry::Row { text, label, indent, col, .. } => (text, Some(label), usize::from(indent), usize::from(col)),
            Entry::Para { text, .. } | Entry::Lead { text, .. } | Entry::Heading { text, .. } => (text, None, 0, 0),
            Entry::Synopsis { text } => (text, None, 0, 0),
            Entry::Blank => continue,
        };
        if let Some(label) = label {
            assert!(col > indent && col - indent <= 24, "{label}: column {col}");
            assert!(!label.contains("  ") && !label.ends_with(' '), "{label:?}");
        }
        assert!(!text.is_empty() && !text.starts_with(' ') && !text.ends_with(' ') && !text.ends_with('\n'), "{text:?}");
        for line in text.split('\n') {
            assert!(!line.is_empty() && !line.starts_with(' ') && !line.ends_with(' ') && !line.contains("  "), "a line of {text:?}: {line:?}");
        }
    }
}

#[test]
fn describe_gives_the_sentence_of_a_key_on_one_line() {
    assert_eq!(describe("export.out"), "where to write (replaced if it is there; never the drawing itself). Written whole or not at all.");
    assert!(describe("run.commands").starts_with("a file, or - for standard input, holding steps in one of two forms. A JSON array of step objects"));
    assert!(!describe("run.commands").contains('\n'));
    assert_eq!(describe("no.such.key"), "");
    assert_eq!(describe(""), "");
}

#[test]
fn the_paragraphs_of_a_command_are_its_own_and_in_order() {
    let run = paragraphs("run");
    assert_eq!(run.len(), 2, "{run:?}");
    assert!(run[0].starts_with("Runs commands one after another"));
    assert!(run[1].starts_with("A run holds at most 100000 steps"));
    assert!(paragraphs("oracle").iter().all(|p| !p.starts_with("Runs commands")));
    assert_eq!(paragraphs("nonesuch"), Vec::<String>::new());
    // A command whose name begins another's does not take its paragraphs.
    assert!(paragraphs("man").iter().all(|p| !p.contains("completion script")));
}

#[test]
fn a_message_is_its_english_until_a_catalogue_stands_in() {
    assert_eq!(message("t.k", "English words"), "English words");
}

/// A row of a catalog holds a piece of the page, and a translator works on pieces of a readable size: a longer paragraph is written in several.
#[test]
fn no_piece_is_longer_than_a_translator_can_take() {
    for entry in PAGE {
        let text = match *entry {
            Entry::Lead { text, .. } | Entry::Para { text, .. } | Entry::Row { text, .. } | Entry::Heading { text, .. } => text,
            Entry::Blank | Entry::Synopsis { .. } => continue,
        };
        assert!(one_line(text).chars().count() <= 900, "{text:?}");
    }
}

#[test]
fn a_paragraph_in_pieces_is_one_paragraph_to_a_script_and_a_manual_page() {
    let convert = paragraphs("convert");
    assert_eq!(convert.len(), 2, "{convert:?}");
    assert!(convert[0].starts_with("Converts the drawing") && convert[0].ends_with("is said in a sentence on standard error."), "{}", convert[0]);
    assert_eq!(describe("convert.about"), convert[0]);
    assert!(describe("compare.about").contains("With --results FILE.csv"), "the last piece is there too");
    assert_eq!(
        summary("export.about"),
        "Writes one page of the drawing FILE as a picture, a vector file or a PDF, by the extension of PATH: .png, .jpg, .gif, .tif, .bmp, .emf, .wmf, .svg or .pdf"
    );
}

// ------------------------------------------------------------------------------------------------------------------------ another language

/// The words of the piece `key` of the page, as the table has them.
fn english_of(key: &str) -> &'static str {
    PAGE.iter()
        .find_map(|entry| match *entry {
            Entry::Heading { key: at, text } | Entry::Para { key: at, text, .. } | Entry::Row { key: at, text, .. } if at == key => Some(text),
            _ => None,
        })
        .unwrap()
}

/// A catalog of `code` with a row of the help for each of `pieces`: the key of a piece of the page and its words.
fn catalog(code: &str, pieces: &[(&str, &str)]) -> Catalogs {
    let rows: String = pieces.iter().map(|(key, words)| format!("cli\t{}\t{words}\n", one_line(english_of(key)).replace('\\', "\\\\"))).collect();
    Catalogs::from_owned(code, &rows)
}

/// What a lookup in `catalogs` gives for the English of a piece.
fn looked_up(catalogs: &Catalogs, code: &str, english: &'static str) -> Cow<'static, str> {
    let found = catalogs.lang(code).and_then(|lang| catalogs.get(lang, HELP_CONTEXT, &one_line(english)).map(str::to_owned));
    found.map_or(Cow::Borrowed(english), Cow::Owned)
}

fn german(_key: &'static str, english: &'static str) -> Cow<'static, str> {
    static CATALOGS: LazyLock<Catalogs> = LazyLock::new(|| catalog("de", GERMAN));
    looked_up(&CATALOGS, "de", english)
}

fn japanese(_key: &'static str, english: &'static str) -> Cow<'static, str> {
    static CATALOGS: LazyLock<Catalogs> = LazyLock::new(|| catalog("ja", &[("mcp.note1", JAPANESE)]));
    looked_up(&CATALOGS, "ja", english)
}

/// The columns `line` takes on a terminal: what is at or past the ideographic space is two wide, as every character of the Japanese here.
fn columns(line: &str) -> usize {
    line.chars().map(|c| if c >= '\u{3000}' { 2 } else { 1 }).sum()
}

#[test]
fn a_german_page_from_a_small_catalog() {
    let painted = |width| diacraft_usage::render(PAGE, look(width, true), german);
    for width in [60, 80, 120] {
        let page = diacraft_usage::render(PAGE, look(Some(width), false), german);
        assert!(page.contains("Befehle:") && page.contains("eine eigene Sitzung ohne Fenster"), "{page}");
        assert!(page.lines().all(|line| columns(line) <= width), "width {width}: {page}");
        assert_eq!(strip(&painted(Some(width))), page, "width {width}: paint adds codes and only codes");
    }
    // The names a person types keep their paint in the translated words: an option, and a command line in backticks.
    let literal = Palette::LITERAL;
    let page = painted(Some(120));
    assert!(page.contains(&format!("{literal}--connect{literal:#} abgewiesen")), "{page}");
    assert!(page.contains(&format!("{literal}`diacraft")), "{page}");
}

#[test]
fn a_japanese_paragraph_is_broken_between_its_characters() {
    for width in [60, 80] {
        let page = diacraft_usage::render(PAGE, look(Some(width), false), japanese);
        assert!(page.lines().all(|line| columns(line) <= width), "width {width}: {page}");
        let lines: Vec<&str> = page.lines().skip_while(|line| !line.contains("指定しない")).take_while(|line| !line.trim().is_empty()).collect();
        let para: Vec<&str> =
            lines.iter().take_while(|line| line.starts_with("      ") && !line.contains("The other commands")).map(|line| line.trim()).collect();
        assert!(para.len() >= 3, "width {width}: {page}");
        let without_blanks = |text: &str| text.split_whitespace().collect::<String>();
        assert!(without_blanks(&para.concat()).ends_with(&without_blanks("（終了ステータスは 1 です）。")), "width {width}: {para:?}");
        for line in &para {
            assert!(!line.starts_with(['、', '。', '）']) && !line.ends_with('（'), "width {width}: {line:?}");
        }
    }
}
