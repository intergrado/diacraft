//! What a text keeps of its OpenDocument markup, read back, and where its links stand, as an element and back.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Kept, OdfLinkPlace, OdfLinks, OdfParagraph, OdfText, Passthrough};

use crate::model::CodecError;
use crate::model::decode::{Dec, Ours};
use crate::model::encode::Encoder;
use crate::model::kept::Rest;
use crate::model::stamp::Stamp;
use crate::model::vocab::{at, el};
use crate::sheet::ns::Scope;

impl Encoder<'_> {
    /// Where the links of a text stand, in `o`, the `odf` of the text; nothing for a text whose links stand where the file's paragraphs have them.
    pub(super) fn text_links(&mut self, o: &mut El, links: Option<&OdfLinks>) -> Result<(), CodecError> {
        let Some(OdfLinks { characters, lost, places }) = links else { return Ok(()) };
        let mut e = self.elem(el::TEXT_LINKS);
        e.attrs.push((at::CHARACTERS.to_owned(), characters.text()));
        Self::put_u32(&mut e, at::LOST, *lost, 0);
        for OdfLinkPlace { paragraph, run, at, from, to } in places {
            let mut link = self.elem(el::TEXT_LINK);
            for (name, value) in [(at::TEXT_PARAGRAPH, *paragraph), (at::TEXT_RUN, *run), (at::AT, *at), (at::FROM, *from), (at::TO, *to)] {
                Self::put_u32(&mut link, name, value, 0);
            }
            self.add(&mut e, link)?;
        }
        self.add(o, e)
    }
}

impl Dec<'_> {
    /// The `odf` element of a text. The ordinals of its paragraphs and runs make the keys of the unknown content its records kept (see [`Encoder::odf_text`]).
    pub(in crate::model) fn odf_text(&mut self, o: &El, sc: &Scope<Ours>, out: &mut OdfText) -> Result<(), CodecError> {
        self.fields(o, sc, |_, _, _| Ok(false))?;
        // What a newer build wrote on the element is kept with what the data form keeps: its attributes first, and its elements after the nodes the data form kept.
        let mut rest = Rest { raw: self.native_attrs(sc)?, ..Rest::default() };
        let mut paragraphs: Vec<OdfParagraph> = Vec::new();
        let mut links: Option<Arc<OdfLinks>> = None;
        let mut unknown = Passthrough::new();
        self.children(o, sc, Some(&mut unknown), |d, child, local, csc| {
            match local {
                el::PARAGRAPH => {
                    let p = paragraphs.len();
                    paragraphs.push(d.paragraph(p, child, csc)?);
                }
                el::TEXT_LINKS => links = Some(Arc::new(d.text_links(child, csc)?)),
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        if !unknown.is_empty() {
            rest.kept.nodes_mut().append(unknown.nodes_mut());
        }
        *out = OdfText { kept: Kept { raw: rest.raw, kept: rest.kept }, paragraphs, links };
        Ok(())
    }

    /// Where the links of a text stand. **A place is read as it is written, whether or not the text has it**: whoever asks for the links leaves out what names none.
    fn text_links(&mut self, e: &El, sc: &Scope<Ours>) -> Result<OdfLinks, CodecError> {
        let (mut characters, mut lost) = (None, 0);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::CHARACTERS => characters = Some(Stamp::parse(&v).ok_or_else(|| d.bad("a stamp that is not 16 lowercase hex digits"))?),
                at::LOST => lost = d.u32(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let Some(characters) = characters else { return Err(self.bad("the links of a text with no stamp of its characters")) };
        let mut places: Vec<OdfLinkPlace> = Vec::new();
        self.children(e, sc, None, |d, child, local, csc| {
            if local != el::TEXT_LINK {
                return Ok(false);
            }
            places.push(d.text_link(child, csc)?);
            Ok(true)
        })?;
        Ok(OdfLinks { characters, lost, places })
    }

    fn text_link(&mut self, e: &El, sc: &Scope<Ours>) -> Result<OdfLinkPlace, CodecError> {
        let mut place = OdfLinkPlace { paragraph: 0, run: 0, at: 0, from: 0, to: 0 };
        self.fields(e, sc, |d, n, v| {
            let field = match n {
                at::TEXT_PARAGRAPH => &mut place.paragraph,
                at::TEXT_RUN => &mut place.run,
                at::AT => &mut place.at,
                at::FROM => &mut place.from,
                at::TO => &mut place.to,
                _ => return Ok(false),
            };
            *field = d.u32(&v)?;
            Ok(true)
        })?;
        Ok(place)
    }
}
