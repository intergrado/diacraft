//! The words of every warning the reader gives: a person reads them in the window's list, so none holds a term of the file or of the program's own parts.

use std::fs;
use std::path::Path;

/// The words no person can use: the terms of the file and of the program's own parts.
const JARGON: [&str; 9] = ["element", "attribute", "namespace", "prefix", "markup", "writer", "reader", "model", "specification"];

/// The calls that give a warning.
const MARKERS: [&str; 3] = [".warn(", ".warn_once(", ".warn_counted("];

/// Whether `words` holds a `name:name`, as a file spells an element or an attribute.
fn joined_by_a_colon(words: &str) -> bool {
    let chars: Vec<char> = words.chars().collect();
    chars.windows(3).any(|w| w[1] == ':' && w[0].is_alphabetic() && w[2].is_alphabetic())
}

/// Whether `words` holds one of our own ids: a capital `R`, `V`, `Q`, `E` or `P` and digits.
fn holds_an_id(words: &str) -> bool {
    let chars: Vec<char> = words.chars().collect();
    chars.windows(2).any(|w| matches!(w[0], 'R' | 'V' | 'Q' | 'E' | 'P') && w[1].is_ascii_digit())
}

/// The string literal at the head of `rest`, which starts with a quote, as Rust reads it, and how many bytes it takes. A `\` before the end of a
/// line takes the line break and the space before the next words with it.
fn literal(rest: &str) -> (String, usize) {
    let mut out = String::new();
    let mut chars = rest.char_indices().skip(1).peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return (out, at + 1),
            '\\' => match chars.next() {
                Some((_, '\n')) => {
                    while chars.peek().is_some_and(|(_, c)| c.is_whitespace()) {
                        chars.next();
                    }
                }
                Some((_, other)) => out.push(other),
                None => break,
            },
            c => out.push(c),
        }
    }
    (out, rest.len())
}

/// The sentences of the call whose arguments start `rest`, as far as its closing bracket: every string literal but the class, which is the first argument when it is a literal.
fn of_call(rest: &str) -> Vec<String> {
    let class_is_literal = rest.trim_start().starts_with('"');
    let mut found = Vec::new();
    let (mut at, mut depth) = (0, 1_usize);
    while let Some(c) = rest.get(at..).and_then(|tail| tail.chars().next()) {
        match c {
            '"' => {
                let (words, taken) = literal(&rest[at..]);
                found.push(words);
                at += taken;
                continue;
            }
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        at += c.len_utf8();
    }
    if class_is_literal && !found.is_empty() {
        found.remove(0);
    }
    found
}

/// The sentences `source` gives as warnings, with no comment counted.
fn sentences(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for marker in MARKERS {
        for (at, _) in source.match_indices(marker) {
            let line_start = source[..at].rfind('\n').map_or(0, |n| n + 1);
            if !source[line_start..at].trim_start().starts_with("//") {
                found.extend(of_call(&source[at + marker.len()..]));
            }
        }
    }
    found
}

/// Reads every `.rs` file under `folder` into `into`.
fn read_sources(folder: &Path, into: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read_sources(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn every_warning_of_a_read_is_in_words_a_person_can_read() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = vec![fs::read_to_string(src.join("read.rs")).unwrap()];
    read_sources(&src.join("read"), &mut sources);
    let found: Vec<String> = sources.iter().flat_map(|source| sentences(source)).collect();
    assert!(found.len() > 70, "the walk found the sentences of the reader: {}", found.len());
    let mut wrong = Vec::new();
    for words in &found {
        let lower = words.to_lowercase();
        let why = if words.contains('`') {
            "a backtick"
        } else if ["office:", "draw:", "text:", ".xml"].iter().any(|gone| words.contains(gone)) || joined_by_a_colon(words) {
            "a name of the file"
        } else if holds_an_id(words) {
            "one of our ids"
        } else if lower.split(|c: char| !c.is_alphanumeric()).any(|word| JARGON.iter().any(|term| word == *term || word == format!("{term}s"))) {
            "a term of the file or of our parts"
        } else if words.split_whitespace().count() > 40 {
            "more than 40 words"
        } else if !(words.starts_with(|c: char| c.is_lowercase() || c.is_ascii_digit() || c == '{') || words.starts_with("DiaCraft")) {
            "a capital first letter"
        } else if words.ends_with('.') {
            "a full stop at the end"
        } else {
            continue;
        };
        wrong.push(format!("{why}: {words}"));
    }
    assert!(wrong.is_empty(), "warnings a person cannot read: {wrong:#?}");
}
