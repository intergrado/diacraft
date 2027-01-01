//! A web page's links: the opening tag of a shape's link, and the markers that stand after the shapes.

use std::fmt::Write as _;

use diacraft_render::{ShapeLabel, Target};
use diacraft_report::html::escape;

use super::{Open, SvgTarget, is_blank};
use crate::html::{HtmlLinks, PageLink, allowed_href};

impl SvgTarget {
    /// Writes the markers of page `page` after what has been drawn, outside every group and link that is still open. Each is held to the file's cap as the rest of the picture is,
    /// and none is built once the picture has passed it.
    pub(crate) fn add_markers(&mut self, links: &HtmlLinks, page: u32) {
        self.rewind(0);
        for marker in links.markers_of(page) {
            if self.overflow {
                return;
            }
            if let Some(element) = marker.element(links.name_of(marker.target()), self.to_px) {
                self.put(&element);
            }
        }
    }

    /// For a shape in a web page: the opening tag of the link it is wrapped in, and the id its group is given when a link of the page points at it (`shape-<page>-<id>`, made of numbers).
    /// A link whose address the web page's own check does not take, and the link of a shape that is inside a linked shape (a link is never inside another), are counted and not written. Both are `None` outside a web page and for a shape of a master.
    pub(super) fn page_link(&mut self, label: &ShapeLabel<'_>) -> (Option<String>, Option<String>) {
        // A link is never written inside another: the shape the group is in already is one, and the link of the member is counted with those that are left out.
        let inside_a_link = self.open.iter().any(|open| matches!(open, Open::Shape { linked: true, .. }));
        let (Some(inline), Some(page)) = (self.inline.as_mut(), label.page) else {
            return (None, None);
        };
        // The id is written where the shape's own page is drawn: the same shape is drawn again behind each page that uses its page, and an id is in the file once.
        let anchor = (page == inline.page && inline.links.is_anchor(page, label.id)).then(|| format!("shape-{page}-{}", label.id));
        let Some(link) = inline.links.link_of(page, label.id) else {
            return (None, anchor);
        };
        if inside_a_link || !allowed_href(&link.href) {
            inline.dropped.insert((page, label.id));
            return (None, anchor);
        }
        (Some(link_tag(link)), anchor)
    }
}

/// `<a href rel [target] [title]>` for a link the caller checked: the address and the title are escaped, a link that leaves the page opens with no `opener` and no referrer, and one the
/// row asks to be in a new window gets `target="_blank"`.
pub(super) fn link_tag(link: &PageLink) -> String {
    let mut tag = format!("<a href=\"{}\" rel=\"noopener noreferrer\"", escape(&link.href));
    if link.new_window && !link.href.starts_with('#') {
        tag.push_str(" target=\"_blank\"");
    }
    if !is_blank(&link.title) {
        let _ = write!(tag, " title=\"{}\"", escape(&link.title));
    }
    tag.push_str(">\n");
    tag
}
