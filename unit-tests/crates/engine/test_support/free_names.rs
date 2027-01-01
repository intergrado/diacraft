//! What a test expects the name of a master in a drawing to be.

use diacraft_doc::Document;

/// Whether the master `id` of `doc` is called `name`, or `name.1`, `name.2` and so on where another master of the drawing holds `name`.
pub fn called(doc: &Document, id: u32, name: &str) -> bool {
    let Some(held) = doc.master(id).and_then(|m| m.name.as_deref()) else { return false };
    let numbered = held
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
    let taken = || {
        let wanted = name.to_lowercase();
        doc.masters.iter().filter(|m| m.id != id).any(|m| [&m.name, &m.name_u].into_iter().flatten().any(|other| other.to_lowercase() == wanted))
    };
    held == name || (numbered && taken())
}
