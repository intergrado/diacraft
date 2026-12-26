//! The state a StarView metafile's actions change, and what a pop brings back.

use std::rc::Rc;

use crate::clip::{self, Clip};
use crate::xf::Xf;

use super::font::SvmFont;

/// What the next actions draw with.
#[derive(Clone)]
pub(super) struct State {
    /// The line colour, when it is on.
    pub line: Option<[u8; 4]>,
    /// The fill colour, when it is on.
    pub fill: Option<[u8; 4]>,
    pub text_color: Option<[u8; 4]>,
    /// The colour behind texts, when it is on.
    pub background: Option<[u8; 4]>,
    pub underline_color: Option<[u8; 4]>,
    /// The clip in frame coordinates.
    pub clip: Clip,
    /// The raster operation: 0 paints.
    pub rop: u16,
    /// 0 for the top of the line at the point of a text, 1 for the baseline, 2 for the bottom.
    pub align: u16,
    pub font: Option<Rc<SvmFont>>,
    /// The map mode: the steps of the relative map modes so far.
    pub map: Xf,
}

impl State {
    /// The state a metafile starts with.
    pub fn new() -> State {
        State {
            line: None,
            fill: None,
            text_color: Some([0, 0, 0, 255]),
            background: None,
            underline_color: None,
            clip: clip::unbounded(),
            rop: 0,
            align: 0,
            font: None,
            map: Xf::IDENTITY,
        }
    }

    /// Brings back from `saved` what the flags of its push name; 0 and `0xFFFF` name all.
    pub fn restore(&mut self, saved: State, flags: u16) {
        let flags = if flags == 0 { u16::MAX } else { flags };
        let named = |bit: u16| flags & bit != 0;
        if named(0x1) {
            self.line = saved.line;
        }
        if named(0x2) {
            self.fill = saved.fill;
        }
        if named(0x4) {
            self.font = saved.font;
        }
        if named(0x8) {
            self.text_color = saved.text_color;
        }
        if named(0x10) {
            self.map = saved.map;
        }
        if named(0x20) {
            self.clip = saved.clip;
        }
        if named(0x40) {
            self.rop = saved.rop;
        }
        if named(0x80) {
            self.background = saved.background;
        }
        if named(0x100) {
            self.align = saved.align;
        }
        if named(0x400) {
            self.underline_color = saved.underline_color;
        }
    }
}
