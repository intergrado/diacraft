//! What a part defines for its styles to name, as the scan notes it: the common styles, the markers and the font faces.

use diacraft_container::xml_scan::Tag;

use super::{CommonStyleDef, CommonStyles, FaceDecls, FaceDef, MarkerDef, Scanner, keep};
use crate::read::values::names::Ns;
use crate::write::{WriteError, splice};

/// The most font faces a scan keeps.
const MOST_FACES: usize = 100_000;

/// The most markers a scan keeps.
const MOST_MARKERS: usize = 100_000;

/// The most common styles a part's scan keeps: the most style sheets a drawing holds (the reader refuses a file of more).
const MOST_COMMON_STYLES: usize = diacraft_doc::MAX_STYLES;

impl Scanner<'_> {
    /// `office:styles` of `styles.xml`.
    pub(super) fn open_common(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        self.scan.common =
            Some(CommonStyles { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, qname: tag.name.to_owned() });
        Ok(())
    }

    /// `office:font-face-decls`.
    pub(super) fn open_fonts(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let scope = self.take_scope()?;
        self.scan.fonts =
            Some(FaceDecls { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, qname: tag.name.to_owned() });
        Ok(())
    }

    /// A `draw:marker` of `office:styles`: its name and the form it draws, and where its unit is.
    pub(super) fn open_marker(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        if self.scan.markers.len() >= MOST_MARKERS {
            return Err(WriteError::Limit { what: "markers in a part", max: MOST_MARKERS as u64 });
        }
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v);
        let name = text(self, Ns::Draw, "name").unwrap_or_default();
        let (view_box, d) = (text(self, Ns::Svg, "viewBox"), text(self, Ns::Svg, "d"));
        let (lead, end) = (self.lead_of(tag), tag.end);
        keep(&mut self.scan.markers, MarkerDef { name, view_box, d, lead, end }, "memory for the markers of a part")
    }

    /// A common `style:style` of `office:styles`: its name and family, and where its unit is.
    pub(super) fn open_common_style(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        if self.scan.common_styles.len() >= MOST_COMMON_STYLES {
            return Err(WriteError::Limit { what: "common styles in a part", max: MOST_COMMON_STYLES as u64 });
        }
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v).unwrap_or_default();
        let (name, family) = (text(self, Ns::Style, "name"), text(self, Ns::Style, "family"));
        let (lead, end) = (self.lead_of(tag), tag.end);
        keep(&mut self.scan.common_styles, CommonStyleDef { name, family, lead, end }, "memory for the common styles of a part")
    }

    /// Notes the markers of DiaCraft's own name that the tag being scanned names, by `draw:marker-start` or `draw:marker-end`. The values are
    /// matched as the reader reads a name, references resolved; at most 45 times 100 are kept.
    pub(super) fn note_marker_refs(&mut self) {
        // The line ends, the gradient and the hatch a fill names, and the dash a line names: each of DiaCraft's own name is a definition a style may be the last to name.
        for local in ["marker-start", "marker-end", "fill-gradient-name", "fill-hatch-name", "stroke-dash", "fill-image-name"] {
            let Some((_, value)) = self.attr(Ns::Draw, local) else { continue };
            if let Some(key) = splice::styles::markers::Def::of_name(&value) {
                self.scan.marker_refs.insert(key);
            }
        }
    }

    /// A `style:font-face` of `office:font-face-decls`: its name and its family, the quotes and the white space round the family taken off.
    pub(super) fn open_face(&mut self) -> Result<(), WriteError> {
        if self.scan.faces.len() >= MOST_FACES {
            return Err(WriteError::Limit { what: "font faces in a part", max: MOST_FACES as u64 });
        }
        let text = |s: &Self, ns, local: &str| s.attr(ns, local).map(|(_, v)| v);
        let name = text(self, Ns::Style, "name").unwrap_or_default();
        let family = text(self, Ns::Svg, "font-family").unwrap_or_default();
        let family = family.trim().trim_matches(|c| c == '\'' || c == '"').trim().to_owned();
        keep(&mut self.scan.faces, FaceDef { name, family }, "memory for the font faces of a part")
    }
}
