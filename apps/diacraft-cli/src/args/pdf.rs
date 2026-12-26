//! What a published PDF is asked to hold and how it is written: read from the line into the params `file.export` takes for a PDF of a choice of pages or of options.

use clap::ArgMatches;
use diacraft_engine::shown;
use serde_json::{Map, Value, json};

use super::{Format, flag, one};

/// Each choice of the card: its option, its key of `file.export`'s `pdf` object, and what the option says of it.
const CHOICES: [(&str, &str, bool); 6] = [
    ("--color-as-black", "color_as_black", true),
    ("--no-background", "background", false),
    ("--no-properties", "properties", false),
    ("--no-tags", "tags", false),
    ("--pdf-a", "archive", true),
    ("--minimum-size", "minimum_size", true),
];

/// The most characters of a value that a refusal repeats.
const MOST_SHOWN: usize = 64;

/// The params of `file.export` that a PDF takes beyond those of a picture.
#[derive(Debug, Default, PartialEq)]
pub struct PdfParams {
    /// `scope` with `from` and `to` or with `view` (`--pages`, `--view`), `pdf` (the choices) and `name` (`--contents-name`).
    params: Map<String, Value>,
}

impl PdfParams {
    /// What `sub` was given, each value checked as it is read.
    pub(super) fn read(sub: &ArgMatches) -> Result<PdfParams, String> {
        let mut params = match (one(sub, "pages")?, one(sub, "view")?) {
            (Some(_), Some(_)) => return Err("give --pages or --view, not both: each says what goes in".to_owned()),
            (Some(pages), None) => pages_params(&pages)?,
            (None, Some(view)) => Map::from_iter([("scope".to_owned(), json!("view")), ("view".to_owned(), view_of(&view)?)]),
            (None, None) => Map::new(),
        };
        let mut choices = Map::new();
        for (option, key, value) in CHOICES {
            if flag(sub, option.trim_start_matches('-'))? {
                choices.insert(key.to_owned(), json!(value));
            }
        }
        if !choices.is_empty() {
            params.insert("pdf".to_owned(), Value::Object(choices));
        }
        if let Some(name) = one(sub, "contents-name")? {
            if name.trim().is_empty() {
                return Err("--contents-name needs a name".to_owned());
            }
            params.insert("name".to_owned(), json!(name));
        }
        Ok(PdfParams { params })
    }

    pub(super) fn is_empty(&self) -> bool {
        self.params.is_empty()
    }

    /// Whether the pages are named, so that `--page` and the page a picture is of are not asked for.
    pub(super) fn takes_own_pages(&self) -> bool {
        matches!(self.scope(), Some("all" | "custom"))
    }

    /// Whether a PDF of this, with the part `part` of `--part`, is a published file and not a picture of a page.
    pub(super) fn publishes(&self, part: Option<&str>) -> bool {
        self.scope().is_some() || self.params.contains_key("pdf") || part == Some("selection")
    }

    /// The option of the line that named the first of these.
    pub(super) fn first_named(&self) -> &'static str {
        match self.scope() {
            Some("view") => "--view",
            Some(_) => "--pages",
            None => CHOICES
                .iter()
                .find(|(_, key, _)| self.params.get("pdf").is_some_and(|pdf| pdf.get(*key).is_some()))
                .map_or("--contents-name", |&(option, _, _)| option),
        }
    }

    /// Refuses what a picture of the type `format`, with `--part` `part` and `--page` `page`, has no use for, before the drawing is read.
    pub(super) fn check(&self, format: Format, part: Option<&str>, page: Option<usize>) -> Result<(), String> {
        if self.is_empty() {
            return Ok(());
        }
        let first = self.first_named();
        if format != Format::Pdf {
            return Err(format!("{first} is for a PDF: a .{} file has no such choice", format.name()));
        }
        if let (Some(scope), Some(_)) = (self.scope(), part) {
            let own = if scope == "view" { "--view" } else { "--pages" };
            return Err(format!("give {own} or --part, not both: each says what goes in"));
        }
        if self.takes_own_pages() && page.is_some() {
            return Err("--page names one page, and --pages says which pages: give one of them (--pages 2 is the second page that prints)".to_owned());
        }
        if part == Some("content") {
            return Err(format!("{first} is not for --part content: a PDF of the content of a page is a picture and not a published file"));
        }
        if !self.publishes(part) {
            return Err(
                "--contents-name heads the contents list of a PDF published with --pages, --view, --part selection or a PDF choice".to_owned()
            );
        }
        Ok(())
    }

    /// Puts these into the params of `file.export`.
    pub(super) fn put_into(&self, params: &mut Value) {
        for (key, value) in &self.params {
            params[key] = value.clone();
        }
    }

    fn scope(&self) -> Option<&str> {
        self.params.get("scope").and_then(Value::as_str)
    }
}

/// The params of `--pages`: `all`, one page's number or a range of them, counted among the pages that print.
fn pages_params(value: &str) -> Result<Map<String, Value>, String> {
    if value == "all" {
        return Ok(Map::from_iter([("scope".to_owned(), json!("all"))]));
    }
    let bad = || format!("--pages must be `all`, a page's number from 1 or a range such as 2-3, not `{}`", shown(value, MOST_SHOWN));
    let number = |text: &str| {
        let number = text.bytes().all(|b| b.is_ascii_digit()).then(|| text.parse::<u32>().ok()).flatten();
        number.filter(|n| *n > 0).ok_or_else(bad)
    };
    let (from, to) = value.split_once('-').unwrap_or((value, value));
    let (from, to) = (number(from)?, number(to)?);
    if to < from {
        return Err(format!("--pages {} runs backwards: give the first page, then the last", shown(value, MOST_SHOWN)));
    }
    Ok(Map::from_iter([("scope".to_owned(), json!("custom")), ("from".to_owned(), json!(from)), ("to".to_owned(), json!(to))]))
}

/// The `view` of `--view`: the left, bottom, right and top of a part of a page, in inches from its lower left corner.
fn view_of(value: &str) -> Result<Value, String> {
    let bad = || "--view must be LEFT,BOTTOM,RIGHT,TOP in inches from the page's lower left corner, such as 1,2,5,4".to_owned();
    let mut sides = value.split(',').map(|side| {
        let side = side.trim();
        let number = side.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'-').then(|| side.parse::<f64>().ok()).flatten();
        number.filter(|n| n.is_finite())
    });
    let (Some(Some(left)), Some(Some(bottom)), Some(Some(right)), Some(Some(top)), None) =
        (sides.next(), sides.next(), sides.next(), sides.next(), sides.next())
    else {
        return Err(bad());
    };
    if !(left < right && bottom < top) {
        return Err(bad());
    }
    Ok(json!({ "left": left, "bottom": bottom, "right": right, "top": top }))
}
