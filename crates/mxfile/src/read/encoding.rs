//! The encoding a draw.io file declares, when the reader does not read it.

use diacraft_container::xml::unread_encoding;

use crate::error::{self, DrawioError, ErrorKind, class};
use crate::read::decode;
use crate::read::sniff;

/// Why the file `bytes` is not read, `None` when its encoding is one that is: the words name the encoding and say what helps.
pub(crate) fn refusal(bytes: &[u8]) -> Option<DrawioError> {
    let refused = |words: String| DrawioError::new(ErrorKind::Refused, class::ENCODING_UNSUPPORTED, words);
    if let Some(name) = unread_encoding(bytes, decode::XML) {
        return Some(refused(format!(
            "The file is written in {name}, which DiaCraft reads only when every letter in it is plain ASCII. Save it as UTF-8."
        )));
    }
    let declared = sniff::declared_encoding(bytes).filter(|declared| !sniff::encoding_supported(declared))?;
    Some(refused(format!("The file declares the text encoding \"{}\", which DiaCraft does not read. Save it as UTF-8.", error::shown(&declared, 32))))
}
