//! The save of a drawing with a scale: the save as it is for any drawing, between two changes of the lengths of the file.

use std::borrow::Cow;

use diacraft_container::ContainerError;
use diacraft_doc::Document;

use super::change::Change;
use super::scale::{Scale, Way};
use super::shared::Shared;
use super::{DRAWN, InForce, SETTINGS, boxes, items, old_body, part, part_of, remade, rescaled, scale_of, settings_of};
use crate::index::ShapeIndex;
use crate::write::save::beside::beside_first;
use crate::write::splice::package::flat::flat_fingerprint;
use crate::write::{SaveNote, fingerprint_of_made, write_unscaled};
use crate::{Form, Limits, OdgError, OriginalPackage, WriteError, WriteOptions, WriteWork, Written};

/// The scales of a save.
#[derive(Clone, Copy)]
struct Scales {
    /// The scale of the file that is saved into, `None` for 1 to 1 and for a new file.
    was: Option<Scale>,
    /// The scale of the drawing, which the file made says.
    now: Option<Scale>,
    /// Whether there is a file that is saved into, on whose paper a view box of no size counted.
    is_saved_into: bool,
}

/// [`write_with`](crate::write_with), adding what the save cost to `work` whether it saved or was refused.
///
/// **A save with no edit keeps the file**, whatever scale the file says: a drawing that has another in DiaCraft's data goes on paper with its first edit.
pub fn write_counted(
    doc: &Document,
    original: Option<&OriginalPackage<'_>>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    let limits = &options.limits;
    if let Some(file) = original.filter(|file| file.index.has_old_body())
        && let Some(mended) = old_body::mend(file, limits, work)?
    {
        // The mended copy is held beside the save. It names no old body, so the save of it goes on from here once.
        let beside = beside_first(options, mended.bytes.len());
        let mut written = write_counted(doc, Some(&mended.original()), &beside, work)?;
        if mended.signed && !written.notes.contains(&SaveNote::SignatureStale) {
            written.notes.push(SaveNote::SignatureStale);
        }
        return Ok(written);
    }
    let shared = Shared::of(doc);
    work.scales_differ = shared == Shared::Differs;
    // A package with no settings has no place for a scale: it stays in the lengths of the drawing.
    let now = shared.scale().filter(|_| original.is_none_or(|file| settings_of(file.bytes, limits).is_some()));
    let was = original.and_then(|file| scale_of(file.bytes, limits));
    let scales = Scales { was, now, is_saved_into: original.is_some() };
    let _scales = InForce::new(was.or(now), now).of_a_file_on(was);
    let is_kept = |written: &Written| original.is_some() && !written.edited;
    let Some((file, scale)) = original.zip(was) else {
        let written = write_unscaled(doc, original, options, work)?;
        if is_kept(&written) {
            return Ok(*written);
        }
        // Settings that the drawing holds may say the scale it had.
        let said = if original.is_none() { scale_of(&written.bytes, limits) } else { None };
        return if now == said && now.is_none() { Ok(*written) } else { finished(written, scales, None, limits, work) };
    };
    let drawn = rescaled(file.bytes, Change { scale, way: Way::ToDrawing }, limits, &mut work.package).map_err(WriteError::Original)?;
    // The file in the drawing's lengths is held beside the save.
    let beside = beside_first(options, drawn.len());
    let mut first = work.boxed();
    let written = write_unscaled(doc, Some(&OriginalPackage { bytes: &drawn, index: file.index }), &beside, &mut first);
    let kept = written.as_ref().is_ok_and(|written| is_kept(written));
    if kept || !work.scales_differ {
        std::mem::swap(work, &mut first);
        let scales = if kept { Scales { now: was, ..scales } } else { scales };
        return finished(written?, scales, Some((file.bytes, &drawn)), limits, work);
    }
    // The pages have more than one scale: the file that is saved into says none from here on, so that the pages' own are found missing.
    work.carry_consumed(&first);
    let one_scale = drawn;
    let drawn = remade(
        &one_scale,
        limits,
        &mut work.package,
        |name, part, work| if DRAWN.contains(&name) { Ok(None) } else { items::saying(part, None, limits, work) },
    )
    .map_err(WriteError::Original)?;
    let index = refitted(file.index, &one_scale, &drawn);
    drop(one_scale);
    let written = write_unscaled(doc, Some(&OriginalPackage { bytes: &drawn, index: index.as_ref().unwrap_or(file.index) }), &beside, work)?;
    finished(written, scales, Some((file.bytes, &drawn)), limits, work)
}

/// The index of the flat drawing `was`, for the same drawing with other settings, `now`: a flat drawing is one part, and its settings are in it. `None` when the index is good for `now` as it is.
fn refitted(index: &ShapeIndex, was: &[u8], now: &[u8]) -> Option<ShapeIndex> {
    (Form::of(now) == Form::Flat && index.fingerprint() == Some(&flat_fingerprint(was)))
        .then(|| index.clone().with_fingerprint(flat_fingerprint(now)))
}

/// The file a save made with its lengths on paper and the scale in its settings, and the index that goes with it. `file` is the file saved into, as it is and in the lengths of the drawing.
fn finished(
    mut written: Box<Written>,
    scales: Scales,
    file: Option<(&[u8], &[u8])>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    let Scales { was, now, is_saved_into } = scales;
    let same = was == now;
    // A view box of no size counts on the paper the file was read from: on paper of another scale it has that paper's numbers.
    let stated = if is_saved_into && !same { boxes::stated(&written.bytes, limits, &mut work.package).map_err(unread)? } else { None };
    let is_stated = stated.is_some();
    if let Some(bytes) = stated {
        written.bytes = bytes;
    }
    written.bytes = match file {
        Some((own, drawn)) if same && written.bytes == drawn => own.to_vec(),
        _ => on_paper(&written.bytes, now, file.filter(|_| same).map(|(own, _)| own), limits, work).map_err(unread)?,
    };
    written.edited |= file.is_some() && !same;
    // Lengths on paper with no scale beside them, or the drawing's own with one, are another drawing to every other program.
    if scale_of(&written.bytes, limits) != now {
        return Err(WriteError::SelfCheck("the settings of the file just made do not say the scale that its lengths are in".to_owned()));
    }
    if (now.is_some() || is_stated) && written.index.fingerprint().is_some() {
        // The next save asks whether its index goes with the file, in the lengths of the drawing.
        let drawn = match now {
            Some(scale) => Cow::Owned(rescaled(&written.bytes, Change { scale, way: Way::ToDrawing }, limits, &mut work.package).map_err(unread)?),
            None => Cow::Borrowed(written.bytes.as_slice()),
        };
        let print = if Form::of(&drawn) == Form::Flat { flat_fingerprint(&drawn) } else { fingerprint_of_made(&drawn, limits, work)? };
        written.index = std::mem::take::<ShapeIndex>(&mut written.index).with_fingerprint(print);
    }
    work.say_on(&mut written);
    Ok(*written)
}

/// `made`, a file in the lengths of the drawing, with those of `scale` and saying it. A part that is what the file saved into, `own`, holds in the lengths of the drawing is that file's own.
fn on_paper(made: &[u8], scale: Option<Scale>, own: Option<&[u8]>, limits: &Limits, work: &mut WriteWork) -> Result<Vec<u8>, OdgError> {
    let flat = Form::of(made) == Form::Flat;
    remade(made, limits, &mut work.package, |name, made, work| {
        let said = if flat || name == SETTINGS { items::saying(made, scale, limits, work)? } else { None };
        let Some(scale) = scale.filter(|_| name != SETTINGS) else { return Ok(said) };
        if let Some(own) = own.filter(|_| !flat).and_then(|own| part_of(own, name, limits)) {
            let drawn = part::rescaled(name, &own, Change { scale, way: Way::ToDrawing }, limits, work)?;
            if drawn.as_deref().unwrap_or(&own) == made {
                return Ok(Some(own));
            }
        }
        let on_paper = part::rescaled(name, said.as_deref().unwrap_or(made), Change { scale, way: Way::ToPaper }, limits, work)?;
        Ok(on_paper.or(said))
    })
}

/// A file made that cannot be looked through.
fn unread(error: OdgError) -> WriteError {
    match error {
        OdgError::Limit { kind, max } => WriteError::Limit { what: kind.what(), max },
        OdgError::Container(error @ (ContainerError::PartTooLarge { .. } | ContainerError::PackageTooLarge { .. })) => {
            WriteError::unread(&OdgError::Container(error), "")
        }
        OdgError::Container(error) => WriteError::Package(error),
        other => WriteError::unread(&other, "the file made does not read again: "),
    }
}
