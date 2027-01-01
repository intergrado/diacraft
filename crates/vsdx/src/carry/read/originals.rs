//! The originals of pictures that DiaCraft's part carries, read back once for the whole of a read.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Media;
use diacraft_doc::stamp::Stamp;
use diacraft_doc::standin::Original;
use diacraft_sheetxml::model::stamp_of_bytes;
use diacraft_sheetxml::price::arc_str;

use super::{Decoded, Drop, Parts, State, TEXT_BYTES_PER_STEP, spend};
use crate::read::reader::Reader;

/// What a picture item says of the original it names.
#[derive(Clone, Copy)]
pub(super) struct Named<'e> {
    /// The `Id` of the relationship that leads to the part of DiaCraft's own.
    pub path: &'e str,
    pub size: u64,
    pub kind: Original,
    /// The stamp of the PNG that stands for the original.
    pub fp: Stamp,
}

/// A picture read back from one PNG part and one original: every item that names the two passes its own checks against these.
struct Made {
    stamp: Stamp,
    size: u64,
    kind: Original,
    /// `None` once it was let go of with the master that showed it.
    media: Option<Arc<Media>>,
}

/// The pictures read back so far, by the folded name of the PNG part and the relationship of the original: shapes that showed one PNG show one picture again.
#[derive(Default)]
pub(crate) struct Originals {
    made: HashMap<(String, String), Made>,
    /// The pictures that [`Originals::let_go`] is to let go of: those made since it was last asked.
    since: Vec<(String, String)>,
}

impl Originals {
    /// Lets go of the pictures made since this was last called. That they were read, and what their items are checked against, is remembered.
    pub(crate) fn let_go(&mut self) {
        for key in std::mem::take(&mut self.since) {
            if let Some(made) = self.made.get_mut(&key) {
                made.media = None;
            }
        }
    }

    fn put(&mut self, key: (String, String), named: Named<'_>, media: &Arc<Media>) {
        self.since.push(key.clone());
        self.made.insert(key, Made { stamp: named.fp, size: named.size, kind: named.kind, media: Some(Arc::clone(media)) });
    }
}

impl Reader<'_> {
    /// The picture that `png` stands for by the item that says `named`, or `None` for an item that is dropped or left out, which is counted or said here. A pair of a PNG and an original that was
    /// read is not hashed or counted again, and each item that names the pair still passes its own checks: the PNG's stamp, and the original's size and type.
    pub(super) fn original_of_item(&mut self, png: &Arc<Media>, named: Named<'_>, parts: &mut Parts<'_>, state: &mut State) -> Option<Arc<Media>> {
        let key = (diacraft_opc::name::fold(&png.part), named.path.to_owned());
        if let Some(made) = self.originals.made.get(&key) {
            if made.stamp != named.fp {
                self.drop_item(Drop::Stale);
                return None;
            }
            if made.size != named.size {
                self.picture_missing();
                return None;
            }
            if made.kind != named.kind {
                self.left_out(state, Decoded::Damaged, "a picture");
                return None;
            }
            if let Some(media) = &made.media {
                return Some(Arc::clone(media));
            }
        } else {
            spend(state, (png.bytes.len() as u64 / TEXT_BYTES_PER_STEP).max(1));
            if state.stopped {
                return None;
            }
            crate::work::carry_png_checked(png.bytes.len());
            if stamp_of_bytes(&png.bytes) != named.fp {
                self.drop_item(Drop::Stale);
                return None;
            }
            crate::work::carry_part_read(1);
            self.notes.report.carry.parts_seen = self.notes.report.carry.parts_seen.saturating_add(1);
        }
        let Some(media) = self.read_original(png, named, parts) else {
            self.picture_missing();
            return None;
        };
        if Original::for_vsdx(&media) != Some(named.kind) {
            self.left_out(state, Decoded::Damaged, "a picture");
            return None;
        }
        self.originals.put(key, named, &media);
        Some(media)
    }

    /// The original as a picture, its bytes copied once and charged to the pool first. One that somebody holds is charged too, and is not read again.
    fn read_original(&mut self, png: &Arc<Media>, named: Named<'_>, parts: &mut Parts<'_>) -> Option<Arc<Media>> {
        let as_named = |media: &Arc<Media>| media.bytes.len() as u64 == named.size && &*media.content_type == named.kind.media_type();
        if let Some(held) = self.media.held_original(named.path, &png.part).filter(as_named) {
            return self.take_exact(arc_str(held.bytes.len())).is_ok().then_some(held);
        }
        let bytes = match parts.copies.get(named.path) {
            Some(copy) => copy.clone().filter(|bytes| bytes.len() as u64 == named.size)?,
            None => {
                let target = parts.by_id.get(named.path).and_then(|row| row.target.as_deref())?;
                let copy = self.blob_of(target, named.size)?;
                parts.copies.insert(named.path.to_owned(), Some(Arc::clone(&copy)));
                copy
            }
        };
        let media = Media { part: Arc::clone(&png.part), content_type: Arc::from(named.kind.media_type()), bytes };
        Some(self.media.one_original(named.path, &png.part, Arc::new(media)))
    }

    /// The bytes of the part `target` of DiaCraft's own, copied for the model and charged to the pool first; `None` where the part is not `size` long, which the archive says before anything is
    /// inflated, or the pool cannot pay. **Where parts are inflated when they are asked for, one is inflated twice at the most**, whatever number of masters name it: the second copy is held until
    /// the read ends, as a picture's is.
    pub(super) fn blob_of(&mut self, target: &str, size: u64) -> Option<Arc<[u8]>> {
        let len = self.len_of(target);
        if !self.has_part(target) || len as u64 != size {
            return None;
        }
        // The name of a part starts with `/`, so this key is no part's.
        let key = self.media.live.is_some().then(|| format!("blob {}", diacraft_opc::name::fold(target)));
        if let Some(Some(held)) = key.as_deref().and_then(|key| self.media.image(key)) {
            return Some(Arc::clone(&held.bytes));
        }
        let again = key.as_deref().is_some_and(|key| self.media.was_let_go(key));
        let price = arc_str(len);
        let paid = if again { self.staying(|reader| reader.take_exact(price)) } else { self.take_exact(price) };
        paid.ok()?;
        let copy = Arc::<[u8]>::from(&*self.bytes_of(target)?);
        crate::work::carry_blob_bytes(len);
        if let Some(key) = key {
            let media = Media { part: Arc::from(target), content_type: Arc::default(), bytes: Arc::clone(&copy) };
            self.media.put_image(key, Some(Arc::new(media)));
        }
        Some(copy)
    }
}
