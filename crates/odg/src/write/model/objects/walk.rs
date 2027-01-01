//! The walk over the shapes of a page that writes each carried object as the frame an `.odg` reader would have made of it.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Format, MAX_SHAPE_DEPTH, Part, PartRole, RawAttrs, Shape, ShapeList, ShapeType};

use super::{Embedded, OBJECT_MEDIA, RelName, XLINK, compound_class, element, rel_name};
use crate::package::picturetype::picture_kind;
use crate::write::{WriteError, WriteWork};

/// Everything [`super::carry`] needs while it walks, and what it makes.
pub(super) struct Walk<'a> {
    pub(super) embedded: Embedded<'a>,
    /// The highest number `N` of an `Object N` in use, 0 when there is none.
    pub(super) largest: u64,
    pub(super) entries: Vec<Arc<Part>>,
    pub(super) taken: HashSet<String>,
    pub(super) rels: HashSet<RelName>,
    /// The carried shapes as they are in the model that is written, by their addresses.
    pub(super) framed: HashSet<usize>,
}

impl Walk<'_> {
    /// The object frame of the shape `shape` of the page whose part is `page_part`, when it is a carried object: the shape rewritten, with its two entries made. A page with no part is a
    /// copy, and its shapes say the part their `Rel`s belong to ([`Shape::rel_source`]).
    fn object(&mut self, shape: &Shape, page_part: Option<&str>) -> Option<Shape> {
        if shape.kind != ShapeType::Foreign {
            return None;
        }
        let foreign = shape.foreign.as_deref()?;
        if foreign.attr("ForeignType") != Some("Object") {
            return None;
        }
        let (rel_id, picture) = (foreign.rel_id.as_deref()?, foreign.picture.as_deref()?);
        let source = page_part.or_else(|| shape.rel_source())?;
        let part = (*self.embedded.get(&(source, rel_id.to_ascii_lowercase()))?)?;
        let class = compound_class(&part.bytes)?;
        // The shape's replacement is a picture DiaCraft tells by its bytes.
        let kind = picture_kind(&picture.bytes)?;
        // N is the lowest number above every one in use.
        let number = self.largest.saturating_add(1);
        self.largest = number;
        let (object_name, replacement_name) = (format!("Object {number}"), format!("ObjectReplacements/Object {number}"));
        let part_entry = |name: String, media: &str, role: PartRole, bytes: Arc<[u8]>| {
            Arc::new(Part {
                format: Format::Odf,
                name: Arc::from(name),
                media_type: Arc::from(media),
                role,
                manifest: RawAttrs::new(),
                rels: Arc::new(Vec::new()),
                bytes,
            })
        };
        self.entries.push(part_entry(object_name.clone(), OBJECT_MEDIA, PartRole::Embedding, Arc::clone(&part.bytes)));
        self.entries.push(part_entry(replacement_name.clone(), kind.media, PartRole::ObjectReplacement, Arc::clone(&picture.bytes)));
        self.taken.insert(part.name.to_string());
        self.rels.insert(rel_name(source, rel_id));
        // The frame's children, as an `.odg` reader keeps them: the object first, then the replacement picture. The hrefs spell the space raw.
        let href = format!("./{object_name}");
        let image_href = format!("./{replacement_name}");
        let mut links = vec![
            ("xmlns:xlink", XLINK),
            ("xlink:href", href.as_str()),
            ("xlink:type", "simple"),
            ("xlink:show", "embed"),
            ("xlink:actuate", "onLoad"),
        ];
        if let Some(class) = class.as_deref() {
            links.push(("draw:class-id", class));
        }
        let mut image_links = vec![
            ("xmlns:xlink", XLINK),
            ("xlink:href", image_href.as_str()),
            ("xlink:type", "simple"),
            ("xlink:show", "embed"),
            ("xlink:actuate", "onLoad"),
        ];
        image_links.sort_by_key(|(k, _)| *k != "xmlns:xlink");
        let mut copy = shape.clone();
        let slot = copy.ext.make_mut();
        slot.odf.kept.kept.push(0, element("draw:object-ole", &links));
        slot.odf.kept.kept.push(0, element("draw:image", &image_links));
        Some(copy)
    }

    /// The shapes of a page's list (or of a group's), rewritten where one is a carried object: `None` when none changed.
    pub(super) fn shapes(
        &mut self,
        list: &ShapeList,
        page_part: Option<&str>,
        depth: usize,
        work: &mut WriteWork,
    ) -> Result<Option<ShapeList>, WriteError> {
        if depth > MAX_SHAPE_DEPTH {
            return Ok(None);
        }
        let mut changed: Option<Vec<Arc<Shape>>> = None;
        for (at, shape) in list.iter().enumerate() {
            work.charge_steps(1)?;
            let replaced: Option<Arc<Shape>> = if shape.children.is_empty() {
                let made = self.object(shape, page_part).map(Arc::new);
                self.framed.extend(made.as_ref().map(|made| Arc::as_ptr(made).addr()));
                made
            } else {
                match self.shapes(&shape.children, page_part, depth + 1, work)? {
                    Some(children) => {
                        let mut copy = (**shape).clone();
                        copy.children = children;
                        Some(Arc::new(copy))
                    }
                    None => None,
                }
            };
            let Some(new) = replaced else { continue };
            let all = match &mut changed {
                Some(all) => all,
                None => {
                    let mut all: Vec<Arc<Shape>> = Vec::new();
                    all.try_reserve_exact(list.len())
                        .map_err(|_| WriteError::Limit { what: "memory for the shapes of a page", max: list.len() as u64 })?;
                    all.extend(list.iter().cloned());
                    changed.insert(all)
                }
            };
            if let Some(slot) = all.get_mut(at) {
                *slot = new;
            }
        }
        Ok(changed.map(ShapeList::from_vec))
    }
}
