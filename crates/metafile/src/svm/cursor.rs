//! A forward reader over the bytes of a StarView metafile: every read says whether the bytes were there.

use super::bounds;

/// The bytes still to be read. A read that does not fit gives `None` and takes nothing.
#[derive(Clone, Copy)]
pub(super) struct Cursor<'a> {
    rest: &'a [u8],
}

impl<'a> Cursor<'a> {
    pub fn new(bytes: &'a [u8]) -> Cursor<'a> {
        Cursor { rest: bytes }
    }

    pub fn left(&self) -> usize {
        self.rest.len()
    }

    /// The bytes still to be read, without taking them.
    pub fn rest(&self) -> &'a [u8] {
        self.rest
    }

    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.rest.split_at_checked(n)?;
        self.rest = tail;
        Some(head)
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.array::<1>().map(|[b]| b)
    }

    /// A byte that is 0 or not.
    pub fn flag(&mut self) -> Option<bool> {
        self.u8().map(|b| b != 0)
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    pub fn i16(&mut self) -> Option<i16> {
        self.array().map(i16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub fn i32(&mut self) -> Option<i32> {
        self.array().map(i32::from_le_bytes)
    }

    pub fn f64(&mut self) -> Option<f64> {
        self.array().map(f64::from_le_bytes)
    }

    /// A point: x, then y.
    pub fn point(&mut self) -> Option<[f64; 2]> {
        Some([f64::from(self.i32()?), f64::from(self.i32()?)])
    }

    /// A rectangle: left, top, right, bottom.
    pub fn rect(&mut self) -> Option<[f64; 4]> {
        let [left, top] = self.point()?;
        let [right, bottom] = self.point()?;
        Some([left, top, right, bottom])
    }

    /// A block: its version, 0 read as 1, and the bytes it holds. Nothing is taken when the block goes past the bytes.
    pub fn block(&mut self) -> Option<(u16, Cursor<'a>)> {
        let mut probe = *self;
        let version = probe.u16()?;
        let len = usize::try_from(probe.u32()?).ok()?;
        let body = probe.take(len)?;
        *self = probe;
        Some((version.max(1), Cursor::new(body)))
    }

    /// The count `n` of things of `each` bytes: `None` when the bytes left cannot hold them.
    pub fn counted(&self, n: usize, each: usize) -> Option<usize> {
        bounds::holds(n, each, self.left()).then_some(n)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/metafile/src/svm/cursor/kani_proofs.rs"]
mod kani_proofs;
