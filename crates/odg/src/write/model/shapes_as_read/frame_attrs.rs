//! The frame of a 2-D shape as the attributes of its element: the one it was read with while it stands, moved with it, or written from the cells.

use diacraft_doc::Sheet;

use super::held_frames::keeps_held_frame;
use super::now::Now;
use super::{AsRead, Was, held_text, length_in, local};
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::own::Pose;
use crate::write::elements::shapes::{Editor, Kind, static_name};
use crate::write::elements::transform::{placing, translated};
use crate::write::markup::emit::Pfx;

impl Editor<'_, '_> {
    /// The attributes of the frame of a 2-D shape (the corner it is placed by, its size and its transform) for the element of `read` or for a new shape (`read` is `None`): the frame the
    /// shape was read with while it is the frame it has, moved by what it moved, and otherwise written from the cells in the units the lengths were read in.
    pub(in crate::write) fn frame_attrs(
        &self,
        read: Option<&AsRead>,
        kind: Kind,
        (sheet, pose, angle, flipped): (&Sheet, &Pose, f64, bool),
        pfx: &Pfx,
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        let (w, h) = pose.size;
        let centre = pose.centre;
        let now = Now { centre, size: pose.size, angle, flipped };
        if let Some((read, held)) = read.and_then(|r| r.frame2d.as_deref().map(|held| (r, held)))
            && keeps_held_frame(read, kind)
        {
            match now.against(read, self.height) {
                Was::Same => return held_text(pfx, held, wrote),
                Was::Moved(dx, dy) => {
                    let mut moved: Vec<(String, String)> = Vec::with_capacity(held.len());
                    for (name, value) in held {
                        if name == "draw:transform" {
                            let text = translated(value, dx, dy, self.unit).ok_or(WriteError::Unsupported("a length too large to write"))?;
                            moved.push((name.clone(), text));
                        } else {
                            moved.push((name.clone(), value.clone()));
                        }
                    }
                    return held_text(pfx, &moved, wrote);
                }
                Was::Changed => {}
            }
        }
        let mut text = String::new();
        for (attr, cell, value) in [("svg:width", "Width", w), ("svg:height", "Height", h)] {
            let unit = self.unit_for(read, attr, sheet, cell);
            let local = local(attr);
            text.push_str(&pfx.attr(Ns::Svg, local, &length_in(value, unit)?));
            wrote.push((Ns::Svg, static_name(local)));
        }
        let top = self.height - centre.1;
        if !flipped && angle == 0.0 {
            for (attr, cell, value) in [("svg:x", "PinX", centre.0 - w / 2.0), ("svg:y", "PinY", top - h / 2.0)] {
                let unit = self.unit_for(read, attr, sheet, cell);
                let local = local(attr);
                text.push_str(&pfx.attr(Ns::Svg, local, &length_in(value, unit)?));
                wrote.push((Ns::Svg, static_name(local)));
            }
        } else {
            // **A frame that is flipped keeps its flip**: a plain element has no mirror of its own, so the flip a shape was read with, or was given, is in the transform (the reader's
            // `FlipY`), and a frame written with a turn or none would lose it.
            let unit = self.unit_for(read, "draw:transform", sheet, "PinX");
            let transform = placing(angle, (centre.0, top), (w, h), flipped, unit).ok_or(WriteError::Unsupported("a length too large to write"))?;
            text.push_str(&pfx.attr(Ns::Draw, "transform", &transform));
            wrote.push((Ns::Draw, "transform"));
        }
        Ok(text)
    }
}
