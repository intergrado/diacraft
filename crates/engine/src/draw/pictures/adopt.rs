//! Pictures shared by shapes arriving from another drawing or a stencil.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, Weak};

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Media, Shape, ShapeList};

use super::MAX_DRAWING_MEDIA_BYTES;
use crate::draw::Problem;

/// The drawing's pictures of one length: those not yet hashed, and the others by a keyed hash of their bytes.
#[derive(Default)]
struct SameLength {
    unhashed: Vec<Arc<Media>>,
    hashed: HashMap<u64, Vec<Arc<Media>>>,
}

/// The pictures of the drawing, to give each picture that arrives one of the drawing's own.
pub(crate) struct Pictures {
    /// The drawing's pictures by their length, to find one of the same bytes. A length is hashed only when a picture of it arrives, and an arriving picture is
    /// compared only with those of its hash, not with each of its length.
    held: HashMap<usize, SameLength>,
    hasher: RandomState,
    /// The part names in use, in lower case.
    names: HashSet<String>,
    count: usize,
    bytes: u64,
    /// Each picture of the copy, by its allocation, and the drawing's one for it.
    /// A weak reference keeps the address reserved if a stencil reads one master at a time.
    given: HashMap<usize, (Weak<Media>, Arc<Media>)>,
}

impl Pictures {
    /// The names and bytes already taken in `doc`.
    pub(crate) fn of(doc: &Document) -> Result<Pictures, Problem> {
        let mut out = Pictures { held: HashMap::new(), hasher: RandomState::new(), names: HashSet::new(), count: 0, bytes: 0, given: HashMap::new() };
        for media in super::distinct(doc)? {
            out.count = out.count.saturating_add(1);
            out.bytes = out.bytes.saturating_add(media.bytes.len() as u64);
            out.names.insert(media.part.to_ascii_lowercase());
            out.held.entry(media.bytes.len()).or_default().unhashed.push(media);
        }
        Ok(out)
    }

    /// The drawing's picture of the same bytes as `media`.
    fn same(&mut self, media: &Media) -> Option<Arc<Media>> {
        let list = self.held.get_mut(&media.bytes.len())?;
        for held in list.unhashed.drain(..) {
            list.hashed.entry(self.hasher.hash_one(&held.bytes[..])).or_default().push(held);
        }
        let found = list.hashed.get(&self.hasher.hash_one(&media.bytes[..]))?.iter().find(|held| {
            crate::tally::draw::picture_compared();
            held.bytes == media.bytes
        });
        found.map(Arc::clone)
    }

    /// A stencil's picture. Check its header once, before the drawing takes it.
    pub(crate) fn take_stencil_picture(&mut self, media: &Arc<Media>) -> Result<Arc<Media>, Problem> {
        if !self.given.contains_key(&(Arc::as_ptr(media) as usize)) {
            super::refuse_oversize(&media.bytes)?;
            super::inspect(&media.bytes)?;
        }
        self.take(media)
    }

    fn take(&mut self, media: &Arc<Media>) -> Result<Arc<Media>, Problem> {
        let at = Arc::as_ptr(media) as usize;
        if let Some((_, found)) = self.given.get(&at) {
            return Ok(Arc::clone(found));
        }
        let made = match self.same(media) {
            Some(held) => held,
            None => {
                let total = self.bytes.saturating_add(media.bytes.len() as u64);
                if total > MAX_DRAWING_MEDIA_BYTES {
                    return Err(Problem::failed(format!(
                        "the pictures of a drawing hold at most {} MiB between them, and the new pictures would make more",
                        MAX_DRAWING_MEDIA_BYTES / (1024 * 1024)
                    )));
                }
                let extension = super::extension_of(media);
                let mut n = self.count;
                let part = loop {
                    n = n.checked_add(1).ok_or_else(|| Problem::failed("no picture names are left"))?;
                    let name = format!("media/image{n}.{extension}");
                    if !self.names.contains(&name) {
                        break name;
                    }
                };
                let made = Arc::new(Media {
                    part: Arc::from(part.as_str()),
                    content_type: Arc::clone(&media.content_type),
                    bytes: Arc::clone(&media.bytes),
                });
                self.names.insert(part);
                self.count = self.count.saturating_add(1);
                self.bytes = total;
                self.held.entry(made.bytes.len()).or_default().unhashed.push(Arc::clone(&made));
                made
            }
        };
        self.given.insert(at, (Arc::downgrade(media), Arc::clone(&made)));
        Ok(made)
    }

    /// `shape` and its members showing the drawing's pictures.
    pub(crate) fn shape(&mut self, shape: &Arc<Shape>, depth: usize) -> Result<Arc<Shape>, Problem> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Problem::failed("shapes are nested too deeply"));
        }
        let mut changed: Option<Shape> = None;
        if let Some(foreign) = &shape.foreign
            && let Some(media) = &foreign.picture
        {
            let given = self.take(media)?;
            if !Arc::ptr_eq(&given, media) {
                let mut data = (**foreign).clone();
                data.picture = Some(given);
                changed.get_or_insert_with(|| (**shape).clone()).foreign = Some(Arc::new(data));
            }
        }
        if !shape.children.is_empty() {
            let members = shape.children.iter().map(|m| self.shape(m, depth + 1)).collect::<Result<Vec<_>, _>>()?;
            if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
                changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
            }
        }
        Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
    }
}
