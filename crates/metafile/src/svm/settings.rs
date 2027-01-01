//! The actions that change what the next ones draw with: colours, font, alignment, map mode, raster operation and push and pop.

use std::rc::Rc;

use super::color::{color, switched};
use super::cursor::Cursor;
use super::font::SvmFont;
use super::map_mode::MapMode;
use super::player::Player;

/// Plays a state action; `None` for a broken one.
pub(super) fn apply(p: &mut Player, kind: u16, c: &mut Cursor) -> Option<()> {
    match kind {
        132 => p.state.line = switched(c)?,
        133 => p.state.fill = switched(c)?,
        134 => p.state.text_color = color(c)?,
        135 => p.state.background = switched(c)?,
        136 => p.state.align = c.u16()?,
        137 => map_mode(p, c)?,
        138 => font(p, c)?,
        139 => {
            let flags = c.u16()?;
            p.push(flags);
        }
        140 => p.pop(),
        141 => p.state.rop = c.u16()?,
        145 => p.state.underline_color = switched(c)?,
        // The reference point, the overline's colour, the layout flags and the language draw nothing.
        _ => {}
    }
    Some(())
}

/// A map mode action: the relative one adds its step after the ones before it.
fn map_mode(p: &mut Player, c: &mut Cursor) -> Option<()> {
    match MapMode::read(c)?.step() {
        Some(step) => {
            let map = p.state.map.then(step);
            if map.is_usable() {
                p.state.map = map;
            } else {
                p.skip("a map mode step that leaves no usable scale");
            }
        }
        None => p.skip("a map mode that is not a relative one with a usable scale"),
    }
    Some(())
}

/// A font action: it sets the font and how texts are stored from now on, and switches the background off.
fn font(p: &mut Player, c: &mut Cursor) -> Option<()> {
    let (font, charset) = SvmFont::read(c)?;
    p.charset = charset;
    p.state.font = Some(Rc::new(font));
    p.state.background = None;
    Some(())
}
