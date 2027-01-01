//! The data an item gave.

use objc2::rc::Retained;
use objc2_foundation::{NSData, NSURL};

use crate::filelist::{UrlData, is_reference};

/// The longest a URL that names a file by reference is, in bytes: it holds two numbers. Longer data is no such URL, and is not copied to be looked at.
const MAX_REFERENCE_BYTES: usize = 256;

/// The data an item gave.
pub(super) struct Url(Retained<NSData>);

impl Url {
    /// The URL an item gave, by the file's path when it names the file by reference. A reference to a file that is gone has no path and stays as it is.
    pub(super) fn of(data: Retained<NSData>) -> Url {
        if data.len() > MAX_REFERENCE_BYTES || !is_reference(&data.to_vec()) {
            return Url(data);
        }
        let by_path = NSURL::URLWithDataRepresentation_relativeToURL(&data, None).filePathURL();
        Url(by_path.map_or(data, |url| url.dataRepresentation()))
    }
}

impl UrlData for Url {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn copy(&self) -> Vec<u8> {
        self.0.to_vec()
    }
}
