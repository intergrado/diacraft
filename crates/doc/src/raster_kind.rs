//! What the first bytes of a raster picture say: its kind and the size in pixels its header states. A PNG and a JPEG have readers
//! of their own that check more.

/// A raster picture whose header is read here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterKind {
    Gif,
    Bmp,
    Webp,
}

impl RasterKind {
    /// Whether the first bytes are this kind's.
    pub fn is(self, bytes: &[u8]) -> bool {
        match self {
            RasterKind::Gif => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
            RasterKind::Bmp => bytes.starts_with(b"BM"),
            RasterKind::Webp => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
        }
    }

    /// The width and height the header states, when it states them and neither is 0. Ask [`RasterKind::is`] first: the bytes
    /// are not checked here to be of the kind.
    pub fn size(self, bytes: &[u8]) -> Option<(u32, u32)> {
        let (width, height) = match self {
            RasterKind::Gif => (little_endian(bytes, 6, 2)?, little_endian(bytes, 8, 2)?),
            RasterKind::Bmp => bmp_size(bytes)?,
            RasterKind::Webp => webp_size(bytes)?,
        };
        (width > 0 && height > 0).then_some((width, height))
    }
}

/// The number the `count` bytes from `at` hold, the lowest first.
fn little_endian(bytes: &[u8], at: usize, count: usize) -> Option<u32> {
    bytes.get(at..at.checked_add(count)?).map(|s| s.iter().rev().fold(0u32, |sum, byte| sum << 8 | u32::from(*byte)))
}

fn bmp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if little_endian(bytes, 14, 4)? == 12 {
        return Some((little_endian(bytes, 18, 2)?, little_endian(bytes, 20, 2)?));
    }
    // A height below 0 is a picture stored from the top.
    let signed = |at: usize| little_endian(bytes, at, 4).map(|n| i32::from_le_bytes(n.to_le_bytes()).unsigned_abs());
    Some((signed(18)?, signed(22)?))
}

fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    match bytes.get(12..16)? {
        b"VP8X" => Some((little_endian(bytes, 24, 3)? + 1, little_endian(bytes, 27, 3)? + 1)),
        b"VP8L" if bytes.get(20) == Some(&0x2F) => {
            let bits = little_endian(bytes, 21, 4)?;
            Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
        }
        b"VP8 " if bytes.get(23..26) == Some(&[0x9D, 0x01, 0x2A]) => {
            Some((little_endian(bytes, 26, 2)? & 0x3FFF, little_endian(bytes, 28, 2)? & 0x3FFF))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/raster_kind/tests.rs"]
mod tests;
