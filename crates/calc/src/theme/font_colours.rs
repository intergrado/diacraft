//! The colours that the font lists of a theme give words, with no thought for what the words stand on.

use diacraft_color::SchemeSlot;
use diacraft_doc::{FontProps, ThemeBase};

use crate::eval::Evaluator;
use crate::eval::values::value::Rgb;
use crate::theme::colour::apply;
use crate::theme::eval::{QColour, Sel};

/// The entry of DiaCraft's own list for shapes that is the light colour of the theme: the styles with a dark fill name it for their words.
pub(super) const LIGHT_ENTRY: u32 = 4;

/// The number of `QuickStyleFontColor` for the light colour of the theme, which the entries of DiaCraft's own list for connectors take.
pub(super) const LIGHT_NUMBER: u32 = 1;

impl<'d> Evaluator<'d, '_> {
    /// The light colour that the lists of `sel` can give words: pure white on the five themes, and a pale colour of its own on a colour set.
    pub(super) fn light_words(&mut self, sel: &Sel<'d>) -> Option<Rgb> {
        if sel.connector { self.quick_colour(sel, f64::from(LIGHT_NUMBER)).ok() } else { self.colour_of_entry(sel, LIGHT_ENTRY, None) }
    }

    /// The style bits of the entry `number` of the font list: 0 where it says none.
    pub(super) fn style_of_entry(&self, sel: &Sel<'d>, number: u32) -> f64 {
        let entry =
            usize::try_from(number).ok().and_then(|number| number.checked_sub(1)).and_then(|at| sel.lists.entries.fonts_for(sel.connector).get(at));
        entry.and_then(Option::as_ref).and_then(|entry| entry.style).map_or(0.0, f64::from)
    }

    /// The colour of the entry `number` of the font list, counted from 1, where `QuickStyleFontColor` holds `pick`, or what the sheet holds.
    pub(super) fn colour_of_entry(&mut self, sel: &Sel<'d>, number: u32, pick: Option<u32>) -> Option<Rgb> {
        let list: &'d [Option<FontProps>] = sel.lists.entries.fonts_for(sel.connector);
        let entry = list.get(usize::try_from(number).ok()?.checked_sub(1)?)?.as_ref()?;
        match &entry.colour {
            Some(colour) if colour.base != ThemeBase::Slot(SchemeSlot::PhClr) => {
                self.resolve(sel, colour, QColour::Font).ok().map(|(colour, _)| colour)
            }
            picked => {
                let own = match pick {
                    Some(pick) => self.quick_colour(sel, f64::from(pick)),
                    None => self.selected(sel, QColour::Font),
                };
                let modifiers = picked.as_ref().map(|colour| colour.modifiers.as_slice()).unwrap_or_default();
                own.ok().map(|own| apply(own, modifiers).0)
            }
        }
    }
}
