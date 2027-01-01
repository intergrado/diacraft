//! A file as a program that knows nothing of DiaCraft reads it.

use diacraft_doc::Document;
use diacraft_odg::{Limits, Package, read};

use super::build::{DRAWING, package};

/// `bytes`, a package or a flat drawing, without a mark of DiaCraft: its parts, its elements, and the attributes and the declaration of its namespace, under the prefix `diacraft` or one with a number
/// after it.
pub fn without_ours(bytes: &[u8]) -> Vec<u8> {
    if !bytes.starts_with(b"PK") {
        return without_marks(std::str::from_utf8(bytes).unwrap()).into_bytes();
    }
    let whole = Package::read(bytes, &Limits::default()).unwrap();
    let ours = |name: &str| name.starts_with("DiaCraft/") || matches!(name, "mimetype" | "META-INF/manifest.xml");
    let part = |name: &str| {
        let data = whole.part(name).unwrap().to_vec();
        if name.ends_with(".xml") { without_marks(std::str::from_utf8(&data).unwrap()).into_bytes() } else { data }
    };
    package(DRAWING, whole.parts().filter(|name| !ours(name)).map(|name| (name.to_owned(), part(name))).collect())
}

/// The drawing that such a program reads.
pub fn as_another_program_reads(bytes: &[u8]) -> Document {
    read(&without_ours(bytes), &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}")).0
}

/// Where the first of `starts` stands in `text` with a digit, or nothing, between it and a `:` (or a `=`, which follows a declared prefix).
fn mark(text: &str, starts: &str) -> Option<usize> {
    text.match_indices(starts).map(|(at, _)| at).find(|at| {
        let rest = text[at + starts.len()..].trim_start_matches(|c: char| c.is_ascii_digit());
        rest.starts_with(if starts.contains("xmlns") { '=' } else { ':' })
    })
}

fn without_marks(xml: &str) -> String {
    let mut out = without_elements(xml);
    for starts in [" diacraft", " xmlns:diacraft"] {
        while let Some(at) = mark(&out, starts) {
            let value = at + out[at..].find("=\"").unwrap() + 2;
            let end = value + out[value..].find('"').unwrap() + 1;
            out.replace_range(at..end, "");
        }
    }
    out
}

/// `xml` without the elements of DiaCraft's namespace and what they hold.
fn without_elements(xml: &str) -> String {
    let mut out = xml.to_owned();
    while let Some(at) = mark(&out, "<diacraft") {
        let name = &out[at + 1..at + out[at..].find([' ', '>', '/']).unwrap()];
        let tag = at + out[at..].find('>').unwrap();
        let close = format!("</{name}>");
        let end = if out[..tag].ends_with('/') { tag + 1 } else { tag + out[tag..].find(&close).unwrap() + close.len() };
        out.replace_range(at..end, "");
    }
    out
}
