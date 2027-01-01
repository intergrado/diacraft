//! The one file the web build fetches the templates' pictures as (`template-previews`): a header that names each picture's template, offset and length, and then the
//! pictures, one after the other. `cargo xtask site --web` writes it with this same source (`xtask/src/site/previews.rs`), and the window reads it.
//!
//! ```text
//! diacraft-previews 1
//! <template>\t<offset>\t<length>      one line for each picture; the offset is from the first byte after the empty line
//! <empty line>
//! <the pictures' bytes>
//! ```
//!
//! The file comes from the network: every offset and length is checked against what is there.

/// The first line, which says what the file is and which version of it.
const MAGIC: &[u8] = b"diacraft-previews 1\n";

/// The most pictures a file names: a header of more lines is not read to its end.
pub(crate) const MAX_PICTURES: usize = 1024;

/// The file holding `pictures` (template and PNG), in their order.
#[cfg_attr(target_arch = "wasm32", expect(dead_code, reason = "the web build reads the file, and `xtask` makes it"))]
pub(crate) fn pack(pictures: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    let mut offset = 0usize;
    for (template, png) in pictures {
        out.extend_from_slice(format!("{template}\t{offset}\t{}\n", png.len()).as_bytes());
        offset = offset.saturating_add(png.len());
    }
    out.push(b'\n');
    for (_, png) in pictures {
        out.extend_from_slice(png);
    }
    out
}

/// The picture of the template `id` in `file`; `None` when the file is not one of these, does not name it, or names a place that is not in it.
pub(crate) fn find<'a>(file: &'a [u8], id: &str) -> Option<&'a [u8]> {
    let mut rest = file.strip_prefix(MAGIC)?;
    let mut place = None;
    for _ in 0..=MAX_PICTURES {
        let end = rest.iter().position(|b| *b == b'\n')?;
        let line = rest.get(..end)?;
        rest = rest.get(end.checked_add(1)?..)?;
        if line.is_empty() {
            let (offset, length): (usize, usize) = place?;
            return rest.get(offset..offset.checked_add(length)?);
        }
        let mut fields = std::str::from_utf8(line).ok()?.split('\t');
        if fields.next() == Some(id) {
            place = Some((fields.next()?.parse().ok()?, fields.next()?.parse().ok()?));
        }
    }
    None
}
