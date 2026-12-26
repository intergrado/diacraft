//! The pictures of a PDF, each encoded, counted and made once for the length of a print or of an export.

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::{Arc, Weak};

use craft_pdf::write::backend as krilla;
use diacraft_render::export::{ExportError, pixmap_png};
use diacraft_render::{Pixmap, Target as _, gray_pixmap};
use krilla::geom::Size;
use krilla::image::Image;
use kurbo::{Affine, Rect};

use super::{BYTES_PER_PAINT, PdfTarget, in_range, xf};
use crate::POINTS_PER_INCH;
use crate::publish::smaller::Smaller;

/// The pictures made so far. Each is found by the address of its `Arc`, so that a further draw of it costs a constant, and by its pixels, for one that comes as another
/// `Arc` (the renderer let it go and decoded it again, or two parts hold the same bytes). **No pixel is held**: the `Weak` keeps the address from being given to another
/// picture for as long as the entry lives, and frees the pixels when the renderer lets the picture go.
#[derive(Default)]
pub(crate) struct Pictures {
    by_address: HashMap<(usize, bool), (Weak<Pixmap>, PictureKey)>,
    by_pixels: HashMap<PictureKey, Image>,
    hasher: RandomState,
    /// The file is an archive, which may not ask a reader to smooth its pictures.
    archive: bool,
    /// What makes the pictures of a file of minimum size smaller.
    smaller: Option<Smaller>,
}

/// A picture by its pixels: its size, whether it is written in greys, and a hash of its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PictureKey {
    pub(crate) width: u16,
    pub(crate) height: u16,
    pub(crate) gray: bool,
    pub(crate) hash: u64,
}

/// A picture encoded, as a PNG or as a JPEG.
pub(crate) struct PictureFile {
    pub(crate) bytes: Vec<u8>,
    pub(crate) jpeg: bool,
}

impl Pictures {
    /// The pictures of a published file, an archive or not. With `smallest`, how large each is drawn is kept for [`Pictures::for_second_file`].
    pub(crate) fn published(archive: bool, smallest: bool) -> Pictures {
        Pictures { archive, smaller: smallest.then(Smaller::default), ..Pictures::default() }
    }

    /// The pictures of the file written again in minimum size; `None` when none of them can be smaller.
    pub(crate) fn for_second_file(self) -> Option<Pictures> {
        // The same hasher, so that a picture is known by its pixels in both files.
        let smaller = self.smaller?.for_second_file()?;
        Some(Pictures { hasher: self.hasher, archive: self.archive, smaller: Some(smaller), ..Pictures::default() })
    }

    /// Whether a reader is asked to smooth a picture it shows larger than its pixels.
    pub(super) fn smoothed(&self) -> bool {
        !self.archive
    }

    /// `image`, which is drawn next, was decoded from the file `bytes`.
    pub(super) fn came_from(&mut self, image: &Arc<Pixmap>, bytes: &Arc<[u8]>) {
        if let Some(smaller) = &mut self.smaller {
            smaller.came_from(image, bytes);
        }
    }

    /// What `image` is known by, grey or not, and the picture made for it, if there is one.
    fn find(&mut self, image: &Arc<Pixmap>, gray: bool) -> (PictureKey, Option<Image>) {
        let address = (Arc::as_ptr(image) as usize, gray);
        let key = match self.by_address.get(&address) {
            Some((_, key)) => *key,
            None => {
                let hash = self.hasher.hash_one(image.data_as_u8_slice());
                let key = PictureKey { width: image.width(), height: image.height(), gray, hash };
                self.by_address.insert(address, (Arc::downgrade(image), key));
                key
            }
        };
        (key, self.by_pixels.get(&key).cloned())
    }

    /// `image` encoded: a PNG, or what a file of minimum size holds in its place.
    fn encoded(&mut self, key: PictureKey, image: &Arc<Pixmap>) -> Result<PictureFile, ExportError> {
        if key.gray {
            return Ok(PictureFile { bytes: pixmap_png(&gray_pixmap(image))?, jpeg: false });
        }
        if let Some(file) = self.smaller.as_ref().and_then(|smaller| smaller.file_of(key, image)) {
            return Ok(file);
        }
        let bytes = pixmap_png(image)?;
        if let Some(smaller) = &mut self.smaller {
            smaller.wrote(key, bytes.len());
        }
        Ok(PictureFile { bytes, jpeg: false })
    }
}

impl PdfTarget<'_> {
    /// Draws a picture (premultiplied RGBA, y down), in greys when `gray`, through `place`, its pixel space to paper inches; or writes it down, where what is drawn is being recorded.
    pub(super) fn picture(&mut self, image: &Arc<Pixmap>, place: Affine, gray: bool) {
        if let Some(capture) = &mut self.capture {
            if gray {
                capture.gray_image(image, place)
            } else {
                capture.image(image, place)
            }
            return;
        }
        if !self.visible() {
            return;
        }
        let m = self.to_px * place;
        let Some(made) = self.made_picture(image, gray, m) else { return };
        let (Some(size), true) = (Size::from_wh(f32::from(image.width()), f32::from(image.height())), in_range(&m.as_coeffs())) else {
            return;
        };
        self.widen(m, || Rect::new(0.0, 0.0, f64::from(image.width()), f64::from(image.height())));
        self.mark_drawing();
        self.surface.push_transform(&xf(m));
        self.surface.draw_image(made, size);
        self.surface.pop();
    }

    /// The picture as the file holds it, drawn through `m` (its pixels to points): encoded, counted and made for its first draw and counted a constant for each further one (the file holds it
    /// once however often it is drawn). `None`: nothing is to be drawn.
    fn made_picture(&mut self, image: &Arc<Pixmap>, gray: bool, m: Affine) -> Option<Image> {
        let (key, known) = self.pictures.find(image, gray);
        if let Some(smaller) = &mut self.pictures.smaller {
            let [a, b, c, d, ..] = m.as_coeffs();
            let inches = |x: f64, y: f64, pixels: u16| x.hypot(y) * f64::from(pixels) / POINTS_PER_INCH;
            smaller.drawn(key, image, (inches(a, b, key.width), inches(c, d, key.height)));
        }
        if let Some(made) = known {
            return self.charge(BYTES_PER_PAINT).then_some(made);
        }
        let file = match self.pictures.encoded(key, image) {
            Ok(file) => file,
            Err(e) => {
                self.failed.get_or_insert(e);
                return None;
            }
        };
        if !self.charge(BYTES_PER_PAINT + file.bytes.len() as u64) {
            return None;
        }
        let smoothed = self.pictures.smoothed();
        // A photograph's colours are the numbers it holds, as they are when it is written as pixels: a profile in it is left aside.
        let made =
            if file.jpeg { Image::from_jpeg_with_icc(file.bytes.into(), None, smoothed) } else { Image::from_png(file.bytes.into(), smoothed) };
        match made {
            Ok(made) => {
                self.pictures.by_pixels.insert(key, made.clone());
                Some(made)
            }
            Err(why) => {
                self.failed.get_or_insert(ExportError::Encode(format!("a picture could not be written: {why}")));
                None
            }
        }
    }
}
