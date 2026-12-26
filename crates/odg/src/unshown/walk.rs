//! One walk of a drawing for the names an OpenDocument package goes by: what an `href` names, and what a `draw:fill-image-name` of a shape, a page or other kept markup names. The names that only
//! named styles give are gathered apart (`fills.rs`).

mod styles;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::odf::{OdfRow, OdfShape, OdfText, OdfTextStyle};
use diacraft_doc::package::{Ext, ExtData, Kept};
use diacraft_doc::{
    Cells, Document, Held, HeldGroup, MAX_SHAPE_DEPTH, Passthrough, RawAttrs, RawElement, RawNode, Shape, ShapeList, Sheet, TextPart,
    fill_style_stamp, local_name,
};

use crate::unshown::spellings;

/// The most steps the walk takes.
const MAX_STEPS: u64 = 60_000_000;

/// The most levels of elements in one another that are looked at.
const MAX_ELEMENT_DEPTH: usize = 512;

/// The walk, at the place it is.
struct Walk {
    out: Names,
    room: u64,
    holder: Holder,
}

/// What the walk found.
#[derive(Debug, Default)]
pub(super) struct Names {
    /// The entries that an `href` names, as the names are spelled in the package.
    pub hrefs: HashSet<String>,
    /// The fill-picture names that shapes, pages, masters and other markup of the drawing use.
    pub fills: HashSet<String>,
    /// The fill-picture names that named styles give, each with the styles.
    pub style_fills: HashMap<String, Vec<String>>,
    /// The names of styles that shapes, texts, other styles and kept markup say, whatever the kind of the style.
    style_names: HashSet<String>,
}

/// What a fill name met now is a use by.
#[derive(Clone)]
enum Holder {
    /// The drawing: a shape, a page, a background or other kept markup.
    Drawing,
    /// A named style that no shape uses.
    Style(Arc<str>),
    /// Nothing: a style of the file that nothing names.
    Nothing,
}

impl Walk {
    fn spend(&mut self, steps: usize) -> bool {
        match self.room.checked_sub(steps as u64) {
            Some(left) => {
                self.room = left;
                true
            }
            None => false,
        }
    }

    fn document(&mut self, doc: &Document) -> bool {
        let pages = doc.pages.iter().all(|page| {
            let ext = page.ext.get().is_none_or(|data| {
                let odf = &data.odf;
                self.kept(&odf.kept)
                    && self.attrs(&odf.master_page_attrs)
                    && self.attrs(&odf.layout_props)
                    && odf.drawing_page_style.as_deref().is_none_or(|el| self.element(el, 0))
                    && self.kept(&data.native)
                    && data.vsdx.0.iter().all(|(_, kept)| self.kept(kept))
            });
            ext && self.sheet(&page.sheet) && self.shapes(&page.shapes) && self.attrs(&page.raw) && self.nodes(&page.passthrough)
        });
        let masters = pages
            && doc.masters.iter().all(|master| {
                self.kept_ext(&master.ext)
                    && self.sheet(&master.sheet)
                    && self.shapes(&master.shapes)
                    && self.attrs(&master.raw)
                    && self.nodes(&master.passthrough)
            });
        let rest = masters
            && self.sheet(&doc.sheet)
            && self.nodes(&doc.passthrough)
            && doc.diacraft.as_deref().is_none_or(|el| self.element(el, 0))
            && doc.parts.iter().all(|part| self.attrs(&part.manifest));
        let data = rest
            && doc.ext.get().is_none_or(|data| {
                let odf = &data.odf;
                self.kept(&odf.kept)
                    && self.nodes(&odf.meta)
                    && odf.settings.as_deref().is_none_or(|el| self.element(el, 0))
                    && odf.definitions.iter().all(|definition| self.element(&definition.element, 0))
                    && odf.layers.iter().all(|layer| self.element(layer, 0))
                    && self.kept(&data.native)
                    && data.vsdx.0.iter().all(|(_, kept)| self.kept(kept))
            });
        data && self.styles(doc)
    }

    fn shapes(&mut self, shapes: &ShapeList) -> bool {
        shapes.walk().all(|(shape, depth)| depth < MAX_SHAPE_DEPTH && self.spend(1) && self.shape(shape))
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        if let Some(picture) = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()) {
            self.out.hrefs.extend(spellings(&picture.part));
        }
        let foreign = shape.foreign.as_ref().is_none_or(|data| self.attrs(&data.attrs) && self.nodes(&data.passthrough) && self.kept_ext(&data.ext));
        let text = shape.text.as_ref().is_none_or(|text| {
            text.parts.iter().all(|part| match part {
                TextPart::Raw(node) => self.node(node, 0),
                TextPart::OdfRaw(node) | TextPart::NativeRaw(node) => self.node(node, 0),
                _ => true,
            }) && text.ext.get().is_none_or(|data| self.text_data(data))
        });
        let ext = shape.ext.get().is_none_or(|data| self.shape_data(data, &shape.sheet));
        foreign && text && ext && self.sheet(&shape.sheet) && self.attrs(&shape.raw) && self.nodes(&shape.passthrough)
    }

    fn shape_data(&mut self, data: &ExtData<OdfShape>, sheet: &Sheet) -> bool {
        let odf = &data.odf;
        // The fill of the style is not the shape's any more when the cells have moved on from it, as for the value itself ([`Walk::held`]).
        if !odf.held.iter().any(|held| is_stale(held, Some(sheet))) {
            self.names_style(odf.style_name.as_deref());
        }
        self.kept(&odf.kept)
            && odf.held.iter().all(|held| self.held(held, Some(sheet)))
            && self.kept(&data.native)
            && data.vsdx.0.iter().all(|(_, kept)| self.kept(kept))
    }

    /// A held value. **A fill's value that the cells have moved on from is used by nothing**: a writer writes the cells then.
    fn held(&mut self, held: &Held, sheet: Option<&Sheet>) -> bool {
        let was = self.holder.clone();
        if is_stale(held, sheet) {
            self.holder = Holder::Nothing;
        }
        let whole = self.attrs(&held.attrs) && self.nodes(&held.kept);
        self.holder = was;
        whole
    }

    fn text_data(&mut self, data: &ExtData<OdfText>) -> bool {
        let odf = &data.odf;
        self.kept(&odf.kept)
            && odf.paragraphs.iter().all(|paragraph| {
                self.text_style(&paragraph.style)
                    && paragraph.element.as_deref().is_none_or(|el| self.element(el, 0))
                    && paragraph.runs.iter().all(|run| self.text_style(&run.style) && run.element.as_deref().is_none_or(|el| self.element(el, 0)))
                    && paragraph.levels.iter().all(|level| {
                        level.list.as_deref().is_none_or(|el| self.element(el, 0)) && level.item.as_deref().is_none_or(|el| self.element(el, 0))
                    })
            })
    }

    fn text_style(&mut self, style: &OdfTextStyle) -> bool {
        self.names_style(style.name.as_deref());
        style.held.iter().all(|value| self.attrs(&value.attrs) && self.nodes(&value.kept))
    }

    fn row_data(&mut self, data: &ExtData<OdfRow>) -> bool {
        let odf = &data.odf;
        self.names_style(odf.style_name.as_deref());
        self.kept(&odf.kept) && odf.held.as_ref().is_none_or(|held| self.held(held, None)) && self.kept(&data.native)
    }

    fn sheet(&mut self, sheet: &Sheet) -> bool {
        self.cells(&sheet.cells)
            && self.attrs(&sheet.raw)
            && self.nodes(&sheet.passthrough)
            && self.kept_ext(&sheet.ext)
            && sheet.sections.iter().all(|section| {
                self.cells(&section.cells)
                    && self.attrs(&section.raw)
                    && self.nodes(&section.passthrough)
                    && self.kept_ext(&section.ext)
                    && section.rows.iter().all(|row| {
                        self.cells(&row.cells)
                            && self.attrs(&row.raw)
                            && self.nodes(&row.passthrough)
                            && row.ext.get().is_none_or(|data| self.row_data(data))
                    })
            })
    }

    fn cells(&mut self, cells: &Cells) -> bool {
        cells.iter().all(|(_, cell)| {
            self.attrs(&cell.raw) && cell.extra.as_deref().is_none_or(|extra| self.nodes(&extra.passthrough) && self.kept_ext(&extra.ext))
        })
    }

    fn kept_ext(&mut self, ext: &Ext<Kept>) -> bool {
        ext.get().is_none_or(|data| self.kept(&data.odf) && self.kept(&data.native) && data.vsdx.0.iter().all(|(_, kept)| self.kept(kept)))
    }

    fn kept(&mut self, kept: &Kept) -> bool {
        self.attrs(&kept.raw) && self.nodes(&kept.kept)
    }

    fn attrs(&mut self, attrs: &RawAttrs) -> bool {
        attrs.iter().all(|(name, value)| {
            if !self.spend(1) {
                return false;
            }
            self.name(local_name(name), value);
            true
        })
    }

    /// Takes the name that the attribute of the local name `local` with the value `value` says.
    fn name(&mut self, local: &str, value: &str) {
        match local {
            "href" => {
                self.out.hrefs.extend(spellings(value));
            }
            "fill-image-name" => match &self.holder {
                Holder::Drawing => {
                    self.out.fills.insert(value.to_owned());
                }
                Holder::Style(style) => {
                    let styles = self.out.style_fills.entry(value.to_owned()).or_default();
                    if !styles.iter().any(|held| **held == **style) {
                        styles.push(style.to_string());
                    }
                }
                Holder::Nothing => {}
            },
            _ if local.ends_with("style-name") => self.names_style(Some(value)),
            _ => {}
        }
    }

    fn names_style(&mut self, name: Option<&str>) {
        if let Some(name) = name.filter(|name| !self.out.style_names.contains(*name)) {
            self.out.style_names.insert(name.to_owned());
        }
    }

    fn nodes(&mut self, kept: &Passthrough) -> bool {
        kept.iter().all(|placed| self.node(&placed.node, 0))
    }

    fn node(&mut self, node: &RawNode, depth: usize) -> bool {
        match node {
            RawNode::Element(element) => self.element(element, depth),
            _ => true,
        }
    }

    fn element(&mut self, element: &RawElement, depth: usize) -> bool {
        depth < MAX_ELEMENT_DEPTH
            && self.spend(1)
            && self.attrs(&element.attrs)
            && element.children.iter().all(|child| self.node(child, depth.saturating_add(1)))
    }
}

/// Whether `held` is the fill of a shape with the cells `sheet` that those cells have moved on from.
fn is_stale(held: &Held, sheet: Option<&Sheet>) -> bool {
    held.group == HeldGroup::Fill && sheet.zip(held.stamp.as_ref()).is_some_and(|(sheet, stamp)| fill_style_stamp(sheet) != *stamp)
}

/// The names of `doc`; `None` for a drawing past the limits of the walk.
pub(super) fn names(doc: &Document) -> Option<Names> {
    let mut walk = Walk { out: Names::default(), room: MAX_STEPS, holder: Holder::Drawing };
    walk.document(doc).then_some(walk.out)
}
