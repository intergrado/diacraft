//! Write a PresentationML package with one aspect-fitted image per slide.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::fmt;

use diacraft_opc::{PackageWriter, WriteError};

mod xml;

pub const MAX_SLIDES: usize = 250;
pub const MAX_IMAGE_BYTES: usize = 128 * 1024 * 1024;
const SLIDE_W: u64 = 12_192_000;
const SLIDE_H: u64 = 6_858_000;

/// Why a presentation could not be finished; the caller writes nothing until it is complete.
#[derive(Debug)]
pub enum Error {
    Count,
    ImageSize,
    ImageBudget,
    Package(WriteError),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count => write!(out, "a presentation must have the declared number of slides (between 1 and {MAX_SLIDES})"),
            Self::ImageSize => out.write_str("a slide image is empty or has an invalid size"),
            Self::ImageBudget => out.write_str("the presentation's images exceed the 128 MiB package budget"),
            Self::Package(why) => fmt::Display::fmt(why, out),
        }
    }
}

impl std::error::Error for Error {}

impl From<WriteError> for Error {
    fn from(why: WriteError) -> Self {
        Self::Package(why)
    }
}

/// A presentation made one slide at a time; the rendered pixels of the preceding slide need not be kept.
pub struct Deck {
    package: PackageWriter,
    slide_count: usize,
    added: usize,
    image_bytes: usize,
}

impl Deck {
    pub fn new(slide_count: usize) -> Result<Self, Error> {
        if !(1..=MAX_SLIDES).contains(&slide_count) {
            return Err(Error::Count);
        }
        let package = xml::start(slide_count)?;
        Ok(Self { package, slide_count, added: 0, image_bytes: 0 })
    }

    /// Append the next rendered page. The supplied bytes must be the current image's PNG.
    pub fn add(&mut self, title: &str, width: u32, height: u32, png: &[u8]) -> Result<(), Error> {
        if self.added == self.slide_count {
            return Err(Error::Count);
        }
        let bounds = fit(width, height).filter(|_| !png.is_empty()).ok_or(Error::ImageSize)?;
        let next = self.image_bytes.checked_add(png.len()).filter(|size| *size <= MAX_IMAGE_BYTES).ok_or(Error::ImageBudget)?;
        let number = self.added + 1;
        xml::slide(&mut self.package, number, title, bounds, png)?;
        self.added = number;
        self.image_bytes = next;
        Ok(())
    }

    pub fn finish(self) -> Result<Vec<u8>, Error> {
        if self.added != self.slide_count {
            return Err(Error::Count);
        }
        Ok(self.package.finish()?)
    }
}

/// Fit the image within a wide slide in EMU, centering it on both axes.
fn fit(width: u32, height: u32) -> Option<(u64, u64, u64, u64)> {
    let (width, height) = (u64::from(width), u64::from(height));
    if width == 0 || height == 0 {
        return None;
    }
    let (w, h) =
        if width * SLIDE_H >= height * SLIDE_W { (SLIDE_W, (height * SLIDE_W / width).max(1)) } else { ((width * SLIDE_H / height).max(1), SLIDE_H) };
    Some(((SLIDE_W - w) / 2, (SLIDE_H - h) / 2, w, h))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
