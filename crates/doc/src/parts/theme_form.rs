//! The styles that a drawing with a theme holds beside *Theme*.
//!
//! The program that opens a VSDX file gives a shape drawn there the default styles of the document, and one dropped there *Normal*. With *Normal* on *Theme*, and *Normal* the default, both follow the
//! theme as DiaCraft's own shapes do. Nothing in DiaCraft reads the three styles or the defaults, so they change no look here.

use std::sync::Arc;

use crate::parts::document::Document;
use crate::parts::snap_words::is_settings;
use crate::sheet::raw::{RawAttrs, RawElement, RawNode};
use crate::{Cell, CellName, Links, MAX_STYLES, Sheet, Style, Value};

/// The style that a shape follows to take its look from the theme.
const THEME: &str = "Theme";

/// The style on it that new shapes are given, and its number.
const NORMAL: (u32, &str) = (3, "Normal");

/// The styles on *Normal* that draw no line and no fill, and their numbers.
const UNDRAWN: [(u32, &str); 2] = [(1, "Text Only"), (2, "None")];

/// The cells that say which families a style gives: all three.
const GIVEN: [(&str, &str); 3] = [("EnableLineProps", "1"), ("EnableFillProps", "1"), ("EnableTextProps", "1")];

/// The cells of a style that draws no line and no fill.
const NOTHING_DRAWN: [(&str, &str); 2] = [("LinePattern", "0"), ("FillPattern", "0")];

/// The attributes of `DocumentSettings` that name the default styles for text, lines and fill. (The one for guides is no style of a shape.)
pub const DEFAULT_STYLES: [&str; 3] = ["DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle"];

impl Document {
    /// Whether the drawing has a *Theme* style and none of the three styles that stand beside it, nor another under one of their numbers: what [`Document::add_theme_form`] brings to the form.
    pub fn lacks_theme_form(&self) -> bool {
        self.theme_style().is_some() && !self.has_one_of_the_form() && self.styles.len().saturating_add(reserved().count()) <= MAX_STYLES
    }

    /// Whether the drawing has a style with one of the three names, or another under one of their numbers.
    fn has_one_of_the_form(&self) -> bool {
        self.has_a_name_of_the_form() || self.styles.iter().any(|style| reserved().any(|(id, _)| id == style.id))
    }

    fn has_a_name_of_the_form(&self) -> bool {
        let named = |held: &Option<Arc<str>>| held.as_deref().is_some_and(|held| reserved().any(|(_, name)| name.eq_ignore_ascii_case(held)));
        self.styles.iter().any(|style| named(&style.name_u) || named(&style.name))
    }

    /// Gives a drawing with a *Theme* style *Normal* on it, and *Text Only* and *None* on *Normal*. → whether it lacked them. A drawing that has a style of one of the three names, or another under one of
    /// their numbers, stays as it is.
    pub fn add_theme_form(&mut self) -> bool {
        let Some(theme) = self.theme_style().filter(|_| self.lacks_theme_form()) else { return false };
        self.styles.push(Arc::new(made(NORMAL, theme, &GIVEN)));
        let cells: Vec<(&str, &str)> = GIVEN.into_iter().chain(NOTHING_DRAWN).collect();
        for names in UNDRAWN {
            self.styles.push(Arc::new(made(names, NORMAL.0, &cells)));
        }
        true
    }

    /// The style that a VSDX file of the drawing names as the default for text, lines and fill: *Normal* where it stands on *Theme*, else the root. The drawing in the window says nothing of it.
    pub fn default_style(&self) -> u32 {
        let theme = self.theme_style();
        let on_theme =
            |style: &Style| style.id == NORMAL.0 && style.name_u.as_deref() == Some(NORMAL.1) && theme.is_some() && style.sheet.links == all(theme);
        if self.styles.iter().any(|style| on_theme(style)) { NORMAL.0 } else { 0 }
    }

    /// Whether the settings that a file stated name the root or nothing where [`Document::default_style`] is *Normal*. Settings that the model made for itself hold no attribute, and a new file states its
    /// own.
    pub fn lacks_default_style(&self) -> bool {
        self.default_style() != 0 && self.passthrough.iter().any(|placed| names_as_default(&placed.node, "0"))
    }

    /// Names *Normal* as the default where [`Document::lacks_default_style`].
    pub fn name_default_style(&mut self) {
        if self.lacks_default_style() {
            self.write_default_styles("0", &NORMAL.0.to_string());
        }
    }

    /// The drawing as a comparison with `other` takes it, `None` when that is as it is: no person made the styles that [`Document::add_theme_form`] gives it or named the default of its file. The three
    /// styles are left out where `other` has none of their names, no sheet follows one of them and they are as they were made.
    pub fn compared_with(&self, other: &Document) -> Option<Document> {
        if self.default_style() == 0 {
            return None;
        }
        let normal = NORMAL.0.to_string();
        let mut bare = self.without_theme_form().filter(|_| !other.has_a_name_of_the_form());
        if self.passthrough.iter().any(|placed| names_as_default(&placed.node, &normal)) {
            bare.get_or_insert_with(|| self.clone()).write_default_styles(&normal, "0");
        }
        bare
    }

    /// The drawing without the three styles, where [`Document::add_theme_form`] would give it them again as they are and no sheet follows one of them.
    fn without_theme_form(&self) -> Option<Document> {
        let mut bare = self.clone();
        bare.styles = self.styles.iter().filter(|style| !reserved().any(|(id, _)| id == style.id)).cloned().collect();
        let mut form = bare.clone();
        let made = |doc: &Document| reserved().map(|(id, _)| doc.styles.iter().find(|style| style.id == id).cloned()).collect::<Vec<_>>();
        (form.add_theme_form() && made(&form) == made(self) && !self.follows_theme_form()).then_some(bare)
    }

    /// The number of the first style whose `NameU` is *Theme*.
    fn theme_style(&self) -> Option<u32> {
        self.styles.iter().find(|style| style.name_u.as_deref() == Some(THEME)).map(|style| style.id)
    }

    /// Names `to` as each default style that the settings of a file name `from`, or do not name.
    fn write_default_styles(&mut self, from: &str, to: &str) {
        for placed in self.passthrough.nodes_mut() {
            if !names_as_default(&placed.node, from) {
                continue;
            }
            let RawNode::Element(settings) = &mut placed.node else { continue };
            let renamed =
                settings.attrs.iter().map(|(name, value)| (name, if DEFAULT_STYLES.contains(&name) && value.trim() == from { to } else { value }));
            let mut attrs = RawAttrs::from_pairs(renamed);
            for name in DEFAULT_STYLES {
                if attrs.get(name).is_none() {
                    attrs.push(name, to);
                }
            }
            settings.attrs = attrs;
        }
    }

    /// Whether a sheet other than those of the three styles follows one of them.
    fn follows_theme_form(&self) -> bool {
        let is_one = |link: Option<u32>| link.is_some_and(|link| reserved().any(|(id, _)| id == link));
        let follows = |sheet: &Sheet| is_one(sheet.links.line) || is_one(sheet.links.fill) || is_one(sheet.links.text);
        let of_styles = self.styles.iter().filter(|style| !is_one(Some(style.id))).any(|style| follows(&style.sheet));
        let of_items = self.pages.iter().any(|page| follows(&page.sheet)) || self.masters.iter().any(|master| follows(&master.sheet));
        let lists = self.pages.iter().map(|page| &page.shapes).chain(self.masters.iter().map(|master| &master.shapes));
        follows(&self.sheet) || of_styles || of_items || lists.flat_map(|list| list.walk()).any(|(shape, _)| follows(&shape.sheet))
    }
}

/// Whether `node` is the settings that a file stated and names `style` as a default style, or names none for text, lines or fill.
fn names_as_default(node: &RawNode, style: &str) -> bool {
    let of = |settings: &RawElement| DEFAULT_STYLES.iter().any(|name| settings.attrs.get(name).is_none_or(|held| held.trim() == style));
    is_settings(node).is_some_and(|settings| !settings.attrs.is_empty() && of(settings))
}

/// The three styles that stand beside *Theme*.
fn reserved() -> impl Iterator<Item = (u32, &'static str)> {
    [NORMAL].into_iter().chain(UNDRAWN)
}

fn all(style: Option<u32>) -> Links {
    Links { line: style, fill: style, text: style }
}

fn made((id, name): (u32, &str), parent: u32, cells: &[(&str, &str)]) -> Style {
    let mut sheet = Sheet { links: all(Some(parent)), ..Sheet::default() };
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    let name: Arc<str> = Arc::from(name);
    Style { id, name: Some(Arc::clone(&name)), name_u: Some(name), sheet: Arc::new(sheet), ..Style::default() }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/parts/theme_form/tests.rs"]
mod tests;
