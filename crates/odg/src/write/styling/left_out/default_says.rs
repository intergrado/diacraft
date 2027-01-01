//! What the default graphic style of a file names.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, RawNode, local_name};

/// The attributes that make a cell of the look of a shape, by their local names.
const OF_THE_LOOK: [(&str, &[&str]); 27] = [
    ("FillPattern", &["fill"]),
    ("FillGradientEnabled", &["fill"]),
    ("FillGradientDir", &["fill-gradient-name"]),
    ("FillGradientAngle", &["fill-gradient-name"]),
    ("FillForegnd", &["fill-color"]),
    ("FillForegndTrans", &["opacity"]),
    ("FillBkgndTrans", &["opacity"]),
    ("ShdwPattern", &["shadow"]),
    ("ShapeShdwType", &["shadow"]),
    ("ShdwForegnd", &["shadow-color"]),
    ("ShdwForegndTrans", &["shadow-opacity"]),
    ("ShapeShdwOffsetX", &["shadow-offset-x"]),
    ("ShapeShdwOffsetY", &["shadow-offset-y"]),
    ("LinePattern", &["stroke"]),
    ("LineColor", &["stroke-color"]),
    ("LineColorTrans", &["stroke-opacity"]),
    ("LineWeight", &["stroke-width"]),
    ("LineCap", &["stroke-linecap"]),
    ("BeginArrow", &["marker-start"]),
    ("BeginArrowSize", &["marker-start-width"]),
    ("EndArrow", &["marker-end"]),
    ("EndArrowSize", &["marker-end-width"]),
    ("VerticalAlign", &["textarea-vertical-align"]),
    ("TopMargin", &["padding", "padding-top"]),
    ("BottomMargin", &["padding", "padding-bottom"]),
    ("LeftMargin", &["padding", "padding-left"]),
    ("RightMargin", &["padding", "padding-right"]),
];

/// The local names of the attributes that the default graphic style of a file has.
#[derive(Clone, Debug, Default)]
pub(super) struct DefaultSays(HashSet<Arc<str>>);

impl DefaultSays {
    pub(super) fn of(doc: &Document, steps: &mut u64) -> DefaultSays {
        let styles = doc.ext.get().map(|slot| slot.odf.styles.as_slice()).unwrap_or_default();
        *steps = steps.saturating_add(styles.len() as u64);
        let default = styles.iter().find(|style| &*style.family == "common:graphic" && style.name.is_empty());
        let mut names = HashSet::new();
        for node in default.into_iter().flat_map(|style| style.element.children.iter()) {
            let RawNode::Element(properties) = node else { continue };
            *steps = steps.saturating_add(properties.attrs.len() as u64);
            names.extend(properties.attrs.iter().map(|(name, _)| Arc::from(local_name(name))));
        }
        DefaultSays(names)
    }

    /// Whether the style has an attribute of the local name `local`.
    pub(super) fn has(&self, local: &str) -> bool {
        self.0.contains(local)
    }

    /// Whether the style may name the cell `cell`: of the shape, or of a row of `section`. A text has a size where no style says one, and a cell of a row that is not told by an attribute of its own is
    /// taken for one that the style names.
    pub(super) fn names(&self, (section, cell): (Option<&str>, &str)) -> bool {
        match (section, cell) {
            (None, _) => OF_THE_LOOK.iter().any(|(name, attributes)| *name == cell && attributes.iter().any(|local| self.0.contains(*local))),
            (Some(_), "Size") => true,
            (Some(_), _) => !self.0.is_empty(),
        }
    }
}
