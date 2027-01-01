//! **The markup of a drawing with a scale is on paper**. In a drawing of 1 to 50 a wall 5 m long is 10 cm on the page: the model holds the 5 m and the markup says the
//! 10 cm, with the scale beside it in `settings.xml`, as in every `.odg` another program writes. Letters, line widths and paddings are lengths on paper in both.
//!
//! **The reader and the writer know nothing of it**: they read and write markup in the lengths of the drawing. A file with a scale is changed to those before it is read or a save is spliced
//! into it, and the file a save made is changed to the lengths on paper last. The attributes that hold a place or a size of the drawing change ([`part`]), and every other byte stays.
//!
//! **Nothing is lost on the way**: a number is multiplied exactly ([`decimal`]), and what is written on paper is the shortest number whose multiple is the drawing's own.
//!
//! One file has one scale in its settings. A drawing whose pages have more than one is written in its own lengths, and says none.

mod attributes;
mod boxes;
mod change;
mod decimal;
mod edits;
mod held;
mod in_force;
mod items;
mod old_body;
mod part;
mod save;
mod scale;
mod scopes;
mod shared;

pub use save::write_counted;
pub use shared::drawing_inches_per_paper_inch;

use std::borrow::Cow;

use diacraft_container::Work;
use diacraft_container::zip::ArchiveWriter;

use self::change::Change;
use crate::package::read_archive;
use crate::{Form, Limits, OdgError};
pub(crate) use in_force::{InForce, made_has_a_scale, of_paper, of_paper_made, on_own_paper, on_paper, on_paper_read, steps_in_a_hundredth};
pub(crate) use scale::{Scale, Way};

/// The part that says the scale.
const SETTINGS: &str = "settings.xml";

/// The parts that hold places and sizes of the drawing.
const DRAWN: [&str; 2] = ["content.xml", "styles.xml"];

/// What a read of a file in the lengths of its drawing gave.
pub(crate) struct Drawn<T> {
    pub(crate) read: T,
    /// What the change of the lengths cost.
    pub(crate) work: Work,
    /// The file has a scale, and its lengths could not be changed by it: they were read as they are written.
    pub(crate) as_written: bool,
}

/// Has `read` read the file in `bytes` with its places and sizes in the lengths of the drawing, whatever its scale is.
pub(crate) fn as_drawn<T>(bytes: &[u8], limits: &Limits, read: impl FnOnce(&[u8]) -> T) -> Drawn<T> {
    let mut work = Work::default();
    let Some(scale) = scale_of(bytes, limits) else { return Drawn { read: read(bytes), work, as_written: false } };
    match rescaled(bytes, Change { scale, way: Way::ToDrawing }, limits, &mut work) {
        Ok(drawn) => {
            let _scales = InForce::new(Some(scale), Some(scale));
            Drawn { read: read(&drawn), work, as_written: false }
        }
        Err(_) => Drawn { read: read(bytes), work, as_written: true },
    }
}

/// The scale the file in `bytes` says, `None` for 1 to 1 and for a file that cannot be looked into: the read says what is wrong with it.
fn scale_of(bytes: &[u8], limits: &Limits) -> Option<Scale> {
    let settings = settings_of(bytes, limits)?;
    if Form::of(bytes) == Form::Flat { items::scale_in(&settings, limits, &mut Work::default()) } else { items::scale_of_settings(&settings, limits) }
}

/// The `settings.xml` of a package, or a flat drawing whole. `None` for a package with none that a read takes.
fn settings_of<'b>(bytes: &'b [u8], limits: &Limits) -> Option<Cow<'b, [u8]>> {
    if Form::of(bytes) == Form::Flat {
        // A flat drawing past what a read takes is refused by the read.
        (bytes.len() as u64 <= limits.container.max_part_bytes.min(limits.max_xml_bytes)).then_some(Cow::Borrowed(bytes))
    } else {
        part_of(bytes, SETTINGS, limits).filter(|part| part.len() as u64 <= limits.max_small_part_bytes).map(Cow::Owned)
    }
}

/// The part `name` of the package in `bytes`.
fn part_of(bytes: &[u8], name: &str, limits: &Limits) -> Option<Vec<u8>> {
    let mut work = Work::default();
    let mut archive = read_archive(bytes, limits, &mut work).ok()?;
    let at = archive.position(name)?;
    archive.inflate(at, &mut work).ok()
}

/// The file in `bytes` with every length of the drawing changed.
fn rescaled(bytes: &[u8], change: Change, limits: &Limits, work: &mut Work) -> Result<Vec<u8>, OdgError> {
    remade(bytes, limits, work, |name, part, work| if name == SETTINGS { Ok(None) } else { part::rescaled(name, part, change, limits, work) })
}

/// The settings `part`, a `settings.xml` or a flat drawing, saying `scale`, or 1 to 1 for none. `None` when they say it already.
pub(crate) fn settings_saying(part: &[u8], scale: Option<Scale>, limits: &Limits, work: &mut Work) -> Result<Option<Vec<u8>>, OdgError> {
    items::saying(part, scale, limits, work)
}

/// The file in `bytes` with what `change` makes of its settings and of its two drawn parts, each given with its name, or of a flat drawing whole, whose name is empty. Every other entry is
/// copied as it is.
pub(crate) fn remade(
    bytes: &[u8],
    limits: &Limits,
    work: &mut Work,
    mut change: impl FnMut(&str, &[u8], &mut Work) -> Result<Option<Vec<u8>>, OdgError>,
) -> Result<Vec<u8>, OdgError> {
    if Form::of(bytes) == Form::Flat {
        return Ok(change("", bytes, work)?.unwrap_or_else(|| bytes.to_vec()));
    }
    let mut archive = read_archive(bytes, limits, work)?;
    let mut writer = ArchiveWriter::new();
    for at in 0..archive.entries().len() {
        let name = archive.entries().get(at).filter(|entry| !entry.folder).map(|entry| entry.name.clone());
        let made = match name.filter(|name| name == SETTINGS || DRAWN.contains(&name.as_str())) {
            Some(name) => {
                let part = archive.inflate(at, work)?;
                change(&name, &part, work)?
            }
            None => None,
        };
        match made {
            Some(part) => writer.replace(&archive, at, &part, work)?,
            None => writer.copy_counted(&archive, at, work).map(|_| ())?,
        }
    }
    Ok(writer.finish()?)
}
