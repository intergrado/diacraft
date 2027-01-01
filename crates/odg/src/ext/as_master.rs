//! **A shape of a master says that its geometry is the master's**, the value of the attribute `as-master`: the version of the
//! form, the stamp of the master shape's `Geometry` sections, the size the values belong to, and a token for each section.
//!
//! `1 m.<stamp> z=1,0.75 c.0=,0.2,,1.8 i.1`: section 0 is the master's with two values of the shape's own, and the shape holds no section 1. The
//! reader puts the master's sections in the place of the outline of the markup (`read::elements::shapes`), so that a drawing of thousands of
//! instances holds their geometry once.
//!
//! **One text for one value**: a text [`AsMaster::text`] would not write (two spaces, a list with an empty end, an escape no byte needs) reads as none.

mod section_way;
pub(crate) mod value_text;
mod value_way;

pub(crate) use section_way::SectionWay;
pub(crate) use value_way::ValueWay;

use std::collections::HashSet;

use crate::error::OdgError;
use crate::ext::fingerprint::Fp;
use crate::ext::payload::MOST_ITEM_BYTES;
use crate::read::Reader;

/// The version of the form, its first token.
const VERSION: &str = "1";

/// What stands in front of the stamp of the master shape's geometry.
const STAMP: &str = "m.";

/// What stands in front of the width and the height.
const SIZE: &str = "z=";

/// The most tokens for sections: one for each section a sheet may hold.
const MOST_SECTIONS: usize = diacraft_doc::MAX_SECTIONS_PER_SHEET;

/// Which `Geometry` sections of a shape are its master shape's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AsMaster {
    /// The stamp the master shape's `Geometry` sections had (`fingerprint::master_geometry_fp`).
    pub stamp: Fp,
    /// The width and the height, in inches, that the values belong to.
    pub size: (f64, f64),
    /// One for each section that is the master's, each number once.
    pub sections: Vec<SectionWay>,
}

impl AsMaster {
    /// The value of the attribute, or `None` for what the form has no text for: a size that is no number, or an empty text as a value.
    pub(crate) fn text(&self) -> Option<String> {
        let (w, h) = self.size;
        if !(w.is_finite() && h.is_finite()) {
            return None;
        }
        let mut out = format!("{VERSION} {STAMP}{} {SIZE}{w},{h}", self.stamp.text());
        for way in &self.sections {
            out.push(' ');
            way.write(&mut out)?;
        }
        Some(out)
    }

    /// The item a value says, or `None` for a value that is not one of this form: another version, a token that names nothing, two for one section, or more than a sheet has sections.
    pub(crate) fn parse(value: &str) -> Option<AsMaster> {
        let mut tokens = value.split(' ');
        if tokens.next()? != VERSION {
            return None;
        }
        let stamp = Fp::parse(tokens.next()?.strip_prefix(STAMP)?)?;
        let (w, h) = tokens.next()?.strip_prefix(SIZE)?.split_once(',')?;
        let size = (length(w)?, length(h)?);
        let count = tokens.clone().take(MOST_SECTIONS + 1).count();
        if count > MOST_SECTIONS {
            return None;
        }
        let mut seen: HashSet<Option<u32>> = HashSet::with_capacity(count);
        let mut sections: Vec<SectionWay> = Vec::with_capacity(count);
        for token in tokens {
            let way = SectionWay::parse(token)?;
            if !seen.insert(way.ix()) {
                return None;
            }
            sections.push(way);
        }
        Some(AsMaster { stamp, size, sections })
    }
}

/// The item the attribute's value says, its bytes and what is made of it charged first. A value that does not read, or one past [`MOST_ITEM_BYTES`], is left out with a warning.
pub(crate) fn read(r: &mut Reader<'_>, value: &str) -> Result<Option<AsMaster>, OdgError> {
    let mut item = None;
    if value.len() <= MOST_ITEM_BYTES {
        r.take_bytes(value.len())?;
        r.take_items(items_of(value))?;
        item = AsMaster::parse(value);
    }
    if item.is_none() {
        unreadable(r);
    }
    Ok(item)
}

/// The items that what is made of the item takes: one for each section, which holds its way and its key among those seen, and one for each value of its own list. The three tokens in front of
/// the sections make nothing that is held behind a pointer.
fn items_of(value: &str) -> usize {
    let Some(sections) = value.splitn(4, ' ').nth(3) else { return 0 };
    let (spaces, values) =
        sections.bytes().fold((0usize, 0usize), |(s, v), b| (s + usize::from(b == b' '), v + usize::from(matches!(b, b',' | b'='))));
    spaces.min(MOST_SECTIONS).saturating_add(1).saturating_add(values)
}

/// Says that an item does not read, or does not fit the master it names, and is left out.
pub(crate) fn unreadable(r: &mut Reader<'_>) {
    r.warn("diacraft_tier2_unreadable", || "what a shape's DiaCraft data says of its master's geometry does not read, and is left out".to_owned());
}

/// A width or a height: a finite number in digits.
fn length(text: &str) -> Option<f64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-')) {
        return None;
    }
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/as_master/tests.rs"]
mod tests;
