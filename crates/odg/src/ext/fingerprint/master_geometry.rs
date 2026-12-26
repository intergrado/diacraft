//! The stamp of a master shape's geometry (item 3): what an item that says "the geometry is the master's" is held to, so that
//! a master edited since is told.
//!
//! The digest is fed, for each `Geometry` section in the order of the sheet: the number, the cells, and the rows in their order, each its key, its
//! type and its cells. Cells are in the order of their names, each its name, the text of its formula and its value. What may be absent is a flag and
//! the field, and a list is its length and what it holds, so that nothing runs into its neighbour.

use diacraft_doc::{Cells, RowKey, Section, Shape};

use super::{Digest, Fp};

/// The name of the sections of an outline.
const GEOMETRY: &str = "Geometry";

/// What the digest is of.
const DOMAIN: &str = "master-geometry";

/// The stamp of the `Geometry` sections of a master's shape.
pub(crate) fn master_geometry_fp(shape: &Shape) -> Fp {
    let mut digest = Digest::new(DOMAIN);
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY) {
        feed_section(&mut digest, section);
    }
    digest.finish()
}

fn feed_section(digest: &mut Digest, section: &Section) {
    feed_number(digest, section.ix);
    feed_cells(digest, &section.cells);
    feed_count(digest, section.rows.len());
    for row in section.rows.iter() {
        match row.key(GEOMETRY) {
            None => {
                digest.bytes(&[0]);
            }
            Some(RowKey::Ix(ix)) => {
                digest.bytes(&[1]).bytes(&ix.to_le_bytes());
            }
            Some(RowKey::Name(name)) => {
                digest.bytes(&[2]).text(&name);
            }
        }
        feed_text(digest, row.row_type.as_deref());
        feed_cells(digest, &row.cells);
    }
}

/// The cells by name, as their map holds them.
fn feed_cells(digest: &mut Digest, cells: &Cells) {
    feed_count(digest, cells.len());
    for (name, cell) in cells.iter() {
        digest.text(name.as_str());
        feed_text(digest, cell.formula.text());
        feed_text(digest, cell.value.as_ref().map(diacraft_doc::Value::text));
    }
}

fn feed_count(digest: &mut Digest, n: usize) {
    digest.bytes(&u64::try_from(n).unwrap_or(u64::MAX).to_le_bytes());
}

fn feed_number(digest: &mut Digest, n: Option<u32>) {
    digest.bytes(&[u8::from(n.is_some())]);
    if let Some(n) = n {
        digest.bytes(&n.to_le_bytes());
    }
}

fn feed_text(digest: &mut Digest, text: Option<&str>) {
    digest.bytes(&[u8::from(text.is_some())]);
    if let Some(text) = text {
        digest.text(text);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/master_geometry/tests.rs"]
mod tests;
