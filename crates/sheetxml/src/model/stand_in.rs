//! The stand-in of a picture as a file says it: which one a file writes, and what its bytes are.

use std::sync::Arc;

use diacraft_doc::Media;
use diacraft_doc::standin::StandIns;

/// The first bytes of a PNG.
const PNG_SIGNATURE: [u8; 4] = [0x89, b'P', b'N', b'G'];

/// Whether `bytes` begin as a PNG does, which a stand-in is.
pub(super) fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(&PNG_SIGNATURE)
}

/// The PNG that a file writes beside `picture`: the stand-in that a file held. One that was drawn from the picture is a cache, which is drawn again.
#[must_use]
pub fn written_stand_in<'s>(stand_ins: &'s StandIns, picture: &Arc<Media>) -> Option<&'s Arc<Media>> {
    stand_ins.png(picture).filter(|png| stand_ins.from_file(picture) && is_png(&png.bytes))
}
