//! The pieces of a page, its strips or tiles, as the file holds them: the bytes of each and where it lies.

use ::tiff::decoder::ChunkType;
use ::tiff::tags::Tag;

use super::{Reader, SPARE, unread};

/// The pieces of the first page, and what may still be read of the file for them.
pub(super) struct Pieces<'a> {
    bytes: &'a [u8],
    offsets: Vec<u64>,
    counts: Vec<u64>,
    page: (u32, u32),
    /// The size of a whole piece: a tile, or the width of the page by the rows of a strip.
    whole: (u32, u32),
    left: u64,
}

/// One piece: its bytes, and where its pixels lie.
pub(super) struct Piece<'a> {
    pub(super) data: &'a [u8],
    /// The pixel of the page that is the piece's first.
    pub(super) at: (u32, u32),
    /// The size of a whole piece, which the data may hold.
    pub(super) whole: (u32, u32),
    /// The part of a whole piece that lies on the page.
    pub(super) shown: (u32, u32),
}

impl<'a> Pieces<'a> {
    /// The pieces of the page of `page` pixels that `decoder` has read the directory of, over the file's `bytes`.
    pub(super) fn of(decoder: &mut Reader<'_>, bytes: &'a [u8], page: (u32, u32)) -> Result<Self, String> {
        let tiles = decoder.get_chunk_type() == ChunkType::Tile;
        let (offsets, counts) = if tiles { (Tag::TileOffsets, Tag::TileByteCounts) } else { (Tag::StripOffsets, Tag::StripByteCounts) };
        let mut list = |tag| decoder.find_tag_unsigned_vec::<u64>(tag).map_err(unread).map(Option::unwrap_or_default);
        let (offsets, counts) = (list(offsets)?, list(counts)?);
        let (across, down) = decoder.chunk_dimensions();
        let whole = if tiles { (across, down) } else { (page.0, down.min(page.1)) };
        let needed = u64::from(page.0.div_ceil(whole.0.max(1))) * u64::from(page.1.div_ceil(whole.1.max(1)));
        if offsets.len() != counts.len() || (offsets.len() as u64) < needed {
            return Err("a TIFF that ends before its last pixel".to_owned());
        }
        let left = (bytes.len() as u64).saturating_mul(2).saturating_add(SPARE);
        Ok(Self { bytes, offsets, counts, page, whole, left })
    }

    /// How many pieces the page takes.
    pub(super) fn count(&self) -> usize {
        let across = self.page.0.div_ceil(self.whole.0.max(1)) as usize;
        across.saturating_mul(self.page.1.div_ceil(self.whole.1.max(1)) as usize)
    }

    /// Piece `index`, row of pieces by row. Its bytes and `also` more, which are read with them, come out of what may be read.
    pub(super) fn piece(&mut self, index: usize, also: u64) -> Result<Piece<'a>, String> {
        let short = || "a TIFF that ends before its last pixel".to_owned();
        let at = self.offsets.get(index).copied().and_then(|v| usize::try_from(v).ok()).ok_or_else(short)?;
        let length = self.counts.get(index).copied().and_then(|v| usize::try_from(v).ok()).ok_or_else(short)?;
        let data = at.checked_add(length).and_then(|end| self.bytes.get(at..end)).ok_or_else(short)?;
        let read = (length as u64).saturating_add(also);
        self.left = self.left.checked_sub(read).ok_or_else(|| "a TIFF that does not decode: more is read of it than the file holds".to_owned())?;
        let across = self.page.0.div_ceil(self.whole.0.max(1)).max(1);
        let index = u32::try_from(index).map_err(|_| short())?;
        let at = ((index % across).saturating_mul(self.whole.0), (index / across).saturating_mul(self.whole.1));
        let shown = (self.page.0.saturating_sub(at.0).min(self.whole.0), self.page.1.saturating_sub(at.1).min(self.whole.1));
        Ok(Piece { data, at, whole: self.whole, shown })
    }
}
