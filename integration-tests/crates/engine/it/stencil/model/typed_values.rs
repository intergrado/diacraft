//! **Over every built-in master: a format never stands on a text.** Each master is put into an empty drawing by its gesture, in US and in metric units, and every Shape Data row, User cell
//! and text field of what it made is read. A row or field of type number, date, duration or currency, or with a picture for numbers or dates, holds no text, and `FORMAT` and `FORMATEX` are
//! given no text to show through such a picture: a picture does nothing to a text.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, all_masters};
use serde_json::{Value, json};

use crate::stencil::drop_sizes::{Page, blank, put};

macro_rules! shards {
    ($($name:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_shard($n);
            }
        )*
    };
}

shards!(typed_values_0 => 0, typed_values_1 => 1, typed_values_2 => 2, typed_values_3 => 3, typed_values_4 => 4, typed_values_5 => 5, typed_values_6 => 6, typed_values_7 => 7);

/// The shards, run beside each other.
const SHARDS: usize = 8;

/// The types of Shape Data and of text fields whose values are numbers: number, date, duration and currency.
const TYPED: [i64; 4] = [2, 5, 6, 7];

/// The sections whose rows are held: Shape Data, the User cells and the text fields.
const READ: [&str; 3] = ["Prop", "User", "Field"];

/// One sheet as it is read: a shape, or the page when `id` is none.
struct Sheet<'a> {
    s: &'a mut Session,
    page: u32,
    id: Option<u32>,
}

impl Sheet<'_> {
    fn call(&mut self, command: &str, mut params: Value) -> Value {
        if let Some(id) = self.id {
            params["id"] = json!(id);
        }
        params["page"] = json!(self.page);
        self.s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
    }

    fn value_of(&mut self, formula: &str) -> Value {
        self.call("sheet.evaluate", json!({"formula": formula}))["value"].clone()
    }

    /// Every line of the sheet, read a part at a time.
    fn lines(&mut self) -> Vec<Value> {
        let mut lines = Vec::new();
        loop {
            let read = self.call("sheet.read", json!({"from": lines.len(), "count": 2000}));
            lines.extend(read["lines"].as_array().into_iter().flatten().cloned());
            if read["more"] != true {
                return lines;
            }
        }
    }

    /// Whether the `Value` cell holds a text, as a formula that reads it takes it: a date is a number there, and a text is one though the sheet's lines show both as text.
    fn holds_text(&mut self, cell: &Value) -> bool {
        cell["ref"].as_str().is_some_and(|reference| self.value_of(reference).as_str().is_some_and(|t| !t.is_empty()))
    }

    /// One line for each row, field or call where a picture or a numeric type stands on a text.
    fn faults(&mut self) -> Vec<String> {
        let mut faults = Vec::new();
        for line in self.lines() {
            let section = line["section"].as_str().unwrap_or("");
            if !READ.iter().any(|name| section.starts_with(name)) {
                continue;
            }
            let cells: Vec<&Value> = line["cells"].as_array().into_iter().flatten().collect();
            let cell = |name: &str| cells.iter().find(|c| c["name"] == name).copied();
            if !section.starts_with("User") {
                let kind = cell("Type").and_then(|c| c["value"].as_f64()).map_or(0, |n| n.round() as i64);
                let picture = cell("Format").and_then(|c| c["value"].as_str()).unwrap_or("").to_owned();
                let list = kind == 1 || kind == 4;
                let typed = TYPED.contains(&kind) || (!list && for_numbers(&picture));
                if let Some(value) = cell("Value").filter(|c| typed && self.holds_text(c)) {
                    faults.push(format!("{}\ttype {kind}\tformat {picture}\tholds the text {}", value["ref"], value["value"]));
                }
            }
            for c in cells {
                let formula = c["formula"].as_str().unwrap_or("");
                for call in format_calls(formula) {
                    let [value, picture, ..] = &call[..] else { continue };
                    let picture = self.value_of(picture);
                    if picture.as_str().is_some_and(for_numbers) && self.value_of(value).as_str().is_some_and(|t| !t.is_empty()) {
                        faults.push(format!("{}\t{formula}\tshows the text of {value} through {picture}", c["ref"]));
                    }
                }
            }
        }
        faults
    }
}

/// The built-in masters by the stencil their id names, as `shape.drop` takes them.
fn by_stencil() -> BTreeMap<&'static str, Vec<&'static MasterSpec>> {
    let mut out: BTreeMap<&'static str, Vec<&'static MasterSpec>> = BTreeMap::new();
    for master in all_masters() {
        out.entry(master.id.split_once('.').map_or(master.id, |(stencil, _)| stencil)).or_default().push(master);
    }
    out
}

/// Whether `picture` shows numbers or dates, and so does nothing to a text.
fn for_numbers(picture: &str) -> bool {
    picture.contains("{{") || picture.chars().any(|c| c == '0' || c == '#')
}

/// The arguments of each `FORMAT` and `FORMATEX` call in `formula`, split at the commas outside brackets and quotes.
fn format_calls(formula: &str) -> Vec<Vec<String>> {
    let chars: Vec<char> = formula.chars().collect();
    let mut calls = Vec::new();
    let mut quoted = false;
    for at in 0..chars.len() {
        if chars[at] == '"' {
            quoted = !quoted;
        }
        if quoted || chars[at] != '(' {
            continue;
        }
        let name: String = chars[..at].iter().rev().take_while(|c| c.is_ascii_alphabetic()).collect::<Vec<_>>().into_iter().rev().collect();
        if name.eq_ignore_ascii_case("FORMAT") || name.eq_ignore_ascii_case("FORMATEX") {
            calls.push(arguments(&chars[at + 1..]));
        }
    }
    calls
}

/// The arguments that follow an opening bracket, up to the bracket that closes it.
fn arguments(rest: &[char]) -> Vec<String> {
    let mut out = vec![String::new()];
    let (mut depth, mut quoted) = (0u32, false);
    for &c in rest {
        match c {
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted && depth == 0 => break,
            ')' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = out.last_mut() {
            last.push(c);
        }
    }
    out
}

/// The ids of `shapes` of page `page` and of every shape inside them.
fn ids_within(s: &Session, page: u32, top: &BTreeSet<u32>) -> Vec<u32> {
    let doc = s.document().unwrap();
    let mut work: Vec<&diacraft_doc::Shape> = doc.page(page).unwrap().shapes.iter().filter(|s| top.contains(&s.id)).map(|s| &**s).collect();
    let mut ids = Vec::new();
    while let Some(shape) = work.pop() {
        ids.push(shape.id);
        work.extend(shape.children.iter().map(|c| &**c));
    }
    ids
}

fn page_of(s: &Session) -> u32 {
    s.document().and_then(|d| d.pages.iter().next().map(|p| p.id)).unwrap()
}

/// The faults of one drop: the new shapes and the page.
fn faults_of(s: &mut Session, stencil: &str, master: &str) -> Vec<String> {
    // A master that refuses the drop is held by `drop_sizes`.
    let Ok(made) = put(s, stencil, master) else { return Vec::new() };
    let page = page_of(s);
    let top: BTreeSet<u32> = s.document().unwrap().page(page).unwrap().shapes.iter().map(|s| s.id).filter(|id| !made.before.contains(id)).collect();
    let mut faults = Sheet { s: &mut *s, page, id: None }.faults();
    for id in ids_within(s, page, &top) {
        faults.extend(Sheet { s: &mut *s, page, id: Some(id) }.faults());
    }
    while s.history().is_some_and(|h| h.undo_len() > 0) {
        s.execute("edit.undo", &json!({})).unwrap_or_else(|e| panic!("edit.undo after {master}: {e}"));
    }
    faults
}

fn check_shard(shard: usize) {
    let mut wrong = BTreeSet::new();
    for (stencil, masters) in by_stencil().into_iter().enumerate().filter(|(i, _)| i % SHARDS == shard).map(|(_, s)| s) {
        for units in [Page::Us, Page::Metric] {
            let mut s = blank(units);
            for master in &masters {
                for fault in faults_of(&mut s, stencil, master.id) {
                    wrong.insert(format!("{}\t{fault}", master.id));
                }
            }
        }
    }
    let lines: Vec<String> = wrong.into_iter().collect();
    assert!(lines.is_empty(), "{} places show a format on a text:\n{}", lines.len(), lines.join("\n"));
}
