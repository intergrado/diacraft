//! A picture as entries of a palette: the colours, the see-through entry and one entry for each pixel.
//!
//! Adapted from VectorCraft's `quantize.rs`; `docs/provenance.md` says where it stands, what was kept and what changed.

mod dither;
mod fixed;
mod median_cut;
mod nearest;

use std::cmp::Reverse;
use std::collections::HashMap;

use self::dither::Method;
use self::nearest::Nearest;
use crate::{ColorFormat, Pixels, Reduction};

/// The opacity from which a pixel is not see-through.
const SOLID: u8 = 128;

/// A picture as entries of a palette, one entry for each pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Indexed {
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The colours, at most 256.
    pub palette: Vec<[u8; 3]>,
    /// The entry that is see-through, if any.
    pub transparent: Option<u8>,
    /// One index into `palette` for each pixel, row by row from the top.
    pub indices: Vec<u8>,
}

/// The pixels being reduced.
struct Source<'a> {
    pixels: &'a Pixels,
    quads: &'a [[u8; 4]],
    width: usize,
    /// The alpha under which a pixel is see-through: 0 when none is.
    solid_from: u8,
}

impl<'a> Source<'a> {
    fn of(pixels: &'a Pixels, solid_from: u8) -> Self {
        let width = usize::try_from(pixels.width).unwrap_or(usize::MAX);
        Self { pixels, quads: pixels.rgba().as_chunks::<4>().0, width, solid_from }
    }

    /// Whether a pixel shows its own colour, as one that is not see-through.
    fn is_solid(&self, [.., alpha]: [u8; 4]) -> bool {
        alpha >= self.solid_from
    }

    fn reduce(&self, format: ColorFormat, reduction: Reduction) -> Indexed {
        match format {
            ColorFormat::Bilevel => self.by_lightness(fixed::black_and_white(), 255, reduction),
            ColorFormat::Gray16 => self.by_lightness(fixed::grays(16), 17, reduction),
            ColorFormat::Gray256 => self.by_lightness(fixed::grays(256), 1, reduction),
            ColorFormat::Color16 => self.by_color(&fixed::WINDOWS, 128, reduction),
            ColorFormat::Color256 | ColorFormat::High16 | ColorFormat::True24 => self.by_color(&fixed::web_and_grays(), 51, reduction),
        }
    }

    fn solid(&self) -> impl Iterator<Item = [u8; 3]> + use<'a> {
        let solid_from = self.solid_from;
        self.quads.iter().filter(move |&&[.., alpha]| alpha >= solid_from).map(|&quad| colour(quad))
    }

    /// The first see-through pixel.
    fn see_through(&self) -> Option<[u8; 4]> {
        self.quads.iter().find(|&&quad| !self.is_solid(quad)).copied()
    }

    fn done(&self, palette: Vec<[u8; 3]>, transparent: Option<u8>, indices: Vec<u8>) -> Indexed {
        Indexed { width: self.pixels.width, height: self.pixels.height, palette, transparent, indices }
    }

    /// Black and white or greys: every entry stays, and a pixel is shown by its lightness. `step` is the levels between entries.
    fn by_lightness(&self, list: Vec<[u8; 3]>, step: u16, reduction: Reduction) -> Indexed {
        let method = method_of(reduction, step);
        let mut indices = dither::entries(self.quads, self.width, &list, method, |quad| self.is_solid(quad).then(|| grey(quad)));
        let transparent = self.see_through().map(|quad| Nearest::new(&list).index_of(grey(quad)));
        if let Some(entry) = transparent {
            for (index, &quad) in indices.iter_mut().zip(self.quads) {
                if !self.is_solid(quad) {
                    *index = entry;
                }
            }
        }
        self.done(list, transparent, indices)
    }

    /// A palette of at most as many colours as `fixed` holds, one of them kept for the see-through pixels if there are any.
    fn by_color(&self, fixed: &[[u8; 3]], step: u16, reduction: Reduction) -> Indexed {
        let see_through = self.see_through().map(colour);
        let free = fixed.len() - usize::from(see_through.is_some());
        let (mut list, method) = match own_colours(self.solid(), free) {
            Some(own) => (own, Method::Nearest),
            None if reduction == Reduction::Adaptive => (median_cut::median_cut(self.solid(), free), Method::Nearest),
            None => (fixed.to_vec(), method_of(reduction, step)),
        };
        let map = |list: &[[u8; 3]]| dither::entries(self.quads, self.width, list, method, |quad| self.is_solid(quad).then(|| colour(quad)));
        let mut indices = map(&list);
        let mut uses = self.uses_of(&indices);
        // The fixed list holds one colour more than is free when an entry is kept for the see-through pixels.
        if uses.iter().filter(|&&count| count > 0).count() > free {
            let least = uses.iter().enumerate().filter(|&(_, &count)| count > 0).min_by_key(|&(at, &count)| (count, at));
            if let Some((at, _)) = least.filter(|&(at, _)| at < list.len()) {
                list.remove(at);
                // One entry to each pixel at a time.
                drop(indices);
                indices = map(&list);
                uses = self.uses_of(&indices);
            }
        }
        let (palette, places) = used_entries(see_through, &list, &uses);
        for (index, &quad) in indices.iter_mut().zip(self.quads) {
            *index = if self.is_solid(quad) { places.get(usize::from(*index)).copied().unwrap_or(0) } else { 0 };
        }
        self.done(palette, see_through.map(|_| 0), indices)
    }

    /// How many pixels that are not see-through are on each entry.
    fn uses_of(&self, indices: &[u8]) -> [u64; 256] {
        let mut uses = [0; 256];
        for (&index, _) in indices.iter().zip(self.quads).filter(|&(_, &quad)| self.is_solid(quad)) {
            if let Some(count) = uses.get_mut(usize::from(index)) {
                *count += 1;
            }
        }
        uses
    }
}

/// The palette and the indices of `pixels` in `format`, with its colours made fewer by `reduction`.
///
/// * Bi-level holds the two entries black and white, in that order. 16 and 256 grays hold every level, evenly spaced, so an index is
///   the level's number. These keep every entry, whether used or not.
/// * 16 and 256 color hold the entries in use. A picture with no more colours than the format holds keeps its own, in every
///   reduction. Else no reduction takes the nearest colour of a fixed list, Adaptive one of a list made from the picture, Diffusion
///   and Halftone dither on the fixed list.
/// * A pixel under half opacity is see-through. In 16 and 256 color it takes entry 0, kept for it. In bi-level and the grays the
///   entry nearest the first such pixel's colour is see-through, `transparent` names it and every such pixel takes it: every pixel on
///   that entry is see-through.
/// * Bi-level takes black or white alone as its see-through colour: where the first such pixel holds any other, no pixel is
///   see-through and each shows its own colour.
/// * A format of more than 8 bits has no palette (a writer writes its pixels as they are); asked anyway, it answers as 256 color does.
pub fn reduce(pixels: &Pixels, format: ColorFormat, reduction: Reduction) -> Indexed {
    let source = Source::of(pixels, SOLID);
    match source.see_through() {
        Some(quad) if !format.shows_see_through(colour(quad)) => reduce_opaque(pixels, format, reduction),
        _ => source.reduce(format, reduction),
    }
}

/// [`reduce`] for a file type without see-through pixels: each pixel shows the colour it holds, whatever its alpha.
pub(crate) fn reduce_opaque(pixels: &Pixels, format: ColorFormat, reduction: Reduction) -> Indexed {
    Source::of(pixels, 0).reduce(format, reduction)
}

/// The palette of the see-through colour, if any, and the entries of `list` that are used; with each entry's place in it.
fn used_entries(see_through: Option<[u8; 3]>, list: &[[u8; 3]], uses: &[u64; 256]) -> (Vec<[u8; 3]>, [u8; 256]) {
    let mut palette: Vec<[u8; 3]> = see_through.into_iter().collect();
    let mut places = [0; 256];
    for ((&entry, &count), place) in list.iter().zip(uses).zip(&mut places) {
        if count > 0 {
            *place = u8::try_from(palette.len()).unwrap_or(u8::MAX);
            palette.push(entry);
        }
    }
    (palette, places)
}

/// The colours themselves, the most used first, if there are no more than `free`.
fn own_colours(colours: impl Iterator<Item = [u8; 3]>, free: usize) -> Option<Vec<[u8; 3]>> {
    let mut counts: HashMap<[u8; 3], u64> = HashMap::new();
    for colour in colours {
        *counts.entry(colour).or_insert(0) += 1;
        if counts.len() > free {
            return None;
        }
    }
    let mut own: Vec<([u8; 3], u64)> = counts.into_iter().collect();
    own.sort_unstable_by_key(|&(colour, count)| (Reverse(count), colour));
    Some(own.into_iter().map(|(colour, _)| colour).collect())
}

/// How a pixel is shown on a list whose entries are about `step` levels apart.
fn method_of(reduction: Reduction, step: u16) -> Method {
    match reduction {
        Reduction::None | Reduction::Adaptive => Method::Nearest,
        Reduction::Diffusion => Method::Diffusion,
        Reduction::Halftone => Method::Ordered { step },
    }
}

fn colour([r, g, b, _]: [u8; 4]) -> [u8; 3] {
    [r, g, b]
}

/// The pixel's grey, as a colour.
fn grey(quad: [u8; 4]) -> [u8; 3] {
    [Pixels::lightness(quad); 3]
}
