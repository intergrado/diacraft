//! The file URLs of the items of a pasteboard, gathered one a line within one budget of items, bytes and time: a copy of several files in the
//! macOS file manager puts each on an item of its own, and a read of a type gives the first item's alone. The enumeration is here, apart from the system's
//! calls, so that it is tested with items of a test's own.

use web_time::Instant;

use crate::ClipboardError;

/// The most items asked for their file URL, whether or not they have one.
pub const MAX_FILE_URLS: usize = 1_024;

/// The URL an item gave.
pub trait UrlData {
    /// How many bytes it says it is.
    fn len(&self) -> usize;
    /// A copy of them.
    fn copy(&self) -> Vec<u8>;
    /// Whether it says it is empty.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Whether `url` names a file by reference (`file:///.file/id=...`) and not by its path. The macOS file manager may give such a URL. It names the file only until the computer starts
/// again or the volume is mounted again, and no other program reads it as a path.
pub fn is_reference(url: &[u8]) -> bool {
    const HEAD: &[u8] = b"file:///.file/id=";
    url.get(..HEAD.len()).is_some_and(|head| head.eq_ignore_ascii_case(HEAD))
}

/// Why a list of more items than are asked is refused.
fn too_many() -> ClipboardError {
    ClipboardError::Failed(format!("the list holds more than {MAX_FILE_URLS} items"))
}

/// The URL of each of `items` in turn, one a line: `count` is how many the collection says it holds, and `ask` gets an item's URL (`None`: it has none).
///
/// `ask` may block (the system may run another program's data provider for it, on this thread, which cannot be interrupted), so `now` is compared with
/// `deadline` before each item is asked and again after it answers, whatever it answered. At most [`MAX_FILE_URLS`] items are asked; the URLs and the line
/// breaks between them are at most `cap` bytes, and nothing past that is copied. Each item gives at most one URL: a value holding a line break or a NUL is
/// refused (the characters written `%0A` and the like stay as they are). `None` when no item gave a URL.
pub fn gather<I: IntoIterator, D: UrlData>(
    count: usize,
    items: I,
    mut ask: impl FnMut(I::Item) -> Option<D>,
    cap: usize,
    deadline: Instant,
    mut now: impl FnMut() -> Instant,
) -> Result<Option<Vec<u8>>, ClipboardError> {
    if count > MAX_FILE_URLS {
        return Err(too_many());
    }
    let too_large = || ClipboardError::TooLarge { limit: cap };
    let mut out: Vec<u8> = Vec::new();
    for (at, item) in items.into_iter().enumerate() {
        if at >= MAX_FILE_URLS {
            return Err(too_many());
        }
        if now() >= deadline {
            return Err(ClipboardError::Timeout);
        }
        let data = ask(item);
        if now() >= deadline {
            return Err(ClipboardError::Timeout);
        }
        let Some(data) = data.filter(|data| !data.is_empty()) else { continue };
        let line = usize::from(!out.is_empty());
        let fits = |held: usize, len: usize| held.checked_add(line).and_then(|n| n.checked_add(len)).is_some_and(|n| n <= cap);
        if !fits(out.len(), data.len()) {
            return Err(too_large());
        }
        let url = data.copy();
        if !fits(out.len(), url.len()) {
            return Err(too_large());
        }
        if url.iter().any(|b| matches!(b, b'\r' | b'\n' | 0)) {
            return Err(ClipboardError::Failed("a file URL holds a line break or a NUL".to_owned()));
        }
        if line == 1 {
            out.push(b'\n');
        }
        out.extend_from_slice(&url);
    }
    Ok((!out.is_empty()).then_some(out))
}
