//! The styles of a drawing: which of them its shapes use, and what each names.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, Sheet, Style, local_name};

use super::{Holder, Walk};

impl Walk {
    /// The style sheets and the kept styles of `doc`. A sheet that a shape uses names for the drawing, and so does a default style and an automatic one (a background's is one); a named style that no
    /// shape uses names as that style; a style of the file that nothing names counts for nothing but the entries it names. **An automatic style of a shape or a text counts so too once nothing names
    /// it**: the drawing holds it after its last shape is deleted. One that any other style names stays in use, whether that one is in use or not.
    pub(super) fn styles(&mut self, doc: &Document) -> bool {
        let used = used_styles(doc);
        let whole = doc.styles.iter().all(|style| {
            self.holder = if used.contains(&style.id) { Holder::Drawing } else { Holder::Style(name_of(style)) };
            self.style(style)
        });
        let kept = doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default();
        // Every kept style is walked before a shape's own is judged, for the names it says; those in use are walked once more, for the drawing.
        let whole = whole && kept.iter().all(|style| self.kept_style(style, holder_of(style)));
        let whole = whole && kept.iter().filter(|style| is_of_a_shape(style)).all(|style| self.shape_style(style));
        self.holder = Holder::Drawing;
        whole
    }

    fn style(&mut self, style: &Style) -> bool {
        let own = style.ext.get().is_none_or(|data| {
            let odf = &data.odf;
            let unmapped = odf.unmapped.iter().all(|(key, value)| {
                let attribute = key.rsplit_once('/').map_or(key, |(_, attribute)| attribute);
                self.name(local_name(attribute), value);
                self.spend(1)
            });
            unmapped
                && odf.held.iter().all(|held| self.held(held, None))
                && odf.text_held.iter().all(|held| self.attrs(&held.attrs) && self.nodes(&held.kept))
                && self.kept(&odf.kept)
                && self.kept(&data.native)
                && data.vsdx.0.iter().all(|(_, kept)| self.kept(kept))
        });
        own && self.sheet(&style.sheet) && self.attrs(&style.raw) && self.nodes(&style.passthrough)
    }

    /// The automatic style `style` of a shape or a text, in use when something of the drawing names it.
    fn shape_style(&mut self, style: &KeptStyle) -> bool {
        !self.out.style_names.contains(&*style.name) || self.kept_style(style, Holder::Drawing)
    }

    fn kept_style(&mut self, style: &KeptStyle, holder: Holder) -> bool {
        self.holder = holder;
        self.element(&style.element, 0)
    }
}

/// The container and the kind of a kept style, as its family tells them.
fn family_of(style: &KeptStyle) -> (&str, &str) {
    style.family.split_once(':').unwrap_or((&*style.family, ""))
}

/// Whether `style` is an automatic style that shapes and texts name, and not a page's, a list's or a layout's.
fn is_of_a_shape(style: &KeptStyle) -> bool {
    matches!(family_of(style), ("auto" | "auto-styles", "graphic" | "paragraph" | "text"))
}

/// What the names of `style` are a use by, before it is known which styles are named.
fn holder_of(style: &KeptStyle) -> Holder {
    match family_of(style).0 {
        "unused" | "unused-styles" => Holder::Nothing,
        "common" if !style.name.is_empty() => Holder::Style(Arc::clone(&style.name)),
        _ if is_of_a_shape(style) => Holder::Nothing,
        _ => Holder::Drawing,
    }
}

/// The name a style is told by.
fn name_of(style: &Style) -> Arc<str> {
    let file = style.ext.get().and_then(|data| data.odf.display_name.clone().or_else(|| data.odf.name.clone()));
    file.or_else(|| style.name.clone()).unwrap_or_else(|| Arc::from(""))
}

/// The `ID`s of the style sheets whose fill a shape, a page or a master takes, through others too.
fn used_styles(doc: &Document) -> HashSet<u32> {
    let page_sheets = doc.pages.iter().map(|page| &*page.sheet);
    let master_sheets = doc.masters.iter().map(|master| &*master.sheet);
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    let shape_sheets = lists.flat_map(|shapes| shapes.walk()).map(|(shape, _)| &*shape.sheet);
    let mut open: Vec<u32> = page_sheets.chain(master_sheets).chain(shape_sheets).filter_map(|sheet: &Sheet| sheet.links.fill).collect();
    let mut used = HashSet::new();
    while let Some(id) = open.pop() {
        if used.insert(id) {
            open.extend(doc.styles.iter().find(|style| style.id == id).and_then(|style| style.sheet.links.fill));
        }
    }
    used
}
