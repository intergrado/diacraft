//! A metafile read, with its bitmaps decoded, kept between frames.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_metafile as mf;

use crate::frames::limits::MAX_PICTURE_PIXELS;
use crate::painting::picture::{Decoded, Format, check_size, header_size, pixmap_of, raster, sniff, to_pixmap};

use super::shading::{Shade, Shading};
use super::waiting::{Pending, Waiting};
use super::{Bitmap, DecodeRoom, NotDrawn, key_of};

/// The most calls ([`MetaPicture::work`], one a frame) that decode a picture's bitmaps. A picture whose bitmaps need more frames' time than
/// this has the rest marked as not drawn, for a reason that is stated, and is whole after that.
pub(crate) const MAX_DECODING_FRAMES: u32 = 8;

/// A metafile read, with its bitmaps decoded, kept between frames. The parse is kept at once; the bitmaps are decoded in the time a frame
/// has, from the first not yet decoded, a frame at a time, so that a picture that needs several frames' time finishes and stays kept.
pub(crate) struct MetaPicture {
    pub(super) pic: mf::Picture,
    /// The bitmaps by the address of the (emptied) data an item holds: items that draw one image share one entry.
    pub(super) bitmaps: HashMap<usize, Result<Bitmap, NotDrawn>>,
    /// The shadings of the path gradients by the address of the boundary: items filled by one brush share one entry.
    pub(super) shadings: HashMap<usize, Result<Shading, NotDrawn>>,
    /// The pixels of the shadings in a file that writes one out for each path it fills.
    pub(super) written: u64,
    /// The images still to be decoded and then the shadings still to be made, in the order the picture first draws them.
    pending: VecDeque<Waiting>,
    /// Pixels decoded so far, for the running total (`MAX_PICTURE_PIXELS`).
    total: u64,
    /// How many times decoding has been given a frame's time.
    frames: u32,
    /// How many bitmaps and shadings this picture has made into pixels, in all its frames.
    decodes: u64,
    /// What the parsed picture costs to keep, worked out once (a million items are not walked each frame).
    base_cost: u64,
}

impl MetaPicture {
    /// Keeps a picture: each distinct bitmap is found (by its header's size, not decoded), the bytes of the picture's items are let go, and
    /// decoding starts with `time_left`.
    pub(crate) fn new(mut pic: mf::Picture, room: &mut DecodeRoom) -> MetaPicture {
        let mut bitmaps: HashMap<usize, Result<Bitmap, NotDrawn>> = HashMap::new();
        let mut pending: VecDeque<Waiting> = VecDeque::new();
        // The emptied data that stands for an image in its items, by the address of the data it replaced.
        let mut stubs: HashMap<usize, Arc<Vec<u8>>> = HashMap::new();
        for item in &mut pic.items {
            let mf::Drawn::Bitmap(b) = &mut item.drawn else { continue };
            let old = key_of(&b.image);
            let stub = match stubs.get(&old) {
                Some(stub) => Arc::clone(stub),
                None => {
                    let stub = Arc::new(Vec::new());
                    match image_size(&b.image) {
                        Err(why) => {
                            bitmaps.insert(Arc::as_ptr(&stub) as usize, Err(why));
                        }
                        Ok(size) => pending.push_back(Waiting::Image(Pending { stub: Arc::clone(&stub), image: b.image.clone(), size })),
                    }
                    stubs.insert(old, Arc::clone(&stub));
                    stub
                }
            };
            b.image = match &b.image {
                mf::Image::Rgba { width, height, .. } => mf::Image::Rgba { width: *width, height: *height, data: stub },
                mf::Image::Encoded(_) => mf::Image::Encoded(stub),
            };
        }
        let shades = Shade::all_of(&pic);
        let written = shades.iter().map(Shade::written).fold(0, u64::saturating_add);
        pending.extend(shades.into_iter().map(Waiting::Shade));
        let base_cost = pic.cost();
        let mut meta = MetaPicture { pic, bitmaps, shadings: HashMap::new(), written, pending, total: 0, frames: 0, decodes: 0, base_cost };
        meta.work(room);
        meta
    }

    /// Decodes the images not yet decoded, in order, while the room's time lasts, and one more when the frame's forced decode is unused (and
    /// then it is used): a frame with no time left still moves one picture on, so that pictures finish (one bitmap's decode is bounded by the
    /// caps). **A running total of pixels** is kept (`MAX_PICTURE_PIXELS`), and an image that would take it past the cap is not decoded: it is
    /// marked as not drawn, with the cap as the reason. After [`MAX_DECODING_FRAMES`] calls what is left is marked as not drawn too, for the
    /// time it needs, so a picture that the forced decode never reaches (a page of many pictures) is whole all the same.
    pub(crate) fn work(&mut self, room: &mut DecodeRoom) {
        let started = room.clock.now();
        while !self.pending.is_empty() {
            if room.left.is_some_and(|left| room.clock.since(started) >= left) {
                if !room.force {
                    break;
                }
                room.force = false;
            }
            // The work of a decode is the pixels the header gives, taken from the room before it is made; past it, the image waits (a forced decode is the
            // clock's, and never the work's). A shading's is its pixels too, more of them for a boundary of many points.
            let wanted = self.pending.front().map_or(0, Waiting::effort);
            if wanted > room.pixels {
                room.short = true;
                break;
            }
            let Some(next) = self.pending.pop_front() else { break };
            let pixels = next.pixels();
            let past = self.total.saturating_add(pixels) > MAX_PICTURE_PIXELS;
            let cap = || NotDrawn::Cap(format!("{pixels} pixels past the {MAX_PICTURE_PIXELS} a picture decodes ({} already)", self.total));
            let made = match next {
                Waiting::Image(p) => {
                    let decoded = if past { Err(cap()) } else { decode_bitmap(&p.image, p.size) };
                    let made = decoded.is_ok();
                    self.bitmaps.insert(Arc::as_ptr(&p.stub) as usize, decoded);
                    made
                }
                Waiting::Shade(s) => {
                    let shading = if past { Err(cap()) } else { s.make() };
                    let made = shading.is_ok();
                    self.shadings.insert(s.key(), shading);
                    made
                }
            };
            if !past {
                self.total += pixels;
                room.pixels = room.pixels.saturating_sub(wanted);
            }
            self.decodes = self.decodes.saturating_add(u64::from(made));
        }
        self.frames += 1;
        if self.frames >= super::MAX_DECODING_FRAMES {
            self.give_up("the frame's time did not suffice to decode it in 8 frames");
        }
    }

    /// Marks the images still waiting as not drawn, for `why`: the picture is whole after this.
    pub(crate) fn give_up(&mut self, why: &str) {
        for waiting in self.pending.drain(..) {
            let not_drawn = NotDrawn::Cap(why.to_owned());
            match waiting {
                Waiting::Image(p) => {
                    self.bitmaps.insert(Arc::as_ptr(&p.stub) as usize, Err(not_drawn));
                }
                Waiting::Shade(s) => {
                    self.shadings.insert(s.key(), Err(not_drawn));
                }
            }
        }
    }

    /// How many bitmaps and shadings this picture has made into pixels so far, over all the frames that worked on it.
    pub(crate) fn decodes(&self) -> u64 {
        self.decodes
    }

    /// Whether every bitmap and shading has been looked at (made, or marked as not drawn for a reason that stays).
    pub(crate) fn is_complete(&self) -> bool {
        self.pending.is_empty()
    }

    /// About how many bytes the picture holds, for the cache: the parse, the pixmaps decoded, and for each image waiting its bytes and the
    /// **most its decoded pixels can take** (4 bytes a pixel of the header's size). A decode replaces the second by something no bigger, so
    /// the cost never rises as the picture is worked on: what the cache reserved when it took the picture covers everything that follows.
    pub(crate) fn cost(&self) -> u64 {
        // Saturating throughout: a weight that wrapped would let the cache take what it cannot hold.
        let bitmaps = self.bitmaps.values().filter_map(|b| b.as_ref().ok()).map(|b| &b.pixmap);
        let shadings = self.shadings.values().filter_map(|s| s.as_ref().ok()).map(|s| &s.pixmap);
        let pixels: u64 = bitmaps
            .chain(shadings)
            .map(|p| u64::from(p.width()).saturating_mul(u64::from(p.height())).saturating_mul(4))
            .fold(0, u64::saturating_add);
        let waiting: u64 = self.pending.iter().map(|w| w.held().saturating_add(w.pixels().saturating_mul(4))).fold(0, u64::saturating_add);
        self.base_cost.saturating_add(pixels).saturating_add(waiting)
    }
}

/// The size of an image in pixels, from the item for raw pixels and from the header of an encoded file, without decoding anything. **A size
/// no picture could decode** (none, or more pixels than `MAX_PICTURE_PIXELS`) is refused here, as not drawn with that reason, so that it
/// never goes into the queue of images to decode or adds to the weight of the picture: a crafted header cannot name a size that overflows a
/// sum.
fn image_size(image: &mf::Image) -> Result<(u32, u32), NotDrawn> {
    let bad = |why: &str| NotDrawn::Undecodable(why.to_owned());
    let (width, height) = match image {
        mf::Image::Rgba { width, height, .. } => (*width, *height),
        mf::Image::Encoded(data) => match sniff(data) {
            Format::Png | Format::Jpeg | Format::Bmp | Format::Gif | Format::Tiff => {
                header_size(data).ok_or_else(|| bad("an image whose header cannot be read"))?
            }
            _ => return Err(bad("bytes of no picture format")),
        },
    };
    if width == 0 || height == 0 {
        return Err(bad("an image of no size"));
    }
    let pixels = u64::from(width).saturating_mul(u64::from(height));
    if pixels > MAX_PICTURE_PIXELS {
        return Err(NotDrawn::Cap(format!("an image of {width} by {height} pixels, past the {MAX_PICTURE_PIXELS} a picture decodes")));
    }
    Ok((width, height))
}

fn decode_bitmap(image: &mf::Image, (width, height): (u32, u32)) -> Result<Bitmap, NotDrawn> {
    let bad = |why: String| NotDrawn::Undecodable(why);
    check_size(width, height).map_err(bad)?;
    let size = (f64::from(width), f64::from(height));
    let decoded = match image {
        mf::Image::Rgba { data, .. } => pixmap_of(width, height, data),
        mf::Image::Encoded(data) => {
            let raw = raster(sniff(data), data, Some((width, height))).map_err(bad)?;
            // The header and the decoder agree on the size, or the source rectangles would count in the wrong pixels.
            let size = (f64::from(raw.width), f64::from(raw.height));
            return match to_pixmap(raw) {
                Decoded::Raster(pixmap) => Ok(Bitmap { pixmap, size }),
                Decoded::Undecodable(why) => Err(NotDrawn::Undecodable(why)),
                _ => Err(NotDrawn::Undecodable("a bitmap that does not decode".to_owned())),
            };
        }
    };
    match decoded {
        Decoded::Raster(pixmap) => Ok(Bitmap { pixmap, size }),
        Decoded::Undecodable(why) => Err(NotDrawn::Undecodable(why)),
        _ => Err(NotDrawn::Undecodable("a bitmap that does not decode".to_owned())),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/picture/metafile/meta_picture/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/picture/metafile/meta_picture/tests.rs"]
mod tests;
