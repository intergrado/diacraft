//! A box of the median cut: the colours in it, each with how many pixels use it.

/// A box of the median cut: the colours in it, each with how many pixels use it.
pub(super) struct Bin<const N: usize>(pub(super) Vec<([u8; N], u32)>);

impl<const N: usize> Bin<N> {
    pub(super) fn count(&self) -> u64 {
        self.0.iter().map(|(_, n)| u64::from(*n)).sum()
    }

    /// The channel along which the colours spread most, and how far.
    fn widest(&self) -> (usize, u8) {
        (0..N)
            .map(|k| {
                let low = self.0.iter().map(|(c, _)| c[k]).min().unwrap_or(0);
                let high = self.0.iter().map(|(c, _)| c[k]).max().unwrap_or(0);
                (k, high - low)
            })
            .fold((0, 0), |best, this| if this.1 > best.1 { this } else { best })
    }

    /// The colour most pixels of the box use (the lowest of equals).
    pub(super) fn most_used(&self) -> [u8; N] {
        self.0.iter().fold(([0; N], 0), |best, &(c, n)| if n > best.1 || (n == best.1 && c < best.0) { (c, n) } else { best }).0
    }

    /// The box cut in two along its widest channel at the pixel count's middle; a box of one colour comes back as it is, in `Err`.
    pub(super) fn split(mut self) -> Result<(Self, Self), Self> {
        let (k, spread) = self.widest();
        if self.0.len() < 2 || spread == 0 {
            return Err(self);
        }
        self.0.sort_by_key(|(c, _)| (c[k], *c));
        let half = self.count() / 2;
        let mut seen = 0_u64;
        let mut cut = 1;
        for (i, (_, n)) in self.0.iter().enumerate() {
            seen += u64::from(*n);
            if seen >= half {
                cut = (i + 1).clamp(1, self.0.len() - 1);
                break;
            }
        }
        let high = self.0.split_off(cut);
        Ok((self, Self(high)))
    }
}
