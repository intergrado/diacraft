//! What the scan notes inside a shape it looks inside: each element that a save may change.

use diacraft_container::xml_scan::Tag;

use super::text_place::TextPlace;
use super::{ChildKind, Frame, Kid, Kind, Role, Scanner, keep};
use crate::read::values::names::Ns;
use crate::write::WriteError;

impl Scanner<'_> {
    /// An element inside a shape the scan looks inside: its enhanced geometry and its paragraphs.
    pub(super) fn open_kid(&mut self, tag: &Tag<'_>, ns: Ns, local: &str, frame: &mut Frame) -> Result<(), WriteError> {
        // An element inside a list item counts for it, whatever it is: an item with one child that is a paragraph is the paragraph's unit.
        if let Some(at) = self.stack.last().and_then(|f| f.kid)
            && let Some(Kid::Item { children, .. }) = self.scan.kids.get_mut(at)
        {
            *children = children.saturating_add(1);
        }
        // An element inside a title or a description: the reader does not read it as a row.
        if let Some(at) = self.stack.last().and_then(|f| f.kid)
            && let Some(Kid::Alt { plain, .. }) = self.scan.kids.get_mut(at)
        {
            *plain = false;
        }
        // Of what a group holds itself, its title and its description alone are looked for.
        if self.stack.last().is_some_and(|f| matches!(f.role, Role::Shape(Kind::Group))) && !matches!((ns, local), (Ns::Svg, "title" | "desc")) {
            return Ok(());
        }
        let (own, place) = self.stack.last().map_or((false, TextPlace::Apart), |f| (matches!(f.role, Role::Shape(_)), f.text));
        let kid = match (ns, local) {
            // What a section, a table or another program's element holds is no text of the shape's, and the reader does not read it as such.
            (Ns::Text, "p" | "h" | "list" | "list-item" | "list-header") if place == TextPlace::Apart => return Ok(()),
            (Ns::Text, "soft-page-break") if place != TextPlace::Own => return Ok(()),
            (Ns::Svg, "title" | "desc") | (Ns::Draw, "glue-point") if !own => return Ok(()),
            (Ns::Draw, "enhanced-geometry") => {
                let scope = self.take_scope()?;
                Kid::Geometry { open: (tag.start, tag.end), empty: false, end: tag.end, scope }
            }
            (Ns::Text, "p" | "h") => {
                let scope = self.take_scope()?;
                let lead = self.lead_of(tag);
                let item = self.stack.last().and_then(|f| f.kid).filter(|at| matches!(self.scan.kids.get(*at), Some(Kid::Item { .. })));
                Kid::Para { open: (tag.start, tag.end), empty: false, close_start: tag.end, end: tag.end, scope, lead, item, list: frame.list }
            }
            (Ns::Svg, "title" | "desc") => {
                let declared_only = self.spans.iter().all(|a| self.bytes.get(a.name.0..a.name.1).is_some_and(|name| name.starts_with(b"xmlns")));
                Kid::Alt { desc: local == "desc", plain: declared_only, lead: self.lead_of(tag), end: tag.end, content: (tag.end, tag.end) }
            }
            (Ns::Draw, "glue-point") => {
                let scope = self.take_scope()?;
                Kid::Glue { open: (tag.start, tag.end), lead: self.lead_of(tag), end: tag.end, scope }
            }
            (Ns::Text, "soft-page-break") => Kid::Break { lead: self.lead_of(tag), end: tag.end },
            (Ns::Text, "list-item" | "list-header") => {
                let lead = self.lead_of(tag);
                Kid::Item { lead, end: tag.end, children: 0, header: local == "list-header" }
            }
            (Ns::Text, "list") => {
                // The outermost list of the shape's text is a kid; a list in it is inside it.
                if frame.list.is_some() {
                    return Ok(());
                }
                let scope = self.take_scope()?;
                let lead = self.lead_of(tag);
                frame.list = Some(self.scan.kids.len());
                Kid::List { lead, end: tag.end, scope }
            }
            _ if self.stack.last().is_some_and(|f| matches!(f.role, Role::Shape(Kind::Frame))) => {
                let what = match (ns, local) {
                    (Ns::Draw, "text-box") => ChildKind::TextBox,
                    (Ns::Draw, "image") => ChildKind::Image,
                    (Ns::Draw, "object" | "object-ole" | "applet" | "plugin" | "floating-frame") | (Ns::Table, "table") => ChildKind::Object,
                    (Ns::Office, "event-listeners") => ChildKind::Listeners,
                    (Ns::Other | Ns::Drawooo | Ns::None, _) => ChildKind::Foreign,
                    _ => ChildKind::Schema,
                };
                Kid::Child { what, open: (tag.start, tag.end), lead: self.lead_of(tag), close_start: tag.end, end: tag.end }
            }
            _ => return Ok(()),
        };
        frame.kid = Some(self.scan.kids.len());
        keep(&mut self.scan.kids, kid, "memory for what is inside the shapes of a part")
    }
}
