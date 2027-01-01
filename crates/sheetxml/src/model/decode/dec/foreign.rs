//! The `foreign` element of a shape: its attributes, the picture it shows and the PNG that stands for that picture.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Ext, ForeignData, Media};

use super::super::Ours;
use super::{Dec, MEDIA_SHARED_PER_BLOB, set_native};
use crate::model::CodecError;
use crate::model::kept::Rest;
use crate::model::stand_in::is_png;
use crate::model::vocab::{at, el};
use crate::sheet::ns::Scope;

/// What a `foreign` element says of the picture it shows and of its stand-in.
#[derive(Default)]
struct Shown {
    picture: Option<Arc<Media>>,
    /// Whether the element had a `picture`: one whose bytes are lost still is one.
    had_picture: bool,
    stand_in: Option<Arc<Media>>,
}

impl Dec<'_> {
    pub(super) fn foreign(&mut self, e: &El, sc: &Scope<Ours>) -> Result<ForeignData, CodecError> {
        let (mut rel_id, mut text) = (None, None);
        self.fields(e, sc, |_, n, v| {
            match n {
                at::REL_ID => rel_id = Some(Self::arc(&v)),
                at::TEXT => text = Some(Self::arc(&v)),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        let mut shown = Shown::default();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::PICTURE => {
                    shown.had_picture = true;
                    shown.picture = d.picture(child, csc)?;
                }
                el::STAND_IN => shown.stand_in = d.stand_in(child, csc)?,
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        set_native(&mut ext, native);
        let picture = self.keep_stand_in(shown);
        Ok(ForeignData { attrs: rest.raw, rel_id, picture, text, passthrough: rest.kept, ext })
    }

    /// Keeps the stand-in of `shown` for its picture, as one that a file held, and gives the picture. A stand-in that has no picture, or that is past what is kept, is content with no
    /// place.
    fn keep_stand_in(&mut self, shown: Shown) -> Option<Arc<Media>> {
        let Shown { picture, had_picture, stand_in } = shown;
        match (&picture, stand_in) {
            (Some(picture), Some(png)) => {
                self.stand_ins.insert(Arc::clone(picture), png, true);
                if self.stand_ins.png(picture).is_none() {
                    self.saw_unknown();
                }
            }
            // Its picture is noted as lost.
            (None, Some(_)) if !had_picture => self.saw_unknown(),
            _ => {}
        }
        picture
    }

    fn picture(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<Arc<Media>>, CodecError> {
        let (mut part, mut content_type, mut blob) = (String::new(), String::new(), None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::PART => part = v.into_owned(),
                at::TYPE => content_type = v.into_owned(),
                at::BLOB => blob = Some(d.u32(&v)?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let Some(blob) = blob else { return Err(self.bad("a picture with no blob")) };
        self.media_of(blob, &part, &content_type)
    }

    /// The PNG of a `stand-in`: `None` when its bytes are lost, which is noted, or are no PNG, which is content with no place.
    fn stand_in(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<Arc<Media>>, CodecError> {
        let (mut part, mut blob) = (String::new(), None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::PART => part = v.into_owned(),
                at::BLOB => blob = Some(d.u32(&v)?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let Some(blob) = blob else { return Err(self.bad("a stand-in with no blob")) };
        let png = self.media_of(blob, &part, "image/png")?;
        if png.as_ref().is_some_and(|png| !is_png(&png.bytes)) {
            self.saw_unknown();
            return Ok(None);
        }
        Ok(png)
    }

    /// The media of blob `blob` under this part name and type, one for all that name it so: `None` when the bytes are lost, which is noted.
    fn media_of(&mut self, blob: u32, part: &str, content_type: &str) -> Result<Option<Arc<Media>>, CodecError> {
        let Some(bytes) = self.blob(blob)? else {
            self.lost_picture(blob)?;
            return Ok(None);
        };
        if let Some(shared) = self.media.get(&blob).and_then(|list| list.iter().find(|m| *m.part == *part && *m.content_type == *content_type)) {
            return Ok(Some(Arc::clone(shared)));
        }
        let media = Arc::new(Media { part: Self::arc(part), content_type: Self::arc(content_type), bytes });
        let list = self.media.entry(blob).or_default();
        if list.len() < MEDIA_SHARED_PER_BLOB {
            list.push(Arc::clone(&media));
        }
        Ok(Some(media))
    }
}
