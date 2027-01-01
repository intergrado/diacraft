//! How a shape is drawn, as a scene's elements say it, and what of it they have no place for.

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, RowKey, SectionKey, Shape};
use diacraft_render::is_plain_ground;
use diacraft_scenejson::write::{FillStyle, Ink, Kept, Look, hatch, roughness};
use diacraft_scenejson::{Dash, KEPT_ID, KEPT_SEED};

use super::{Item, Mapper, PX};
use crate::draw::diagram_copy::data::web_link;
use crate::draw::diagram_copy::shape::{Node, gradient_stops, user_text};
use crate::draw::links;

/// The cells of protection beside `LockSelect`, which a scene has no place for.
const OTHER_LOCKS: [&str; 24] = [
    "LockMoveX",
    "LockMoveY",
    "LockWidth",
    "LockHeight",
    "LockAspect",
    "LockRotate",
    "LockDelete",
    "LockTextEdit",
    "LockBegin",
    "LockEnd",
    "LockCrop",
    "LockFormat",
    "LockGroup",
    "LockCustProp",
    "LockVtxEdit",
    "LockCalcWH",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
    "LockThemeConnectors",
    "LockThemeFonts",
    "LockThemeIndex",
    "LockReplace",
    "LockVariation",
];
/// The ones among them that a line has of its own making: it has no height, and its size is its path's.
const LOCKS_OF_A_LINE: [&str; 4] = ["LockHeight", "LockCalcWH", "LockAspect", "LockVtxEdit"];

/// The sizes of effects, and the numbers of them, that a scene has no place for.
const EFFECTS: [&str; 9] = [
    "ShdwPattern",
    "GlowSize",
    "SoftEdgesSize",
    "ReflectionSize",
    "BevelTopType",
    "BevelBottomType",
    "RotationXAngle",
    "RotationYAngle",
    "RotationZAngle",
];

impl<'d> Mapper<'_, 'd> {
    /// The look of the shape of `item`, whose outline shows a fill and a line as `filled` and `lined` say, what it loses counted.
    pub(super) fn look(&mut self, item: &Item<'d>, filled: bool, lined: bool) -> Look {
        let node = &item.node;
        let (fill, fill_style) = filled.then(|| self.fill(item)).map_or((None, FillStyle::Solid), |(ink, style)| (Some(ink), style));
        let (line, dash) = if lined { self.line(item) } else { (None, Dash::Solid) };
        let roughness = self.roughness_of(item, lined);
        Look { line, fill, width: PX * self.number(node, "LineWeight"), dash, roughness, fill_style }
    }

    /// Whether the shape of `node` shows a sketch: its switch is on, by itself, its master or its styles, and it is no ground of a page design, which is drawn plain
    /// whatever its styles say (`hand-drawn.md`).
    fn is_sketched(&self, node: &Node) -> bool {
        self.flag(node, "SketchEnabled") && !is_plain_ground(self.reader.resolver(), &node.sheet())
    }

    /// The `roughness` of the shape of `item`, the weight its sketch adds to the line counted: a scene has no place for it.
    fn roughness_of(&mut self, item: &Item<'d>, lined: bool) -> u8 {
        let node = &item.node;
        if !self.is_sketched(node) {
            return 0;
        }
        if lined && self.number(node, "SketchLineWeight") > 0.0 {
            self.count("excalidraw_write_sketch_weight_dropped", item.shape);
        }
        // A sketch with no points moves nothing. A shape that says no amount has the drawing's own of 5.
        let (sheet, amount) = (node.sheet(), CellAddr::direct("SketchAmount"));
        let points = self.reader.addr_number(&sheet, &amount);
        if self.reader.is_set(&sheet, &amount) && points.round() <= 0.0 {
            return 0;
        }
        roughness(points, self.number(node, "SketchLineChange"), self.number(node, "SketchFillChange"))
    }

    /// The colour of the fill, and the marks it is written with: a hatch the source editor has, else a whole fill, what is lost counted.
    fn fill(&mut self, item: &Item<'d>) -> (Ink, FillStyle) {
        let node = &item.node;
        let transparency = self.number(node, "FillForegndTrans");
        // A layer's colour leaves a fill white.
        if item.tint.is_some() {
            return (Ink { colour: Rgba::WHITE, transparency }, FillStyle::Solid);
        }
        let colour = self.colour(node, "FillForegnd").unwrap_or(Rgba::WHITE);
        let pattern = self.number(node, "FillPattern").round();
        if self.flag(node, "FillGradientEnabled") || (25.0..=40.0).contains(&pattern) {
            self.count("excalidraw_write_gradient_dropped", item.shape);
            let stops = if self.flag(node, "FillGradientEnabled") { gradient_stops(self.reader, &node.sheet()) } else { Vec::new() };
            let first = stops.first().and_then(|(colour, _)| Rgba::from_hex(colour));
            return (Ink { colour: first.unwrap_or(colour), transparency }, FillStyle::Solid);
        }
        let style = if let Some((style, near)) = hatch(pattern) {
            if near || self.ground_shows(node) {
                self.count("excalidraw_write_hatch_approximated", item.shape);
            }
            style
        } else {
            if pattern != 1.0 {
                self.count("excalidraw_write_fill_pattern", item.shape);
            }
            FillStyle::Solid
        };
        (Ink { colour, transparency }, style)
    }

    /// Whether the ground between the marks of a hatch shows in a colour of its own: a scene shows what lies behind there.
    fn ground_shows(&self, node: &Node) -> bool {
        self.number(node, "FillBkgndTrans") < 1.0 && self.colour(node, "FillBkgnd").is_some_and(|ground| ground != Rgba::WHITE)
    }

    fn line(&mut self, item: &Item<'d>) -> (Option<Ink>, Dash) {
        let node = &item.node;
        let own = Ink { colour: self.colour(node, "LineColor").unwrap_or(Rgba::BLACK), transparency: self.number(node, "LineColorTrans") };
        let (dash, approximated) = Dash::of_pattern(self.number(node, "LinePattern"));
        if approximated {
            self.count("excalidraw_write_line_pattern_approximated", item.shape);
        }
        (Some(item.tint.unwrap_or(own)), dash)
    }

    /// Counts the effects of a shape, `more` among them.
    pub(super) fn effects(&mut self, item: &Item<'d>, more: bool) {
        if more || EFFECTS.iter().any(|name| self.flag(&item.node, name)) {
            self.count("excalidraw_write_effect_dropped", item.shape);
        }
    }

    /// Whether the shape is not to be selected. Any other protection is counted where that is not set.
    pub(super) fn locked(&mut self, node: &Node, shape: &Shape) -> bool {
        if self.flag(node, "LockSelect") {
            return true;
        }
        let a_line = self.reader.is_one_d(&node.sheet());
        if OTHER_LOCKS.iter().any(|name| !(a_line && LOCKS_OF_A_LINE.contains(name)) && self.flag(node, name)) {
            self.count("excalidraw_write_lock_dropped", shape);
        }
        false
    }

    /// Counts a container or a list, whose members no longer move with it.
    pub(super) fn structure(&mut self, node: &Node, shape: &Shape) {
        if user_text(self.reader, &node.sheet(), "msvStructureType").is_some_and(|kind| matches!(kind.trim(), "Container" | "List")) {
            self.count("excalidraw_write_container_flattened", shape);
        }
    }

    /// The first web or email address among a shape's links, each other link counted.
    pub(super) fn link(&mut self, node: &Node, shape: &Shape) -> Option<String> {
        let (sheet, key) = (node.sheet(), SectionKey::new("Hyperlink", None));
        let rows = match self.reader.resolver().effective_rows_within(&sheet, &key, links::MAX_ROWS)? {
            Ok(rows) => rows,
            Err(_) => {
                self.count("excalidraw_write_link_dropped", shape);
                return None;
            }
        };
        let mut first = None;
        for effective in &rows {
            let row = self.reader.worked().row(&sheet, &key, effective);
            let text = |name: &str| row.text(name).map(|t| t.to_string()).unwrap_or_default();
            let address = text("Address");
            if address.trim().is_empty() && text("SubAddress").trim().is_empty() {
                continue;
            }
            match web_link(&address).filter(|link| first.is_none() && link.chars().count() <= links::MAX_TEXT_CHARS) {
                Some(link) => first = Some(link),
                None => self.count("excalidraw_write_link_dropped", shape),
            }
        }
        first
    }

    /// What the shape keeps of the element it was opened from.
    pub(super) fn kept(&self, node: &Node) -> Kept {
        let seed = CellAddr::in_row("User", None, RowKey::name(KEPT_SEED), "Value");
        let sheet = node.sheet();
        let seed = self.reader.is_set(&sheet, &seed).then(|| self.reader.addr_number(&sheet, &seed));
        // The drawing takes the whole part of a `SketchSeed`.
        let sketch = self.is_sketched(node).then(|| self.number(node, "SketchSeed").trunc());
        Kept { id: user_text(self.reader, &sheet, KEPT_ID), seed, sketch }
    }
}
