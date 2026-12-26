//! The documents, controls, pictures and fill pictures that a drawing holds and no shape shows (`docs/commands/file.md`). DiaCraft up to 0.3.0 left them behind at a delete, and another program
//! may leave them so. A save cannot tell the two apart, so a person is told (`document.inspect`, `file.check_compatibility`) and takes them out (`document.remove_unshown_objects`).

use diacraft_doc::Document;
use diacraft_odg::{UnshownEntryKind, UnshownParts};
use diacraft_vsdx::{Unshown, UnshownKind};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document};
use crate::error::{Result, shown};
use crate::file::OpenFile;

/// The most things of one list that an answer names.
const MOST_NAMED: usize = 20;

/// The words of the three kinds of picture and document, one and more, in the order a line counts them.
const WORDS: [(&str, &str); 5] = [
    ("embedded document", "embedded documents"),
    ("control", "controls"),
    ("picture", "pictures"),
    ("linked file address", "linked file addresses"),
    ("fill picture", "fill pictures"),
];
const DOCUMENT: usize = 0;
const CONTROL: usize = 1;
const PICTURE: usize = 2;
const LINK: usize = 3;
const FILL: usize = 4;

/// What no shape of a drawing shows, in both formats.
struct Found {
    vsdx: Unshown,
    odg: UnshownParts,
}

/// One thing of [`Found`]: its kind (an index of [`WORDS`]), the name of its part (or its address, or its fill) and its bytes.
struct Item<'f> {
    kind: usize,
    name: &'f str,
    bytes: u64,
}

impl Found {
    /// What no shape of `doc`, a drawing that stands on the file `source`, shows. A flat drawing keeps its fill pictures inline, which no save takes out, so none of them is offered.
    fn of(source: Option<&OpenFile>, doc: &Document) -> Found {
        let mut found = Found { vsdx: diacraft_vsdx::unshown(doc), odg: diacraft_odg::unshown(doc) };
        if source.is_some_and(OpenFile::is_flat) {
            found.odg.fills.clear();
        }
        found
    }

    /// The things that the removal takes, the fills that a named style uses only when `styled_too`.
    fn items(&self, styled_too: bool) -> Vec<Item<'_>> {
        let rows = self.vsdx.items.iter().map(|row| {
            let kind = match row.kind {
                UnshownKind::Document => DOCUMENT,
                UnshownKind::Control => CONTROL,
                UnshownKind::Picture => PICTURE,
                UnshownKind::Link => LINK,
            };
            Item { kind, name: &row.name, bytes: row.bytes }
        });
        let entries = self.odg.entries.iter().map(|entry| {
            let kind = match entry.kind {
                UnshownEntryKind::Object => DOCUMENT,
                UnshownEntryKind::Picture => PICTURE,
            };
            Item { kind, name: &entry.name, bytes: entry.bytes }
        });
        let fills = self.odg.fills_of(styled_too).map(|fill| Item { kind: FILL, name: &fill.label, bytes: fill.bytes });
        rows.chain(entries).chain(fills).collect()
    }

    /// The fills that only named styles use, which stay unless a person asks.
    fn kept_by_styles(&self) -> Vec<&diacraft_odg::UnshownFill> {
        self.odg.fills.iter().filter(|fill| !fill.styles.is_empty()).collect()
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "document.remove_unshown_objects",
        "Remove Objects and Pictures No Shape Shows",
        [],
        None,
        "fills_in_styles: true or false, optional. Whether the pictures of fills that only a named style of the file uses go too (default false: they stay). Answers {removed, bytes}: how many \
         things were taken out of the drawing and the bytes of their files. It takes out the embedded documents, controls, pictures and linked file addresses that no shape shows, and the pictures \
         of fills that no shape, master, style of a shape or background uses, as one undo step. With none, it answers removed 0 and records no step",
        has_document,
        remove
    )]
}

fn total(items: &[Item<'_>]) -> u64 {
    items.iter().fold(0, |sum, item| sum.saturating_add(item.bytes))
}

/// The field `unshown_objects` of `document.inspect`: `{count, bytes, items: [{part, bytes}], kept_by_styles: [{fill, bytes, styles}]}`; `None` when nothing is there to say.
pub(super) fn answer(s: &Session, doc: &Document) -> Option<Value> {
    let found = Found::of(s.source(), doc);
    let items = found.items(false);
    let kept = found.kept_by_styles();
    if items.is_empty() && kept.is_empty() {
        return None;
    }
    let named: Vec<Value> = items.iter().take(MOST_NAMED).map(|item| json!({ "part": shown(item.name), "bytes": item.bytes })).collect();
    let mut out = json!({ "count": items.len(), "bytes": total(&items), "items": named });
    if !kept.is_empty() {
        let styled = kept.iter().take(MOST_NAMED).map(|fill| {
            let styles: Vec<String> = fill.styles.iter().take(MOST_NAMED).map(|style| shown(style)).collect();
            json!({ "fill": shown(&fill.label), "bytes": fill.bytes, "styles": styles })
        });
        out["kept_by_styles"] = Value::from(styled.collect::<Vec<_>>());
    }
    Some(out)
}

/// The lines that `file.check_compatibility` says of what no shape of `doc` shows, a drawing that stands on the file `source`; none when there is nothing.
pub(super) fn notes(source: Option<&OpenFile>, doc: &Document) -> Vec<String> {
    let found = Found::of(source, doc);
    let items = found.items(false);
    let mut counts = [0_usize; WORDS.len()];
    for item in &items {
        if let Some(count) = counts.get_mut(item.kind) {
            *count += 1;
        }
    }
    let mut notes: Vec<String> = unshown_line(&counts, total(&items)).into_iter().collect();
    let kept = found.kept_by_styles();
    if !kept.is_empty() {
        let bytes = kept.iter().fold(0u64, |sum, fill| sum.saturating_add(fill.bytes));
        notes.push(styled_line(kept.len(), bytes));
    }
    notes
}

/// `"1 picture"`, `"2 pictures"`; `None` for none.
fn counted(count: usize, kind: usize) -> Option<String> {
    let (one, more) = WORDS.get(kind)?;
    (count > 0).then(|| format!("{count} {}", if count == 1 { one } else { more }))
}

/// The line of the things no shape shows, `counts` of each kind of [`WORDS`] and `bytes` in all: a whole sentence for one kind, else the kinds in a list, which stays English. `None`
/// when there is nothing.
fn unshown_line(counts: &[usize; 5], bytes: u64) -> Option<String> {
    let mut held = counts.iter().enumerate().filter(|(_, count)| **count > 0);
    let (kind, &count) = held.next()?;
    if held.next().is_none() {
        return one_kind_line(kind, count, bytes);
    }
    let words: Vec<String> = counts.iter().enumerate().filter_map(|(kind, &count)| counted(count, kind)).collect();
    Some(format!(
        crate::said!("{words} that no shape shows ({size}). They are saved with the drawing."),
        words = list(&words),
        size = size_words(bytes)
    ))
}

/// The line of `count` things of the one kind `kind` that no shape shows.
fn one_kind_line(kind: usize, count: usize, bytes: u64) -> Option<String> {
    let size = size_words(bytes);
    Some(match kind {
        DOCUMENT => crate::counted!(
            count,
            "{n} embedded document that no shape shows ({size}). It is saved with the drawing.",
            "{n} embedded documents that no shape shows ({size}). They are saved with the drawing.",
            size = &size
        ),
        CONTROL => crate::counted!(
            count,
            "{n} control that no shape shows ({size}). It is saved with the drawing.",
            "{n} controls that no shape shows ({size}). They are saved with the drawing.",
            size = &size
        ),
        PICTURE => crate::counted!(
            count,
            "{n} picture that no shape shows ({size}). It is saved with the drawing.",
            "{n} pictures that no shape shows ({size}). They are saved with the drawing.",
            size = &size
        ),
        LINK => crate::counted!(
            count,
            "{n} linked file address that no shape shows ({size}). It is saved with the drawing.",
            "{n} linked file addresses that no shape shows ({size}). They are saved with the drawing.",
            size = &size
        ),
        FILL => crate::counted!(
            count,
            "{n} fill picture that no shape shows ({size}). It is saved with the drawing.",
            "{n} fill pictures that no shape shows ({size}). They are saved with the drawing.",
            size = &size
        ),
        _ => return None,
    })
}

/// The line of `count` fill pictures that only a named style uses, `bytes` in all.
fn styled_line(count: usize, bytes: u64) -> String {
    crate::counted!(
        count,
        "{n} fill picture that only a named style uses ({size}). It is saved with the drawing.",
        "{n} fill pictures that only a named style uses ({size}). They are saved with the drawing.",
        size = size_words(bytes)
    )
}

/// `"a"`, `"a and b"`, `"a, b and c"`.
fn list(words: &[String]) -> String {
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// A size as a person reads it, rounded up to the unit, of which kilobytes are the smallest: `"1 KB"`, `"3 KB"`, `"1.2 MB"`, and `"0 bytes"` for what takes none, as an address does.
fn size_words(bytes: u64) -> String {
    const KB: u64 = 1024;
    if bytes == 0 {
        "0 bytes".to_owned()
    } else if bytes < KB * KB {
        format!("{} KB", bytes.div_ceil(KB))
    } else {
        let tenths = bytes.saturating_mul(10).div_ceil(KB * KB);
        format!("{}.{} MB", tenths / 10, tenths % 10)
    }
}

fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.remove_unshown_objects";
    let styled_too = optional_bool(p, "fills_in_styles", ID)?.unwrap_or(false);
    let found = Found::of(s.source(), s.document_or(ID)?);
    let items = found.items(styled_too);
    if items.is_empty() {
        return Ok(json!({ "removed": 0, "bytes": 0 }));
    }
    let answer = json!({ "removed": items.len(), "bytes": total(&items) });
    drop(items);
    s.edit("Remove Objects and Pictures No Shape Shows", |doc| {
        let (doc_without_rows, rows) = diacraft_vsdx::without_unshown(doc, &found.vsdx);
        let (without, parts) = diacraft_odg::without_unshown(&doc_without_rows, &found.odg, styled_too);
        *doc = without;
        doc.named_leads.record_taken_out(rows);
        doc.named_leads.record_taken_out(parts);
        Ok(())
    })?;
    Ok(answer)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/unshown_objects/tests.rs"]
mod tests;
