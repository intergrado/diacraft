//! The pictures of the drawing that a paste, or the masters of a stencil, give their arriving pictures: each the drawing's own picture of the same bytes, where that one
//! may stand for it, else a picture added under a part name no picture of the drawing has.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, Weak};

use diacraft_doc::standin::StandIns;
use diacraft_doc::{Document, Ext, MAX_SHAPE_DEPTH, Media, Shape, ShapeList};

use super::with_one_more;
use crate::draw::Problem;
use crate::draw::pictures::{self, MAX_DRAWING_MEDIA_BYTES};

/// The most pictures of the same bytes that are asked whether they may stand for one: a drawing has more than a handful only where as many came with PNGs of their own,
/// and to ask all of them would make the search quadratic.
const MOST_ALIKE: usize = 8;

/// The pictures of the drawing, to give each picture that arrives one of the drawing's own: those of a paste, and those of the masters a stencil's file brings.
pub(crate) struct Pictures {
    /// The drawing's pictures by their length, to find one of the same bytes. A length is hashed only when a picture of it arrives, and an arriving picture is
    /// compared only with those of its hash, not with each of its length.
    held: HashMap<usize, SameLength>,
    hasher: RandomState,
    /// The part names in use, in lower case.
    names: HashSet<String>,
    count: usize,
    bytes: u64,
    /// Each picture of the copy, by its allocation, and the drawing's one for it. The allocation is held by a weak pointer, so that no other picture is at its address
    /// while it is named here, and its bytes are not kept.
    given: HashMap<usize, (Weak<Media>, Arc<Media>)>,
    /// The stand-ins of the drawing's pictures, and of those made here for a picture that came with a PNG a file held.
    beside: StandIns,
    /// The stand-ins that the arriving pictures come with ([`Pictures::bringing`]).
    arriving: StandIns,
}

/// The drawing's pictures of one length: those not yet hashed, and the others by a keyed hash of their bytes.
#[derive(Default)]
struct SameLength {
    unhashed: Vec<Arc<Media>>,
    hashed: HashMap<u64, Vec<Arc<Media>>>,
}

/// What becomes of what a picture says of the file it came from when it is given the drawing's own: the relationship it names, and what an `.odg` or `.diacraft` keeps of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileTies {
    /// It stays: the shape is the drawing's own, or a copy that was cleaned when it was made. An object that shows a picture is found by its relationship.
    Kept,
    /// It goes: the file the drawing is saved to gives the picture a relationship of its own.
    TakenOut,
}

impl Pictures {
    pub(crate) fn of(doc: &Document) -> Result<Pictures, Problem> {
        let mut out = Pictures {
            held: HashMap::new(),
            hasher: RandomState::new(),
            names: HashSet::new(),
            count: 0,
            bytes: 0,
            given: HashMap::new(),
            beside: doc.stand_ins.clone(),
            arriving: StandIns::default(),
        };
        for media in pictures::distinct(doc)? {
            out.count = out.count.saturating_add(1);
            out.bytes = out.bytes.saturating_add(media.bytes.len() as u64);
            out.names.insert(media.part.to_ascii_lowercase());
            out.held.entry(media.bytes.len()).or_default().unhashed.push(media);
        }
        Ok(out)
    }

    /// Tells the stand-ins that the pictures taken from here on come with.
    pub(crate) fn bringing(&mut self, from: &StandIns) {
        self.arriving = from.clone();
    }

    /// The drawing's picture of the same bytes as `media` that may stand for it, and the hash of those bytes when the drawing has a picture of their length.
    fn same(&mut self, media: &Arc<Media>) -> (Option<Arc<Media>>, Option<u64>) {
        let Some(list) = self.held.get_mut(&media.bytes.len()) else { return (None, None) };
        for held in list.unhashed.drain(..) {
            crate::tally::draw::picture_hashed();
            let alike = list.hashed.entry(self.hasher.hash_one(&held.bytes[..])).or_default();
            let mut equal = alike.iter().filter(|other| other.bytes == held.bytes).take(MOST_ALIKE);
            let first = Arc::clone(equal.find(|other| shows_alike(other, &self.beside, &held, &self.beside)).unwrap_or(&held));
            self.given.insert(Arc::as_ptr(&held) as usize, (Arc::downgrade(&held), first));
            alike.push(held);
        }
        crate::tally::draw::picture_hashed();
        let hash = self.hasher.hash_one(&media.bytes[..]);
        let found = list.hashed.get(&hash).and_then(|alike| {
            let equal = alike.iter().filter(|held| {
                crate::tally::draw::picture_compared();
                held.bytes == media.bytes
            });
            equal.take(MOST_ALIKE).find(|held| shows_alike(held, &self.beside, media, &self.arriving))
        });
        (found.map(Arc::clone), Some(hash))
    }

    /// The drawing's picture for `media`, when it was found or made before.
    pub(crate) fn known(&self, media: &Arc<Media>) -> Option<Arc<Media>> {
        self.given.get(&(Arc::as_ptr(media) as usize)).map(|(_, held)| Arc::clone(held))
    }

    /// Whether `a` and `b`, pictures of the drawing or of the copy, hold the same bytes. The bytes of each picture are read once, however often it is asked about.
    pub(crate) fn are_one(&mut self, a: &Arc<Media>, b: &Arc<Media>) -> bool {
        if Arc::ptr_eq(a, b) || Arc::ptr_eq(&a.bytes, &b.bytes) {
            return true;
        }
        if a.bytes.len() != b.bytes.len() {
            return false;
        }
        let mut own = |media: &Arc<Media>| {
            if let Some(known) = self.known(media) {
                return Some(known);
            }
            let (found, _) = self.same(media);
            self.known(media).or(found)
        };
        matches!((own(a), own(b)), (Some(a), Some(b)) if Arc::ptr_eq(&a, &b))
    }

    fn take(&mut self, media: &Arc<Media>) -> Result<Arc<Media>, Problem> {
        if let Some(found) = self.known(media) {
            return Ok(found);
        }
        let made = match self.same(media) {
            (Some(held), _) => held,
            (None, hash) => {
                let Some(total) = with_one_more(self.bytes, media.bytes.len()) else {
                    return Err(Problem::failed(format!(
                        "the pictures of a drawing hold at most {} MiB between them, and the pictures brought in would make more",
                        MAX_DRAWING_MEDIA_BYTES / (1024 * 1024)
                    )));
                };
                let extension = pictures::extension_of(media);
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
                if let Some(png) = self.arriving.png(media).filter(|_| self.arriving.from_file(media)) {
                    self.beside.insert(Arc::clone(&made), Arc::clone(png), true);
                }
                self.names.insert(part);
                self.count = self.count.saturating_add(1);
                self.bytes = total;
                let alike = self.held.entry(made.bytes.len()).or_default();
                match hash {
                    Some(hash) => {
                        alike.hashed.entry(hash).or_default().push(Arc::clone(&made));
                        self.given.insert(Arc::as_ptr(&made) as usize, (Arc::downgrade(&made), Arc::clone(&made)));
                    }
                    None => alike.unhashed.push(Arc::clone(&made)),
                }
                made
            }
        };
        self.given.insert(Arc::as_ptr(media) as usize, (Arc::downgrade(media), Arc::clone(&made)));
        Ok(made)
    }

    /// Gives `into`, the stand-ins of the drawing, those that `from` has for the pictures that arrived, for the drawing's own picture of each.
    pub(crate) fn carry_stand_ins(&self, from: &StandIns, into: &mut StandIns) {
        if from.is_empty() {
            return;
        }
        for (arriving, own) in self.given.values() {
            if let Some(arriving) = arriving.upgrade() {
                into.take_from(own, from, &arriving);
            }
        }
    }

    /// `shape` and its members showing the drawing's pictures, with `ties` for what each picture says of the file it came from.
    pub(crate) fn shape(&mut self, shape: &Arc<Shape>, ties: FileTies, depth: usize) -> Result<Arc<Shape>, Problem> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Problem::failed("shapes are nested too deeply"));
        }
        let mut changed: Option<Shape> = None;
        if let Some(foreign) = &shape.foreign
            && let Some(media) = &foreign.picture
        {
            let given = self.take(media)?;
            let cut = ties == FileTies::TakenOut && (foreign.rel_id.is_some() || foreign.ext.get().is_some() || shape.rel_source().is_some());
            if cut || !Arc::ptr_eq(&given, media) {
                let mut data = (**foreign).clone();
                data.picture = Some(given);
                if cut {
                    data.rel_id = None;
                    data.ext = Ext::default();
                }
                let copy = changed.get_or_insert_with(|| (**shape).clone());
                copy.foreign = Some(Arc::new(data));
                if cut {
                    copy.tidy_rel_source();
                }
            }
        }
        if !shape.children.is_empty() {
            let members = shape.children.iter().map(|m| self.shape(m, ties, depth + 1)).collect::<Result<Vec<_>, _>>()?;
            if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
                changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
            }
        }
        Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
    }
}

/// Whether `own`, a picture of the drawing with the bytes of `other`, may be the drawing's picture for it. A PNG that a file held beside `other` is never given to a
/// picture that shows another, so that what the drawing shows stays as it is.
fn shows_alike(own: &Arc<Media>, of_own: &StandIns, other: &Arc<Media>, of_other: &StandIns) -> bool {
    !of_other.from_file(other) || (of_own.from_file(own) && of_own.png(own).map(|png| &png.bytes) == of_other.png(other).map(|png| &png.bytes))
}
