//! The first lines of the stencil index as shipped: the browser's program comes with them alone, and every other with the whole index.

/// The pack of the first lines, for a program that came with them alone.
pub(crate) fn pack() -> Option<&'static [u8]> {
    #[cfg(target_arch = "wasm32")]
    {
        Some(include_bytes!(concat!(env!("OUT_DIR"), "/stencil-index-first.bin")))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}
