//! A document's print header and footer. The retained root element is the edit's single source of truth.

use std::sync::Arc;

use diacraft_color::Rgba;

use crate::document::Document;
use crate::raw::{Placed, RawAttrs, RawElement, RawNode};
use crate::snap_words::{NS_2012, is_other_namespace, namespace_attribute};

/// The file format's six positions, each ordered left, centre and right.
const SLOT_NAMES: [[&str; 3]; 2] = [["HeaderLeft", "HeaderCenter", "HeaderRight"], ["FooterLeft", "FooterCenter", "FooterRight"]];
pub const MAX_SLOT_CHARS: usize = 128;
pub const MAX_FACE_CHARS: usize = 128;
pub const MAX_MARGIN: f64 = 10.0;
pub const MAX_FONT_POINTS: u32 = 144;

const ELEMENT: &str = "HeaderFooter";
const FONT: &str = "HeaderFooterFont";
const COLOR: &str = "HeaderFooterColor";
const MARGINS: [&str; 2] = ["HeaderMargin", "FooterMargin"];

/// What the document prints, bounded without changing any source XML.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintHeaderFooter {
    pub text: [[String; 3]; 2],
    /// In paper inches from the upper or lower edge, respectively.
    pub margins: [f64; 2],
    pub font_family: String,
    pub font_points: u32,
    pub bold: bool,
    pub italic: bool,
    pub color: Rgba,
}

impl Default for PrintHeaderFooter {
    fn default() -> Self {
        Self {
            text: Default::default(),
            margins: [0.125, 0.125],
            font_family: String::new(),
            font_points: 10,
            bold: false,
            italic: false,
            color: Rgba::rgb(0, 0, 0),
        }
    }
}

/// A partial edit; absent settings and other raw attributes and children stay as the file holds them.
#[derive(Clone, Debug, Default)]
pub struct HeaderFooterEdit {
    pub text: [[Option<String>; 3]; 2],
    pub margins: [Option<f64>; 2],
    pub font_family: Option<String>,
    pub font_points: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub color: Option<Rgba>,
}

impl HeaderFooterEdit {
    fn changes(&self, before: &PrintHeaderFooter) -> bool {
        self.text.iter().flatten().zip(before.text.iter().flatten()).any(|(a, b)| a.as_ref().is_some_and(|a| a != b))
            || self.margins.iter().zip(before.margins).any(|(a, b)| a.is_some_and(|a| a != b))
            || self.font_family.as_ref().is_some_and(|name| name != &before.font_family)
            || self.font_points.is_some_and(|points| points != before.font_points)
            || self.bold.is_some_and(|bold| bold != before.bold)
            || self.italic.is_some_and(|italic| italic != before.italic)
            || self.color.is_some_and(|color| color != before.color)
    }
}

fn name_is(el: &RawElement, name: &str, parent: Option<&RawAttrs>, root: Option<&RawAttrs>) -> bool {
    if el.name.rsplit(':').next() != Some(name) {
        return false;
    }
    let declaration = namespace_attribute(&el.name);
    let namespace = el
        .attrs
        .get(&declaration)
        .or_else(|| parent.and_then(|attrs| attrs.get(&declaration)))
        .or_else(|| root.and_then(|attrs| attrs.get(&declaration)));
    !namespace.is_some_and(is_other_namespace)
}

pub(crate) fn is_header_footer(node: &RawNode, root: Option<&RawAttrs>) -> bool {
    matches!(node, RawNode::Element(el) if name_is(el, ELEMENT, None, root))
}

fn find<'a>(node: &'a RawElement, name: &str, root: Option<&RawAttrs>) -> Option<&'a RawElement> {
    node.children.iter().find_map(|child| match child {
        RawNode::Element(el) if name_is(el, name, Some(&node.attrs), root) => Some(el),
        _ => None,
    })
}

fn text(el: &RawElement, limit: usize) -> String {
    el.children
        .iter()
        .filter_map(|child| match child {
            RawNode::Text(t) => Some(t.chars()),
            _ => None,
        })
        .flatten()
        .take(limit)
        .collect()
}

fn get_or_make<'a>(parent: &'a mut RawElement, name: &str, root: Option<&RawAttrs>) -> Option<&'a mut RawElement> {
    let found = parent.children.iter().position(|node| matches!(node, RawNode::Element(el) if name_is(el, name, Some(&parent.attrs), root)));
    let position = found.unwrap_or(parent.children.len());
    if found.is_none() {
        let qname = parent.name.rsplit_once(':').map_or_else(|| name.to_owned(), |(prefix, _)| format!("{prefix}:{name}"));
        parent.children.push(RawNode::Element(RawElement { name: Arc::from(qname), attrs: RawAttrs::new(), children: Vec::new() }));
    }
    match parent.children.get_mut(position)? {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

fn replace_text(parent: &mut RawElement, name: &str, value: &str, root: Option<&RawAttrs>) {
    if let Some(el) = get_or_make(parent, name, root) {
        let first = el.children.iter().position(|node| matches!(node, RawNode::Text(_))).unwrap_or(0);
        el.children.retain(|node| !matches!(node, RawNode::Text(_)));
        if !value.is_empty() {
            el.children.insert(first.min(el.children.len()), RawNode::Text(Arc::from(value)));
        }
    }
}

fn replace_attr(el: &mut RawElement, name: &str, value: &str) {
    if el.attrs.get(name).is_some() {
        el.attrs = RawAttrs::from_pairs(el.attrs.iter().map(|(key, old)| (key, if key == name { value } else { old })));
    } else {
        el.attrs.push(name, value);
    }
}

fn root_attrs(ext: &crate::Ext<crate::OdfDoc>) -> Option<&RawAttrs> {
    ext.get()?.vsdx.0.iter().find(|(name, _)| name.as_ref() == "VisioDocument").map(|(_, kept)| &kept.raw)
}

impl Document {
    /// Namespace declarations preserved from the document part: a foreign lookalike is not print settings.
    pub(crate) fn header_root_attrs(&self) -> Option<&RawAttrs> {
        root_attrs(&self.ext)
    }

    /// The editable settings held by the document's retained HeaderFooter element.
    pub fn print_header_footer(&self) -> PrintHeaderFooter {
        let root = self.header_root_attrs();
        let el = self.passthrough.iter().find_map(|p| match &p.node {
            RawNode::Element(el) if name_is(el, ELEMENT, None, root) => Some(el),
            _ => None,
        });
        let mut settings = PrintHeaderFooter::default();
        let Some(el) = el else { return settings };
        for (office_row, row) in SLOT_NAMES.iter().zip(&mut settings.text) {
            for (name, value) in office_row.iter().zip(row) {
                if let Some(slot) = find(el, name, root) {
                    *value = text(slot, MAX_SLOT_CHARS);
                }
            }
        }
        for (name, margin) in MARGINS.iter().zip(&mut settings.margins) {
            if let Some(value) =
                find(el, name, root).and_then(|el| text(el, 48).trim().parse::<f64>().ok()).filter(|v| (0.0..=MAX_MARGIN).contains(v))
            {
                *margin = value;
            }
        }
        if let Some(font) = find(el, FONT, root) {
            if let Some(family) = font.attrs.get("FaceName") {
                settings.font_family = family.chars().take(MAX_FACE_CHARS).collect();
            }
            // The format stores a signed logical height. DiaCraft uses a 72-ppi logical height when writing it.
            if let Some(height) =
                font.attrs.get("Height").and_then(|raw| raw.parse::<i32>().ok()).map(i32::unsigned_abs).filter(|v| (1..=MAX_FONT_POINTS).contains(v))
            {
                settings.font_points = height;
            }
            settings.bold = font.attrs.get("Weight").and_then(|v| v.parse::<i32>().ok()).is_some_and(|weight| weight >= 600);
            settings.italic = font.attrs.get("Italic").and_then(|v| v.parse::<u8>().ok()).is_some_and(|italic| italic > 0);
        }
        if let Some(color) = el.attrs.get(COLOR).and_then(Rgba::from_hex) {
            settings.color = color;
        }
        settings
    }

    /// Applies a validated edit, retaining the siblings, foreign children and untouched parts in place.
    pub fn edit_print_header_footer(&mut self, edit: &HeaderFooterEdit) -> bool {
        let before = self.print_header_footer();
        if !edit.changes(&before) {
            return false;
        }
        let root = root_attrs(&self.ext);
        let nodes = self.passthrough.nodes_mut();
        let found = nodes.iter().position(|entry| is_header_footer(&entry.node, root));
        let position = found.unwrap_or(nodes.len());
        if found.is_none() {
            let attrs = RawAttrs::from_pairs([("xmlns", NS_2012)]);
            let el = RawElement { name: Arc::from(ELEMENT), attrs, children: Vec::new() };
            // Color and font tables, styles, and the document sheet are the four typed children.
            nodes.push(Placed { after: 4, node: RawNode::Element(el) });
        }
        let Some(Placed { node: RawNode::Element(el), .. }) = nodes.get_mut(position) else { return false };
        for ((names, row), old) in SLOT_NAMES.iter().zip(&edit.text).zip(&before.text) {
            for ((name, value), old) in names.iter().zip(row).zip(old) {
                if let Some(value) = value.as_deref().filter(|v| *v != old.as_str()) {
                    replace_text(el, name, value, root);
                }
            }
        }
        for ((name, value), old) in MARGINS.iter().zip(edit.margins).zip(before.margins) {
            if let Some(value) = value.filter(|v| *v != old) {
                replace_text(el, name, &value.to_string(), root);
            }
        }
        if let Some(color) = edit.color.filter(|color| *color != before.color) {
            replace_attr(el, COLOR, &rgb_hex(color));
        }
        let family = edit.font_family.as_deref().filter(|v| *v != before.font_family);
        let points = edit.font_points.filter(|v| *v != before.font_points);
        let bold = edit.bold.filter(|v| *v != before.bold);
        let italic = edit.italic.filter(|v| *v != before.italic);
        if (family.is_some() || points.is_some() || bold.is_some() || italic.is_some())
            && let Some(font) = get_or_make(el, FONT, root)
        {
            if let Some(family) = family {
                replace_attr(font, "FaceName", family);
            }
            if let Some(points) = points {
                replace_attr(font, "Height", &format!("-{points}"));
            }
            if let Some(bold) = bold {
                replace_attr(font, "Weight", if bold { "700" } else { "400" });
            }
            if let Some(italic) = italic {
                replace_attr(font, "Italic", if italic { "1" } else { "0" });
            }
        }
        true
    }
}

/// The format's RGB spelling.
pub fn rgb_hex(color: Rgba) -> String {
    format!("#{}", color.hex().to_ascii_lowercase())
}
