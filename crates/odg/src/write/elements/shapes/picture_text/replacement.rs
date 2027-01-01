//! The PNG replacement of an SVG or WebP picture among the images that a picture frame keeps.

use diacraft_doc::standin::Original;

use super::super::{Editor, KeptMarkup, NewShape, local_of};
use crate::write::markup::scan::ScanPage;
use crate::write::{WriteError, markup};

impl Editor<'_, '_> {
    /// Notes whether a kept image of a picture frame is the PNG replacement of an SVG or WebP one: the first image kept after the picture shown, or any PNG kept before it.
    pub(in crate::write) fn note_replacement(
        &mut self,
        out: &mut KeptMarkup,
        behind: bool,
        n: &NewShape,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<(), WriteError> {
        if local_of(&el.name) != "image" {
            return Ok(());
        }
        if behind {
            if out.replacement.is_none() {
                out.replacement = Some(self.is_png_image(n, el, page, pfx)?);
            }
        } else {
            let needs_png = n.shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some_and(|media| Original::of_media(media).is_some());
            if needs_png && out.replacement != Some(true) && self.is_png_image(n, el, page, pfx)? {
                out.replacement = Some(true);
            }
        }
        Ok(())
    }

    /// Whether the kept `draw:image` `el`, after the picture the frame shows, is a PNG: the entry its link names holds one (or is the entry the stand-in of the picture was read
    /// from), or, in a flat drawing, its inline data begins as a PNG's does.
    pub(super) fn is_png_image(
        &mut self,
        n: &NewShape,
        el: &diacraft_doc::RawElement,
        page: &ScanPage,
        pfx: &markup::emit::Pfx,
    ) -> Result<bool, WriteError> {
        let Some((_, href)) = self.image_href(el, page, pfx) else {
            // The first characters of the base64 of a PNG's first eight bytes.
            let png = |data: &diacraft_doc::RawElement| {
                data.children.iter().find_map(|t| match t {
                    diacraft_doc::RawNode::Text(t) => Some(t.trim_start().starts_with("iVBORw0KGg")),
                    _ => None,
                })
            };
            return Ok(el
                .children
                .iter()
                .any(|c| matches!(c, diacraft_doc::RawNode::Element(data) if local_of(&data.name) == "binary-data" && png(data) == Some(true))));
        };
        let decoded = crate::package::percent_decode(href);
        let name = decoded.strip_prefix("./").unwrap_or(&decoded);
        let stands = n.shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).and_then(|m| self.doc.stand_ins.png(m));
        if stands.is_some_and(|png| &*png.part == name) {
            return Ok(true);
        }
        self.work.charge_steps(1)?;
        self.work.replacement_compares = self.work.replacement_compares.saturating_add(1);
        let at = self.part_named(href)?;
        Ok(at.and_then(|at| self.doc.parts.get(at)).is_some_and(|p| p.bytes.starts_with(&[0x89, b'P', b'N', b'G'])))
    }
}
