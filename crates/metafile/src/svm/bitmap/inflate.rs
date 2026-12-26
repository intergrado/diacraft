//! Unpacking the zlib stream of a bitmap into a buffer of the very size its header states, made before the first byte.

use std::io::Read;

use flate2::read::ZlibDecoder;

/// The `len` bytes of the stream `coded`; `None` for a stream that is broken or gives more or fewer. The caller has checked `len`
/// against the picture's budget.
pub(super) fn exactly(coded: &[u8], len: usize) -> Option<Vec<u8>> {
    let mut out = vec![0; len];
    crate::work::unpacked(out.len());
    let mut stream = ZlibDecoder::new(coded);
    stream.read_exact(&mut out).ok()?;
    (stream.read(&mut [0]).ok()? == 0).then_some(out)
}
