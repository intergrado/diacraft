//! The chunks of a PNG file: each a length, a name, the data, and a check sum of the name and the data.

use flate2::Crc;

use crate::PictureError;

/// The longest data of a chunk, 2^31 - 1 bytes: the most a chunk's length may say.
const MAX_LENGTH: u32 = 0x7FFF_FFFF;

/// Appends a chunk of `data` named `name` to `out`.
///
/// # Errors
///
/// `data` is longer than a chunk may be.
pub(super) fn push(out: &mut Vec<u8>, name: [u8; 4], data: &[u8]) -> Result<(), PictureError> {
    let length = length_field(data.len())?;
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&name);
    out.extend_from_slice(data);
    let mut sum = Crc::new();
    sum.update(&name);
    sum.update(data);
    out.extend_from_slice(&sum.sum().to_be_bytes());
    Ok(())
}

/// The length field of a chunk of `bytes` bytes of data.
fn length_field(bytes: usize) -> Result<u32, PictureError> {
    let length = u32::try_from(bytes).ok().filter(|&length| length <= MAX_LENGTH);
    length.ok_or_else(|| PictureError::Refused("a chunk of a PNG file holds less than 2 GiB".to_owned()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/write/chunk/tests.rs"]
mod tests;
