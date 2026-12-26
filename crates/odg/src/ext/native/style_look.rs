//! What DiaCraft's data says of a look that the copy of a shape holds for the markup alone ([`StyleLook`]): that the shape holds none of it, so that the file read again gives the shape its look from the style
//! sheet it follows. Each cell taken out keeps the fingerprint of what the markup says of it, so that a value another program gives the shape afterwards stands.

use diacraft_doc::{Cell, SectionKey, Shape, Sheet, Value};

use crate::ext::fingerprint::{Key, cell_fp, is_shadow_cell, shadow_fp};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::write::StyleLook;

/// The switch of a gradient.
const SWITCH: &str = "FillGradientEnabled";

/// The sections whose rows format a text.
const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// What the markup says of the fill and the shadow of a shape, beside the attributes of its cells.
#[derive(Clone, Copy)]
pub(crate) struct Markup<'a> {
    /// What the reader makes of the shadow.
    pub(crate) shadow: Option<&'a Sheet>,
    /// The fill is a gradient.
    pub(crate) gradient: bool,
}

/// What a caller says beside a shape: the deleted-member markers that its shell holds, and the look that its copy holds for the markup alone.
pub(crate) type Beside<'a> = (&'a [crate::members::delmarkers::Marker], Option<&'a StyleLook>);

/// Has the data say the rows of the text as the shape holds them, and not as its copy `shape` does; `gone` is what it says is gone. The text rides with them, for its markers name them.
pub(crate) fn leave_rows(t: &mut Tier2, gone: &mut Vec<Gone>, shape: &Shape, look: Option<&StyleLook>) {
    let Some(own) = look.and_then(|look| look.text.as_ref()) else { return };
    let of_the_text = |name: &str| TEXT_SECTIONS.contains(&name);
    let holds = |name: &str, ix: Option<u32>| own.iter().any(|section| section.name.as_str() == name && section.ix == ix);
    t.sections.retain(|section| !of_the_text(section.name.as_str()));
    gone.retain(|gone| !matches!(gone, Gone::Section(key) if of_the_text(key.name.as_str()) && holds(key.name.as_str(), key.ix)));
    if let Some(text) = &shape.text {
        t.put_text(text);
        gone.retain(|gone| *gone != Gone::Text);
    }
    t.sections.extend(own.iter().cloned());
    for section in shape.sheet.sections.iter().filter(|section| of_the_text(section.name.as_str()) && !holds(section.name.as_str(), section.ix)) {
        let section = Gone::Section(SectionKey { name: section.name.clone(), ix: section.ix });
        if !gone.contains(&section) {
            gone.push(section);
        }
    }
}

/// Has the data say that the shape holds none of the cells of `look`, and those it holds as the word for the theme's value so. `written` says whether the markup says a cell that has no fingerprint; one that is in no markup is left out. `sheet` is the copy's: one
/// with no switch of a gradient is read with the switch of the fill that the markup says, which is none of the shape's either.
pub(crate) fn leave_cells(t: &mut Tier2, look: &StyleLook, sheet: &Sheet, markup: Markup<'_>, written: impl Fn(&str) -> bool) {
    if look.words_alone {
        return;
    }
    let key = |name: &str| Key::Cell(name.to_owned()).attr();
    for name in &look.cells {
        let name = name.as_str();
        let carried = t.cells.remove(name).is_some();
        let said = match markup.shadow.filter(|_| is_shadow_cell(name)) {
            Some(shadow) if shadow.cells.contains_key(name) => {
                t.fps.insert(key(name), shadow_fp(name, shadow).text());
                true
            }
            Some(_) => {
                t.fps.remove(&key(name));
                false
            }
            None => carried && (t.fps.contains_key(&key(name)) || written(name)),
        };
        if said {
            t.gone.push(Gone::Cell(name.to_owned()));
        }
    }
    for (name, own) in &look.themed {
        t.gone.retain(|gone| !matches!(gone, Gone::Cell(held) if held == name.as_str()));
        t.cells.insert(name.clone(), own.clone());
    }
    if !sheet.cells.contains_key(SWITCH) && (markup.gradient || written("FillPattern")) {
        t.cells.remove(SWITCH);
        t.gone.push(Gone::Cell(SWITCH.to_owned()));
        if markup.gradient {
            // (That of a gradient has none, as in `write::styling::gradient`.)
            t.fps.remove(&key(SWITCH));
        } else {
            t.fps.insert(key(SWITCH), cell_fp(SWITCH, Some(&Cell::constant(Value::from_text("0")))).text());
        }
    }
    t.gone.sort_by_cached_key(Gone::token);
    t.gone.dedup();
}
