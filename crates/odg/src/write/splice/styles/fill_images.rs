//! The fill-picture definitions of `office:styles` that a command took out by hand, or gave back ([`diacraft_doc::package::TakenOut`]).

use super::super::super::WriteError;
use super::super::super::elements::frame::Editor;
use super::super::super::markup::scan::{CommonStyles, MarkerDef};

impl Editor<'_, '_> {
    /// Takes out each `draw:fill-image` of the part whose `draw:name` is among `gone`. `held` are the definitions of `office:styles` the scan noted.
    pub(crate) fn remove_fill_images(&mut self, held: &[MarkerDef], gone: &[String]) -> Result<(), WriteError> {
        for name in gone {
            for found in held.iter().filter(|found| found.name == *name) {
                let Some(unit) = self.bytes.get(found.lead..found.end).filter(|unit| is_fill_image(unit)) else { continue };
                if !is_empty_definition(unit) {
                    return Err(WriteError::Unsupported("a fill picture whose definition holds other elements"));
                }
                self.splicer.remove(found.lead, found.end);
            }
        }
        Ok(())
    }

    /// Puts the elements `new` into `office:styles`, with whatever else the save adds there.
    pub(crate) fn put_fill_images(&mut self, common: Option<&CommonStyles>, new: &[String]) -> Result<(), WriteError> {
        if new.is_empty() {
            return Ok(());
        }
        if common.is_none() {
            return Err(WriteError::Unsupported("a styles part with no office:styles to put a fill picture in"));
        }
        for element in new {
            self.common_text.push_str(element);
        }
        Ok(())
    }
}

/// Whether the unit, the blank before the tag and the tag, is a definition with no element inside it, over one tag or its opening and closing tags.
fn is_empty_definition(unit: &[u8]) -> bool {
    if unit.ends_with(b"/>") {
        return true;
    }
    let Some(start) = unit.iter().position(|&byte| byte == b'<') else { return false };
    let Some(close) = unit.iter().rposition(|&byte| byte == b'<') else { return false };
    if close <= start {
        return false;
    }
    let (mut quote, mut open_end) = (0_u8, None);
    for (at, &byte) in unit.iter().enumerate().skip(start.saturating_add(1)) {
        if quote != 0 {
            quote = if byte == quote { 0 } else { quote };
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = byte,
            b'>' => {
                open_end = Some(at);
                break;
            }
            _ => {}
        }
    }
    let Some(open_end) = open_end else { return false };
    let Some(inside) = unit.get(open_end.saturating_add(1)..close) else { return false };
    let Some(close_tag) = unit.get(close..) else { return false };
    close_tag.starts_with(b"</") && close_tag.ends_with(b">") && inside.iter().all(u8::is_ascii_whitespace)
}

/// Whether the unit, the blank before a tag and the tag, is a `draw:fill-image`'s.
fn is_fill_image(unit: &[u8]) -> bool {
    let tag = unit.iter().position(|&byte| byte == b'<').and_then(|at| unit.get(at.saturating_add(1)..)).unwrap_or_default();
    let name = tag.split(|&byte| byte.is_ascii_whitespace() || byte == b'/' || byte == b'>').next().unwrap_or_default();
    name.rsplit(|&byte| byte == b':').next() == Some(b"fill-image")
}
