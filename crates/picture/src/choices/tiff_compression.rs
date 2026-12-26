//! The compressions of a TIFF.

/// How a TIFF's pixels are compressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TiffCompression {
    /// Not compressed.
    None,
    /// CCITT Group 3.
    Group3,
    /// Packbits.
    Packbits,
    /// CCITT Group 4.
    Group4,
    /// LZW.
    Lzw,
    /// Modified Huffman.
    ModifiedHuffman,
}

impl TiffCompression {
    /// Whether the compression is one of the three CCITT ones, which take black and white pixels only.
    pub(crate) fn is_fax(self) -> bool {
        matches!(self, TiffCompression::Group3 | TiffCompression::Group4 | TiffCompression::ModifiedHuffman)
    }
}
