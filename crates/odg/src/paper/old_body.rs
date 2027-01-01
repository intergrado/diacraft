//! The save of a file that names the body of its drawing `office:graphics` ([`crate::package::old_body`]): it is saved from a copy of the file with the name mended, so that nothing after
//! this knows the old name. A file that is written from it holds `office:drawing`, edited or not.

use diacraft_container::Work;

use crate::index::{Fingerprint, ShapeIndex};
use crate::package::old_body;
use crate::paper::remade;
use crate::write::splice::package::flat::flat_fingerprint;
use crate::write::{fingerprint_of, fingerprint_of_made};
use crate::{Form, Limits, OriginalPackage, WriteError, WriteWork};

/// The content part of a package, which holds the body.
const CONTENT: &str = "content.xml";

/// A file with its body's name mended, and the index that goes with it.
pub(crate) struct Mended {
    pub(crate) bytes: Vec<u8>,
    index: ShapeIndex,
    /// The package holds a signature, which the mended file no longer matches.
    pub(crate) signed: bool,
}

impl Mended {
    pub(crate) fn original(&self) -> OriginalPackage<'_> {
        OriginalPackage { bytes: &self.bytes, index: &self.index }
    }
}

/// The mended copy of `file`, or `None` when it has no name to mend.
pub(crate) fn mend(file: &OriginalPackage<'_>, limits: &Limits, work: &mut WriteWork) -> Result<Option<Mended>, WriteError> {
    let flat = Form::of(file.bytes) == Form::Flat;
    let mut renamed = false;
    let bytes = remade(file.bytes, limits, &mut work.package, |name, part, work: &mut Work| {
        let made = if flat || name == CONTENT { old_body::renamed(part, &limits.container.xml, work) } else { None };
        renamed |= made.is_some();
        Ok(made)
    })
    .map_err(WriteError::Original)?;
    if !renamed {
        return Ok(None);
    }
    let (held, signed) = held_of(file.bytes, flat, limits, work)?;
    let mut index = file.index.clone();
    index.set_old_body(false);
    // An index of other bytes keeps what it says: the save finds that it does not go with the file.
    if file.index.fingerprint() == Some(&held) {
        let made = if flat { flat_fingerprint(&bytes) } else { fingerprint_of_made(&bytes, limits, work)? };
        index = index.with_fingerprint(made);
    }
    Ok(Some(Mended { bytes, index, signed }))
}

/// What the file in `bytes` is told by, and whether it holds a signature.
fn held_of(bytes: &[u8], flat: bool, limits: &Limits, work: &mut WriteWork) -> Result<(Fingerprint, bool), WriteError> {
    if flat {
        return Ok((flat_fingerprint(bytes), false));
    }
    let opened = crate::package::open(bytes, limits, &mut work.package).map_err(WriteError::Original)?;
    Ok((fingerprint_of(&opened), opened.signed))
}
