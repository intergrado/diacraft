//! The bits of one piece, the first bit of a code the highest of a byte, with zeros past the end.

use std::convert::Infallible;

use ::fax::BitReader;

/// The bytes of a piece and the bit that is read next.
pub(super) struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    /// Whether the first bit of a byte is its lowest (`FillOrder` 2).
    reversed: bool,
}

impl<'a> Bits<'a> {
    pub(super) fn new(data: &'a [u8], reversed: bool) -> Self {
        Self { data, at: 0, reversed }
    }

    /// The next `count` bits, 16 at most, in the low bits.
    pub(super) fn ahead(&self, count: u8) -> u16 {
        let count = u32::from(count.min(16));
        let first = self.at / 8;
        let window = (0..3).fold(0u32, |all, i| all << 8 | u32::from(self.byte(first.saturating_add(i))));
        // At most 7 bits of the first byte are read and 16 bits are asked for: 23 of the 24.
        let shift = 24 - u32::try_from(self.at % 8).unwrap_or_default() - count;
        u16::try_from((window >> shift) & ((1u32 << count) - 1)).unwrap_or_default()
    }

    pub(super) fn skip(&mut self, count: u8) {
        self.at = self.at.saturating_add(usize::from(count));
    }

    /// Passes over the zeros that pad the last row to a byte.
    pub(super) fn skip_to_byte_boundary(&mut self) {
        self.at = self.at.saturating_add(7) / 8 * 8;
    }

    /// Whether no bit of the piece is left.
    pub(super) fn ended(&self) -> bool {
        self.at >= self.data.len().saturating_mul(8)
    }

    /// Whether a code took bits past the end.
    pub(super) fn overrun(&self) -> bool {
        self.at > self.data.len().saturating_mul(8)
    }

    /// Whether fewer bits are left than the longest code has.
    pub(super) fn nearly_ended(&self) -> bool {
        self.at.saturating_add(13) > self.data.len().saturating_mul(8)
    }

    fn byte(&self, index: usize) -> u8 {
        let byte = self.data.get(index).copied().unwrap_or(0);
        if self.reversed { byte.reverse_bits() } else { byte }
    }
}

impl BitReader for Bits<'_> {
    type Error = Infallible;

    fn peek(&self, bits: u8) -> Option<u16> {
        (bits <= 16).then(|| self.ahead(bits))
    }

    fn consume(&mut self, bits: u8) -> Result<(), Infallible> {
        self.skip(bits);
        Ok(())
    }

    fn bits_to_byte_boundary(&self) -> u8 {
        u8::try_from((8 - self.at % 8) % 8).unwrap_or_default()
    }
}
