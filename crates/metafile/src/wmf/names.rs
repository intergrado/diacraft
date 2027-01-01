//! The names MS-WMF (2.1.1.1) gives the records that draw or change drawing and that this crate does not read, for the note of what a picture
//! misses.

/// The record's name, or its function number where it has none here.
pub(super) fn of(func: u16) -> String {
    let name = match func {
        0x0108 => "META_SETTEXTCHAREXTRA",
        0x012A => "META_INVERTREGION",
        0x012B => "META_PAINTREGION",
        0x012C => "META_SELECTCLIPREGION",
        0x0139 => "META_RESIZEPALETTE",
        0x0149 => "META_SETLAYOUT",
        0x020A => "META_SETTEXTJUSTIFICATION",
        0x020F => "META_OFFSETWINDOWORG",
        0x0211 => "META_OFFSETVIEWPORTORG",
        0x0220 => "META_OFFSETCLIPRGN",
        0x0228 => "META_FILLREGION",
        0x0231 => "META_SETMAPPERFLAGS",
        0x0410 => "META_SCALEWINDOWEXT",
        0x0412 => "META_SCALEVIEWPORTEXT",
        0x0415 => "META_EXCLUDECLIPRECT",
        0x0419 => "META_FLOODFILL",
        0x041F => "META_SETPIXEL",
        0x0429 => "META_FRAMEREGION",
        0x0436 => "META_ANIMATEPALETTE",
        0x0521 => "META_TEXTOUT",
        0x0548 => "META_EXTFLOODFILL",
        0x061C => "META_ROUNDRECT",
        0x061D => "META_PATBLT",
        0x0817 => "META_ARC",
        0x081A => "META_PIE",
        0x0830 => "META_CHORD",
        _ => return format!("WMF function {func:#06x}"),
    };
    name.to_owned()
}
