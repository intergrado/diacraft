//! What `document` was asked: the drawing, the file to write, and the choices of the report by the keys of `process.document`.

use clap::ArgMatches;
use serde_json::{Map, Value};

use super::{flag, many, one, page_value, single_file};

/// The words `--order` takes.
const ORDERS: [&str; 3] = ["flow", "name", "drawing"];

/// The words `--paper` takes.
const PAPERS: [&str; 2] = ["a4", "letter"];

/// The words `--kinds` takes, with a comma between them.
const KINDS: [&str; 4] = ["activities", "gateways", "events", "data"];

/// Each flag that leaves something out or changes it, and the choice it makes.
const SWITCHES: [(&str, &str, bool); 7] = [
    ("portrait", "landscape", false),
    ("no-notes", "annotations", false),
    ("black-and-white", "black_and_white", true),
    ("no-contents", "contents", false),
    ("no-shape-data", "shape_data", false),
    ("used-resources", "unused_resources", false),
    ("no-saved", "saved", false),
];

/// What `document` was asked.
#[derive(Debug, PartialEq)]
pub struct DocumentArgs {
    /// The drawing to read.
    pub file: String,
    /// `--out PATH`: where to write; its ending gives the type.
    pub out: String,
    /// `--page N`, once for each page: the pages' numbers, from 1, as `export` counts them; none is the command's own choice.
    pub pages: Vec<usize>,
    /// The other choices given, by the keys of `process.document`.
    pub choices: Map<String, Value>,
}

impl DocumentArgs {
    /// What `sub` was given.
    pub(super) fn read(sub: &ArgMatches) -> Result<DocumentArgs, String> {
        let pages = many(sub, "page")?.iter().map(|value| page_value(value)).collect::<Result<Vec<_>, _>>()?;
        let mut choices = Map::new();
        for (option, key) in [("title", "title"), ("subtitle", "subtitle")] {
            if let Some(text) = one(sub, option)? {
                choices.insert(key.to_owned(), Value::from(text));
            }
        }
        if let Some(value) = one(sub, "order")? {
            choices.insert("order".to_owned(), Value::from(word_of(&value, &ORDERS, "--order must be `flow`, `name` or `drawing`")?));
        }
        if let Some(value) = one(sub, "paper")? {
            choices.insert("paper".to_owned(), Value::from(word_of(&value, &PAPERS, "--paper must be `a4` or `letter`")?));
        }
        if let Some(value) = one(sub, "kinds")? {
            let refusal = "--kinds takes activities, gateways, events and data, with a comma between them";
            let kinds: Result<Vec<Value>, String> = value.split(',').map(|kind| word_of(kind, &KINDS, refusal).map(Value::from)).collect();
            choices.insert("kinds".to_owned(), Value::from(kinds?));
        }
        for (name, key, value) in SWITCHES {
            if flag(sub, name)? {
                choices.insert(key.to_owned(), Value::from(value));
            }
        }
        let file = single_file(sub, "`document` takes one drawing: a second file was given")?;
        let file = file.ok_or_else(|| "nothing to document: give the drawing's file".to_owned())?;
        let out = one(sub, "out")?.ok_or_else(|| "nowhere to write: give --out PATH, a file that ends in .html, .htm, .pdf or .docx".to_owned())?;
        let ending = std::path::Path::new(&out).extension().and_then(|e| e.to_str());
        if !ending.is_some_and(|ending| ["html", "htm", "pdf", "docx"].iter().any(|taken| ending.eq_ignore_ascii_case(taken))) {
            return Err(
                "--out must end in .html, .htm, .pdf or .docx: a process document is written as a web page, a PDF or a Word document".to_owned()
            );
        }
        Ok(DocumentArgs { file, out, pages, choices })
    }
}

/// `value` as one of `words`, in any letter case, else the refusal `refusal`.
fn word_of(value: &str, words: &[&'static str], refusal: &str) -> Result<&'static str, String> {
    let value = value.trim();
    words.iter().find(|word| value.eq_ignore_ascii_case(word)).copied().ok_or_else(|| refusal.to_owned())
}
