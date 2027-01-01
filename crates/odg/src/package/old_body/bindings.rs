//! The namespace declarations in force where a scan of a drawing is.

use std::collections::HashMap;

/// The `xmlns` declarations in force. A file may hold as many of them and as many elements as its limits allow, so that neither a lookup nor the end of an element
/// may go through them all.
#[derive(Default)]
pub(super) struct Bindings<'a> {
    /// For each prefix, whether each declaration of it in force binds the office namespace, the nearest last.
    by_prefix: HashMap<&'a [u8], Vec<bool>>,
    /// The depth and prefix of each declaration in force, in the order made, which is the order of the depths.
    made: Vec<(usize, &'a [u8])>,
}

impl<'a> Bindings<'a> {
    /// Takes back the declarations of the elements at `depth` and deeper, which are closed.
    pub(super) fn close(&mut self, depth: usize) {
        while let Some(&(at, prefix)) = self.made.last()
            && at >= depth
        {
            self.made.pop();
            if let Some(held) = self.by_prefix.get_mut(prefix) {
                held.pop();
            }
        }
    }

    pub(super) fn declare(&mut self, depth: usize, prefix: &'a [u8], office: bool) {
        self.made.push((depth, prefix));
        self.by_prefix.entry(prefix).or_default().push(office);
    }

    /// Whether `prefix` stands for the office namespace here.
    pub(super) fn is_office(&self, prefix: &str) -> bool {
        self.by_prefix.get(prefix.as_bytes()).and_then(|held| held.last()).copied().unwrap_or(false)
    }
}
