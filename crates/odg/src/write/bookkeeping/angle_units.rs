//! The angles with no unit in the definitions of a drawing of ODF 1.2 that LibreOffice below 7.0 or OpenOffice wrote (`read/styling/angle_units.rs`), in a save that writes its own
//! generator over that one: another program would read them as degrees, so each is given its unit.

use diacraft_container::Work;
use diacraft_container::xml_scan::{Tag, TagKind, scan_tags};

use super::tag_names::TagNames;
use crate::limits::Limits;
use crate::ns::{DRAW, OFFICE};
use crate::read::styling::angle_units::{VERSION_BY_GENERATOR, in_degrees};
use crate::write::splice::Splicer;
use crate::write::{WriteError, WriteWork};

struct Walk<'a> {
    names: TagNames<'a>,
    /// The part says it is of the version whose bare angles go by the program. A part below it is read as tenths whatever the generator says, and is left as it is.
    by_generator: bool,
    in_styles: bool,
    edits: Vec<Edit>,
}

/// Bytes `from..to` of the part, to be replaced with the text.
type Edit = (usize, usize, String);

impl Walk<'_> {
    fn visit(&mut self, tag: &Tag<'_>) {
        if tag.kind == TagKind::Close {
            return;
        }
        self.names.declare(tag);
        match tag.depth {
            0 => self.by_generator = self.names.attribute(OFFICE, "version").is_some_and(|(version, _)| version.trim() == VERSION_BY_GENERATOR),
            1 => self.in_styles = self.names.is(tag.name, OFFICE, "styles"),
            2 if self.by_generator && self.in_styles => self.definition(tag),
            _ => {}
        }
    }

    /// Spells the angle of a named gradient or see-through gradient.
    fn definition(&mut self, tag: &Tag<'_>) {
        let is_one = self.names.is(tag.name, DRAW, "gradient") || self.names.is(tag.name, DRAW, "opacity");
        if !is_one || self.names.attribute(DRAW, "name").is_none() {
            return;
        }
        if let Some((angle, (from, to))) = self.names.attribute(DRAW, "angle")
            && let Some(spelled) = in_degrees(&angle)
        {
            self.edits.push((from, to, spelled));
        }
    }
}

/// `part` (`styles.xml`, or a flat document) with the unit on each bare `draw:angle` of the gradients and see-through gradients of `office:styles`, where the part is of ODF 1.2. `None`
/// when nothing is to be changed, and for a part that no splice can be made in.
pub(crate) fn spell_angles(part: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    work.charge_scan(part.len(), limits)?;
    let mut walk = Walk { names: TagNames::of(part), by_generator: false, in_styles: false, edits: Vec::new() };
    let mut counted = Work::default();
    let scanned = scan_tags::<()>(part, &limits.container.xml, &mut counted, |tag| {
        walk.visit(tag);
        Ok(())
    });
    work.package.scan_events = work.package.scan_events.saturating_add(counted.xml_events);
    if scanned.is_err() || walk.edits.is_empty() {
        return Ok(None);
    }
    let mut splicer = Splicer::new(part);
    for (from, to, text) in walk.edits {
        work.charge_attribute(limits)?;
        splicer.replace(from, to, text);
    }
    Ok(Some(splicer.apply(work, limits)?))
}
