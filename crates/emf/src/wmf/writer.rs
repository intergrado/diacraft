//! The records of a WMF as they are written, with its object table and its clip, and the two headers put before them at the end
//! (MS-WMF §2.3).
//!
//! Adapted from `write/wmf.rs` of the metafile crate of craft-libs (MIT OR Apache-2.0; see `NOTICE` and `docs/provenance.md`): the record layout,
//! the object table and the placeable header's checksum.

use diacraft_render::export::ExportError;

const PLACEABLE_KEY: u32 = 0x9AC6_CDD7;

// Record functions (MS-WMF §2.1.1.1).
const EOF: u16 = 0x0000;
const SAVEDC: u16 = 0x001E;
const SETBKMODE: u16 = 0x0102;
const SETMAPMODE: u16 = 0x0103;
const SETPOLYFILLMODE: u16 = 0x0106;
const RESTOREDC: u16 = 0x0127;
const SELECTOBJECT: u16 = 0x012D;
const DELETEOBJECT: u16 = 0x01F0;
const SETWINDOWORG: u16 = 0x020B;
const SETWINDOWEXT: u16 = 0x020C;
const CREATEPENINDIRECT: u16 = 0x02FA;
const CREATEBRUSHINDIRECT: u16 = 0x02FC;
const POLYGON: u16 = 0x0324;
const POLYLINE: u16 = 0x0325;
const INTERSECTCLIPRECT: u16 = 0x0416;
const POLYPOLYGON: u16 = 0x0538;
const DIBSTRETCHBLT: u16 = 0x0B41;

const SRCCOPY: u32 = 0x00CC_0020;
/// The slots of the pen and the brush that draw nothing, made first and never deleted.
const NULL_PEN: u16 = 0;
const NULL_BRUSH: u16 = 1;
/// The most objects the table holds: the header counts them in 16 bits.
const MAX_OBJECTS: usize = 65_535;
/// The most points of a `META_POLYGON` or `META_POLYLINE`, whose count is a signed 16-bit word.
const MAX_LINE_POINTS: usize = 32_767;
/// The most points of one figure of a `META_POLYPOLYGON`, whose counts are 16-bit words.
const MAX_RING_POINTS: usize = 65_535;
/// The bytes of the placeable record and the header, and of the end record.
const HEADERS: usize = 22 + 18;
const END: usize = 6;

/// The records of a WMF as they are written.
pub(super) struct Writer {
    records: Vec<u8>,
    /// The size in words of the largest record.
    largest: u32,
    max_bytes: usize,
    window: [i16; 2],
    /// Which slots of the object table hold an object.
    slots: Vec<bool>,
    /// Our brush and pen, with their slots.
    brush: Option<(u16, u32)>,
    pen: Option<(u16, Pen)>,
    selected_pen: u16,
    selected_brush: u16,
    /// The polygon fill mode in force, 0 before one is set.
    fill_mode: u16,
    /// The clip in force, and the fill mode that restoring the clip brings back.
    clip: Option<([i16; 4], u16)>,
}

/// A pen as a WMF makes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pen {
    /// The style, cap and join (MS-WMF §2.1.1.23).
    pub(super) style: u16,
    pub(super) width: i16,
    pub(super) color: u32,
}

impl Writer {
    /// A writer of a picture whose window is `window` units from (0, 0), of at most `max_bytes` bytes.
    pub(super) fn new(window: [i16; 2], max_bytes: usize) -> Result<Writer, ExportError> {
        let mut w = Writer {
            records: Vec::new(),
            largest: 0,
            max_bytes,
            window,
            slots: Vec::new(),
            brush: None,
            pen: None,
            selected_pen: NULL_PEN,
            selected_brush: NULL_BRUSH,
            fill_mode: 0,
            clip: None,
        };
        // MM_ANISOTROPIC, a window the size of the picture, a transparent background.
        w.words(SETMAPMODE, &[8])?;
        w.words(SETWINDOWORG, &[0, 0])?;
        w.words(SETWINDOWEXT, &[word(window[1]), word(window[0])])?;
        w.words(SETBKMODE, &[1])?;
        // PS_NULL and BS_NULL.
        w.alloc()?;
        w.words(CREATEPENINDIRECT, &[5, 0, 0, 0, 0])?;
        w.alloc()?;
        w.words(CREATEBRUSHINDIRECT, &[1, 0, 0, 0])?;
        w.words(SELECTOBJECT, &[NULL_PEN])?;
        w.words(SELECTOBJECT, &[NULL_BRUSH])?;
        Ok(w)
    }

    /// One record: its size in words, its function and the parameters `body` writes, `len` bytes of them.
    fn record(&mut self, function: u16, len: usize, body: impl FnOnce(&mut Vec<u8>)) -> Result<(), ExportError> {
        let after = self.records.len().saturating_add(len).saturating_add(6);
        // The end record follows the last record whatever it is.
        let end = if function == EOF { 0 } else { END };
        if after.saturating_add(HEADERS + end) > self.max_bytes {
            return Err(ExportError::TooLarge(format!("the WMF picture would pass {} bytes", self.max_bytes)));
        }
        let start = self.records.len();
        self.records.extend_from_slice(&[0; 4]);
        self.records.extend_from_slice(&function.to_le_bytes());
        body(&mut self.records);
        if !(self.records.len() - start).is_multiple_of(2) {
            self.records.push(0);
        }
        let words = u32::try_from((self.records.len() - start) / 2).unwrap_or(u32::MAX);
        if let Some(size) = self.records.get_mut(start..start + 4) {
            size.copy_from_slice(&words.to_le_bytes());
        }
        self.largest = self.largest.max(words);
        Ok(())
    }

    /// A record whose parameters are these words.
    fn words(&mut self, function: u16, params: &[u16]) -> Result<(), ExportError> {
        self.record(function, params.len() * 2, |out| out.extend(params.iter().flat_map(|p| p.to_le_bytes())))
    }

    /// The lowest free slot of the object table, taken.
    fn alloc(&mut self) -> Result<u16, ExportError> {
        let at = self.slots.iter().position(|used| !used).unwrap_or(self.slots.len());
        match self.slots.get_mut(at) {
            Some(used) => *used = true,
            None if at < MAX_OBJECTS => self.slots.push(true),
            None => return Err(ExportError::TooLarge("the WMF picture would hold more than 65,535 objects".to_owned())),
        }
        u16::try_from(at).map_err(|_| ExportError::Bug("an object's slot past 16 bits".to_owned()))
    }

    fn select_pen(&mut self, slot: u16) -> Result<(), ExportError> {
        if self.selected_pen != slot {
            self.words(SELECTOBJECT, &[slot])?;
            self.selected_pen = slot;
        }
        Ok(())
    }

    fn select_brush(&mut self, slot: u16) -> Result<(), ExportError> {
        if self.selected_brush != slot {
            self.words(SELECTOBJECT, &[slot])?;
            self.selected_brush = slot;
        }
        Ok(())
    }

    fn delete(&mut self, slot: u16) -> Result<(), ExportError> {
        self.words(DELETEOBJECT, &[slot])?;
        if let Some(used) = self.slots.get_mut(usize::from(slot)) {
            *used = false;
        }
        Ok(())
    }

    /// A solid brush of `color` selected, made in place of the one before it when the colour changes.
    fn use_brush(&mut self, color: u32) -> Result<(), ExportError> {
        let slot = match self.brush {
            Some((slot, held)) if held == color => slot,
            old => {
                if let Some((slot, _)) = old {
                    self.select_brush(NULL_BRUSH)?;
                    self.delete(slot)?;
                }
                let slot = self.alloc()?;
                let [low, high] = halves(color);
                self.words(CREATEBRUSHINDIRECT, &[0, low, high, 0])?;
                self.brush = Some((slot, color));
                slot
            }
        };
        self.select_brush(slot)
    }

    /// `pen` selected, made in place of the one before it when it changes.
    fn use_pen(&mut self, pen: Pen) -> Result<(), ExportError> {
        let slot = match self.pen {
            Some((slot, held)) if held == pen => slot,
            old => {
                if let Some((slot, _)) = old {
                    self.select_pen(NULL_PEN)?;
                    self.delete(slot)?;
                }
                let slot = self.alloc()?;
                let [low, high] = halves(pen.color);
                self.words(CREATEPENINDIRECT, &[pen.style, word(pen.width), 0, low, high])?;
                self.pen = Some((slot, pen));
                slot
            }
        };
        self.select_pen(slot)
    }

    /// Fills the figures together with `color`, by the even-odd rule or the non-zero rule. A figure of fewer than three points fills nothing.
    pub(super) fn fill(&mut self, rings: &[Vec<[i16; 2]>], even_odd: bool, color: u32) -> Result<(), ExportError> {
        // A figure of more points than a record counts keeps every second point, or third, and its last.
        let rings: Vec<Vec<[i16; 2]>> = rings.iter().filter(|r| r.len() > 2).map(|r| thinned(r, MAX_RING_POINTS)).collect();
        if rings.is_empty() {
            return Ok(());
        }
        // ALTERNATE or WINDING.
        let mode = if even_odd { 1 } else { 2 };
        if self.fill_mode != mode {
            self.words(SETPOLYFILLMODE, &[mode])?;
            self.fill_mode = mode;
        }
        self.use_brush(color)?;
        self.select_pen(NULL_PEN)?;
        for chunk in rings.chunks(usize::from(u16::MAX)) {
            let points: usize = chunk.iter().map(Vec::len).sum();
            self.record(POLYPOLYGON, 2 + 2 * chunk.len() + 4 * points, |out| {
                out.extend_from_slice(&count(chunk.len()));
                out.extend(chunk.iter().flat_map(|r| count(r.len())));
                put_points(out, chunk.iter().flatten());
            })?;
        }
        Ok(())
    }

    /// Strokes each line with `pen`: a closed one as a polygon under the null brush, so that it joins where it starts.
    pub(super) fn stroke(&mut self, lines: &[(Vec<[i16; 2]>, bool)], pen: Pen) -> Result<(), ExportError> {
        for (points, closed) in lines.iter().filter(|(points, _)| points.len() > 1) {
            self.use_pen(pen)?;
            self.select_brush(NULL_BRUSH)?;
            if *closed && points.len() <= MAX_LINE_POINTS {
                self.line_record(POLYGON, points)?;
                continue;
            }
            let mut open = points.clone();
            open.extend(closed.then(|| points.first().copied()).flatten());
            let mut at = 0;
            // Each piece starts on the last point of the one before it.
            while at + 1 < open.len() {
                let end = open.len().min(at + MAX_LINE_POINTS);
                self.line_record(POLYLINE, open.get(at..end).unwrap_or_default())?;
                at = end - 1;
            }
        }
        Ok(())
    }

    /// A `META_POLYGON` or a `META_POLYLINE` of at most [`MAX_LINE_POINTS`] points.
    fn line_record(&mut self, function: u16, points: &[[i16; 2]]) -> Result<(), ExportError> {
        self.record(function, 2 + 4 * points.len(), |out| {
            out.extend_from_slice(&count(points.len()));
            put_points(out, points.iter());
        })
    }

    /// Cuts what follows to the rectangle `[left, top, right, bottom]`, or to nothing but the window. Objects selected before a
    /// `META_SAVEDC` come back with its `META_RESTOREDC`, so the null ones are selected first and a deleted object never comes back.
    pub(super) fn clip_to(&mut self, rect: Option<[i16; 4]>) -> Result<(), ExportError> {
        if self.clip.map(|(held, _)| held) == rect {
            return Ok(());
        }
        if let Some((_, mode)) = self.clip.take() {
            self.words(RESTOREDC, &[word(-1)])?;
            (self.selected_pen, self.selected_brush, self.fill_mode) = (NULL_PEN, NULL_BRUSH, mode);
        }
        if let Some([left, top, right, bottom]) = rect {
            self.select_pen(NULL_PEN)?;
            self.select_brush(NULL_BRUSH)?;
            self.words(SAVEDC, &[])?;
            self.clip = Some(([left, top, right, bottom], self.fill_mode));
            self.words(INTERSECTCLIPRECT, &[word(bottom), word(right), word(top), word(left)])?;
        }
        Ok(())
    }

    /// Stretches the 24-bit `dib` of `size` pixels onto `dest`, `[x, y, width, height]`.
    pub(super) fn bitmap(&mut self, dest: [i16; 4], size: [i16; 2], dib: &[u8]) -> Result<(), ExportError> {
        let [x, y, width, height] = dest;
        self.record(DIBSTRETCHBLT, 4 + 16 + dib.len(), |out| {
            out.extend_from_slice(&SRCCOPY.to_le_bytes());
            // The source's height, width, y and x, then the destination's.
            for v in [size[1], size[0], 0, 0, height, width, y, x] {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(dib);
        })
    }

    /// The file: the placeable record (the window's size at `inch` units to the inch, with its checksum), the header, the records and the end.
    pub(super) fn finish(mut self, inch: u16) -> Result<Vec<u8>, ExportError> {
        self.clip_to(None)?;
        if let Some((slot, _)) = self.brush.take() {
            self.select_brush(NULL_BRUSH)?;
            self.delete(slot)?;
        }
        if let Some((slot, _)) = self.pen.take() {
            self.select_pen(NULL_PEN)?;
            self.delete(slot)?;
        }
        self.words(EOF, &[])?;

        let mut out = Vec::with_capacity(HEADERS + self.records.len());
        out.extend_from_slice(&PLACEABLE_KEY.to_le_bytes());
        // The handle, the box, the units to the inch and a reserved word.
        for v in [0, 0, 0, word(self.window[0]), word(self.window[1]), inch, 0, 0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        let sum = checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        // A metafile in memory, a header of nine words, version 3, the size in words, the objects, the largest record and no members.
        let [size_low, size_high] = halves(u32::try_from((18 + self.records.len()) / 2).unwrap_or(u32::MAX));
        let [largest_low, largest_high] = halves(self.largest);
        let objects = u16::try_from(self.slots.len()).unwrap_or(u16::MAX);
        for v in [1, 9, 0x0300, size_low, size_high, objects, largest_low, largest_high, 0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.append(&mut self.records);
        Ok(out)
    }
}

/// The exclusive or of the first ten 16-bit words of a placeable record.
fn checksum(head: &[u8]) -> u16 {
    head.as_chunks::<2>().0.iter().take(10).fold(0, |sum, w| sum ^ u16::from_le_bytes(*w))
}

/// The bits of a signed word.
fn word(v: i16) -> u16 {
    u16::from_le_bytes(v.to_le_bytes())
}

/// The low and high words of `v`.
fn halves(v: u32) -> [u16; 2] {
    let [a, b, c, d] = v.to_le_bytes();
    [u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d])]
}

/// A count as a 16-bit word; every caller has held it to one.
fn count(n: usize) -> [u8; 2] {
    u16::try_from(n).unwrap_or(u16::MAX).to_le_bytes()
}

fn put_points<'a>(out: &mut Vec<u8>, points: impl Iterator<Item = &'a [i16; 2]>) {
    for p in points {
        out.extend_from_slice(&p[0].to_le_bytes());
        out.extend_from_slice(&p[1].to_le_bytes());
    }
}

/// `ring` with at most `most` points: every point, or every second or third and so on, and the last.
fn thinned(ring: &[[i16; 2]], most: usize) -> Vec<[i16; 2]> {
    if ring.len() <= most {
        return ring.to_vec();
    }
    let step = ring.len().div_ceil(most - 1);
    let mut out: Vec<[i16; 2]> = ring.iter().copied().step_by(step).collect();
    out.extend(ring.last().copied());
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/wmf/writer/tests.rs"]
mod tests;
