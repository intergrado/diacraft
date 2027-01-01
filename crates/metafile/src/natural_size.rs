//! The size a metafile states of itself in its header, without reading its records.

use crate::bytes::Bytes;
use crate::{Format, emf, sniff, svm, wmf};

/// The width and height in inches that the header of the metafile `bytes` states: an EMF's frame, a placeable WMF's bounding box, a StarView metafile's size by its map
/// mode. `None` where the bytes are no metafile, the header does not read, or it states no size.
pub fn natural_size_inches(bytes: &[u8]) -> Option<[f64; 2]> {
    let size = match sniff(bytes)? {
        Format::Emf => {
            // The frame is in hundredths of a millimeter.
            let [left, top, right, bottom] = emf::read_header(Bytes(bytes)).ok()?.frame;
            [(right - left) / 2540.0, (bottom - top) / 2540.0]
        }
        Format::Wmf => wmf::placeable_size(Bytes(bytes))?,
        Format::Svm => svm::size_inches(bytes)?,
    };
    size.iter().all(|s| s.is_finite() && *s > 0.0).then_some(size)
}
