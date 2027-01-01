//! What the flips of a shape write: its element's markup, DiaCraft's data and the style of its picture.

use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::changes::compare::ShapeDiff;
use crate::write::elements::frame::Editor;
use crate::write::elements::own::{self, Tier2Edit};
use crate::write::markup::scan::ScanShape;
use crate::write::splice::shapes::flip::{self, Form};
use crate::write::styling::stylemap::Op;

/// What the element's own markup takes for its flips: the tags of an element written anew (`rename`, when it is), or the mirrors of a custom shape's geometry.
pub(super) fn write_flip_form(
    ed: &mut Editor<'_, '_>,
    shape: &ScanShape,
    change: &ShapeDiff,
    form: Form,
    rename: Option<bool>,
) -> Result<(), WriteError> {
    match (rename, form, &change.flip) {
        (Some(rename), _, _) => ed.rewrite_element(shape, change, rename)?,
        (None, Form::Mirrors, Some(flip)) => {
            let wrote = ed.mirror_geometry(shape, flip)?;
            if !wrote.is_empty() {
                ed.kid_edits.push((change.ord, wrote));
            }
        }
        (None, Form::Caption, Some(flip)) => {
            let size = |name: &str| {
                own::cell_number(&change.sheet, name).ok_or(WriteError::Unsupported("a position, size or turn cell that is not a number"))
            };
            ed.mirror_caption(shape, flip.toggled(), (size("Width")?, size("Height")?))?;
        }
        _ => {}
    }
    Ok(())
}

/// DiaCraft's data of a flipped shape with what the new markup does not say added to `edit`; `None` when the markup of a flip adds nothing to it.
pub(super) fn flip_data(change: &ShapeDiff, edit: &Tier2Edit, form: Form, rewritten: Option<&flip::Rewritten>) -> Option<Tier2Edit> {
    let flip = change.flip.as_ref()?;
    if let Some(made) = rewritten {
        let mut edit = edit.clone();
        flip::rewritten_data(&mut edit, &change.sheet, made);
        return Some(edit);
    }
    (form == Form::Picture || form.is_data()).then(|| {
        let mut edit = edit.clone();
        if form.is_data() {
            // A callout's turn rides in the data (its frame is written upright), and so does a scene's, with its size (the box of the fit is what the element says).
            flip::kept_data(&mut edit, &change.sheet, flip, form != Form::Kept && flip.turned());
            if form == Form::Scene && flip.turned() {
                flip::scene_frame_data(&mut edit, &change.sheet);
            }
        } else {
            flip::picture_data(&mut edit, &change.sheet, flip);
        }
        edit
    })
}

/// The style op for `style:mirror` of a picture whose flips the save writes (`flip::picture_op`).
pub(super) fn picture_mirror(ed: &mut Editor<'_, '_>, shape: &ScanShape, change: &ShapeDiff, form: Form) -> Result<Option<Op>, WriteError> {
    let (Form::Picture, Some(flip)) = (form, &change.flip) else { return Ok(None) };
    let own = ed.own_style_says(shape, Ns::Style, "mirror")?.is_some();
    let transform = ed.transform_flips(shape)?;
    Ok(flip::picture_op(flip, own, transform))
}
