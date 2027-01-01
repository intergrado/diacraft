//! The `foreign` element of a shape: what it shows, and the PNG that stands for its picture.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{ForeignData, Media};

use super::super::CodecError;
use super::super::stand_in::written_stand_in;
use super::super::vocab::{at, el};
use super::Encoder;

impl Encoder<'_> {
    pub(super) fn foreign(&mut self, f: &ForeignData) -> Result<El, CodecError> {
        let ForeignData { attrs, rel_id, picture, text, passthrough, ext } = f;
        let mut e = self.elem(el::FOREIGN);
        self.put_opt(&mut e, at::REL_ID, rel_id.as_ref())?;
        self.put_opt(&mut e, at::TEXT, text.as_ref())?;
        self.raw_attrs(&mut e, attrs)?;
        if let Some(media) = picture {
            self.picture(&mut e, media)?;
        }
        self.kept(&mut e, passthrough)?;
        self.ext_kept(&mut e, ext)?;
        self.native_end(&mut e, ext.get().map(|d| &d.native))?;
        Ok(e)
    }

    /// The `picture` of `media` and, when a file held a PNG beside it, the `stand-in` after it.
    fn picture(&mut self, foreign: &mut El, media: &Arc<Media>) -> Result<(), CodecError> {
        let Media { part, content_type, bytes } = &**media;
        let mut picture = self.elem(el::PICTURE);
        self.put_req(&mut picture, at::PART, part)?;
        self.put_req(&mut picture, at::TYPE, content_type)?;
        let id = self.blob(bytes, content_type)?;
        picture.attrs.push((at::BLOB.to_owned(), id.0.to_string()));
        self.add(foreign, picture)?;
        let stand_ins = self.stand_ins.clone();
        let Some(png) = written_stand_in(&stand_ins, media) else { return Ok(()) };
        let mut stand_in = self.elem(el::STAND_IN);
        self.put_req(&mut stand_in, at::PART, &png.part)?;
        let id = self.blob(&png.bytes, &png.content_type)?;
        stand_in.attrs.push((at::BLOB.to_owned(), id.0.to_string()));
        self.add(foreign, stand_in)
    }
}
