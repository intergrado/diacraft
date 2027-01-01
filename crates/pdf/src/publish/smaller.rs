//! Minimum size: how small each picture of a file can be. A file is written twice. The first is the standard one, and while it is written this keeps how large each picture is drawn; in the
//! second a picture has no more than [`PIXELS_PER_INCH`] at that size, and a photograph is a JPEG.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use diacraft_picture::{JpegChoices, JpegColor, Pixels, write};
use diacraft_render::Pixmap;
use diacraft_render::export::pixmap_png;

use super::photograph::bare;
use super::shrunk::shrunk;
use crate::target::{PictureFile, PictureKey};

/// The most pixels to the inch of a picture at the size it is drawn.
const PIXELS_PER_INCH: f64 = 150.0;

/// How much of a pixel a size may pass a whole number of them by before it takes one more.
const ROUNDING: f64 = 1.0e-3;

/// The quality a photograph is written with when its own file cannot be kept, of 100.
const QUALITY: u8 = 85;

/// What is known of the pictures of a file.
#[derive(Default)]
pub(crate) struct Smaller {
    uses: HashMap<PictureKey, Use>,
    /// The JPEG files that pictures were decoded from, by the picture's address. The `Weak` keeps the address from being given to another picture.
    photographs: HashMap<usize, (Weak<Pixmap>, Arc<[u8]>)>,
    /// The first file is whole: its pictures are now written smaller.
    known: bool,
}

/// A picture of the first file.
#[derive(Clone, Copy, Default)]
struct Use {
    /// The largest size it is drawn at, in inches.
    width: f64,
    height: f64,
    /// Its bytes in that file.
    bytes: usize,
    photograph: bool,
}

impl Smaller {
    /// `image`, which is to be drawn, was decoded from the file `bytes`.
    pub(crate) fn came_from(&mut self, image: &Arc<Pixmap>, bytes: &Arc<[u8]>) {
        if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            self.photographs.entry(Arc::as_ptr(image) as usize).or_insert_with(|| (Arc::downgrade(image), Arc::clone(bytes)));
        }
    }

    /// The picture `key` is drawn `width` by `height` inches large.
    pub(crate) fn drawn(&mut self, key: PictureKey, image: &Arc<Pixmap>, (width, height): (f64, f64)) {
        if self.known {
            return;
        }
        let photograph = self.photographs.contains_key(&(Arc::as_ptr(image) as usize));
        let used = self.uses.entry(key).or_default();
        // A size that is no number is as large as any.
        let larger = |so_far: f64, now: f64| if now.is_finite() { so_far.max(now.abs()) } else { f64::MAX };
        (used.width, used.height) = (larger(used.width, width), larger(used.height, height));
        used.photograph |= photograph;
    }

    /// The picture `key` takes `bytes` in the first file.
    pub(crate) fn wrote(&mut self, key: PictureKey, bytes: usize) {
        if !self.known {
            self.uses.entry(key).or_default().bytes = bytes;
        }
    }

    /// The same for the second file; `None` when no picture of the first can be smaller.
    pub(crate) fn for_second_file(mut self) -> Option<Smaller> {
        self.known = true;
        let gains = self.uses.iter().any(|(key, used)| used.photograph || size_of(used, *key) != (key.width, key.height));
        gains.then_some(self)
    }

    /// The picture `key` as the second file holds it; `None` where the first file has it no larger, and while that is written.
    pub(crate) fn file_of(&self, key: PictureKey, image: &Arc<Pixmap>) -> Option<PictureFile> {
        let used = self.uses.get(&key).filter(|_| self.known)?;
        let (width, height) = size_of(used, key);
        let whole = (width, height) == (image.width(), image.height());
        let photograph = self.photographs.get(&(Arc::as_ptr(image) as usize)).map(|(_, bytes)| bytes);
        let own = photograph.and_then(|file| bare(file));
        // A photograph's own file, without what is said about it, is kept rather than written again, and in place of a smaller picture that takes more bytes.
        let made = match (whole, photograph) {
            (true, None) => None,
            (true, Some(_)) if own.is_some() => None,
            (true, Some(_)) => jpeg_of(image),
            (false, Some(_)) => jpeg_of(&shrunk(image, width, height)),
            (false, None) => pixmap_png(&shrunk(image, width, height)).ok().map(|bytes| PictureFile { bytes, jpeg: false }),
        };
        let most = made.as_ref().map_or(used.bytes, |made| made.bytes.len().min(used.bytes));
        let own = own.filter(|bytes| bytes.len() < most).map(|bytes| PictureFile { bytes, jpeg: true });
        own.or(made).filter(|file| file.bytes.len() < used.bytes)
    }
}

/// The size `key` needs in pixels at the largest it is drawn, never more than it has.
fn size_of(used: &Use, key: PictureKey) -> (u16, u16) {
    (needed(used.width, key.width), needed(used.height, key.height))
}

/// How many of `pixels` a side of `inches` needs.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number from 1 to below a side of 16 bits")]
fn needed(inches: f64, pixels: u16) -> u16 {
    let need = (inches * PIXELS_PER_INCH - ROUNDING).ceil().max(1.0);
    if need < f64::from(pixels) { need as u16 } else { pixels }
}

/// The picture as a JPEG; `None` when it has see-through pixels, which a JPEG cannot hold.
fn jpeg_of(pixels: &Pixmap) -> Option<PictureFile> {
    let rgba = pixels.data_as_u8_slice();
    if rgba.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != u8::MAX) {
        return None;
    }
    let ppi = (PIXELS_PER_INCH, PIXELS_PER_INCH);
    let pixels = Pixels::new(u32::from(pixels.width()), u32::from(pixels.height()), rgba.to_vec(), ppi).ok()?;
    let choices = JpegChoices { color: JpegColor::Ycc, quality: QUALITY, ..JpegChoices::default() };
    write::jpeg(&pixels, &choices).ok().map(|bytes| PictureFile { bytes, jpeg: true })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/publish/smaller/tests.rs"]
mod tests;
