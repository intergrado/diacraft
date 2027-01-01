//! Compressing into a gzip stream (RFC 1952), beside the inflate. **The same bytes give the same stream on every machine**: the best compression, no file name, no time and the system byte that
//! says unknown, so that nothing of the machine that made a file is in it.

use std::io::{self, Write};

use flate2::{Compression, GzBuilder};

/// The system byte of RFC 1952 that says the system is unknown.
const UNKNOWN_SYSTEM: u8 = 255;

/// The bytes made, grown by `try_reserve`: memory that runs out is an error and never an abort.
#[derive(Default)]
struct Held(Vec<u8>);

impl Write for Held {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.try_reserve(buf.len()).map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;
        self.0.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// `bytes` as one gzip stream.
///
/// # Errors
/// Memory that ran out.
pub fn gzip(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = GzBuilder::new().mtime(0).operating_system(UNKNOWN_SYSTEM).write(Held::default(), Compression::best());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?.0)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/zip/deflate/tests.rs"]
mod tests;
