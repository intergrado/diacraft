//! The bytes that a recipe is made of.

/// The bytes still to be used. Once none is left there is no answer, so that nothing that asks goes on for ever.
pub(super) struct Bytes<'d> {
    left: std::slice::Iter<'d, u8>,
}

impl<'d> Bytes<'d> {
    pub(super) fn new(data: &'d [u8]) -> Bytes<'d> {
        Bytes { left: data.iter() }
    }

    pub(super) fn byte(&mut self) -> Option<u8> {
        self.left.next().copied()
    }

    /// A number below `count`, which is at most 65,536. `None` for no number at all, and once the bytes are used up.
    pub(super) fn below(&mut self, count: usize) -> Option<usize> {
        let high = if count > 256 { self.byte()? } else { 0 };
        usize::from(u16::from_be_bytes([high, self.byte()?])).checked_rem(count)
    }

    pub(super) fn flag(&mut self) -> Option<bool> {
        Some(self.byte()? % 2 == 1)
    }

    pub(super) fn one_of<T: Copy>(&mut self, list: &[T]) -> Option<T> {
        let at = self.below(list.len())?;
        list.get(at).copied()
    }
}
