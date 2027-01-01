//! Zero-width elements and kept fields in a paragraph written whole: the part of R10 that needs no bytes of the part.
//!
//! A bookmark, a reference mark (a point or a range's two ends), a soft page break and a field the model holds as plain text keep their bytes in the
//! model, and when their paragraph is written whole the writer puts each back where R10 says. [`mark_name`] and [`field_name`] name the elements it
//! places (a paragraph that holds any other, such as a change mark or an index mark, is refused in words where the writer cannot keep it);
//! [`land`] and [`Mapping`] carry each over by the block's common prefix and suffix (items 3 and 4), and a link by a rule of its own (`links`);
//! [`Spaces`] writes the characters round them (item 6).
//!
//! The work is linear: each block's text is compared once, front and back, and each element is mapped and placed once.
pub(crate) mod links;
mod mapping;
mod spaces;

use std::collections::HashMap;
use std::sync::Arc;

use super::runs::{Kind, agree, of_element};

use diacraft_doc::RawElement;
use diacraft_sort::SharedSort as _;
pub(crate) use mapping::Mapping;
pub(crate) use spaces::Spaces;

/// The words of a refusal for the memory the elements of a retext would hold.
pub(crate) const MEMORY_WORDS: &str = "memory for the zero-width elements of a retext";

/// The bytes of memory counted for each element a retext holds (the element, where it lands, and the note of what it is): charged to the memory a save may hold
/// before the elements are listed.
pub(crate) const ELEMENT_BYTES: u64 = 96;

/// The local names of the text fields a retext keeps whole (the fields of the standard that show their characters only: the model holds the shown text among the paragraph's characters, and
/// for the page number, the page count and the file name, which the reader maps to a `Field` row, also the `Fld` part and its row), in order.
const FIELDS: [&str; 45] = [
    "author-initials",
    "author-name",
    "chapter",
    "character-count",
    "creation-date",
    "creation-time",
    "date",
    "description",
    "editing-cycles",
    "editing-duration",
    "file-name",
    "image-count",
    "initial-creator",
    "keywords",
    "modification-date",
    "modification-time",
    "object-count",
    "page-count",
    "page-number",
    "paragraph-count",
    "print-date",
    "print-time",
    "printed-by",
    "sender-city",
    "sender-company",
    "sender-country",
    "sender-email",
    "sender-fax",
    "sender-firstname",
    "sender-initials",
    "sender-lastname",
    "sender-phone-private",
    "sender-phone-work",
    "sender-position",
    "sender-postal-code",
    "sender-state-or-province",
    "sender-street",
    "sender-title",
    "subject",
    "table-count",
    "template-name",
    "time",
    "title",
    "user-defined",
    "word-count",
];

/// The fields of the standard that the reader maps to a field of the model (a page number, a page count, a file name, and a date or a time
/// that is not fixed): only these can be the file's element of a field the model holds.
const MODEL_FIELDS: [&str; 5] = ["date", "file-name", "page-count", "page-number", "time"];

/// The words of a block whose new side holds no paragraph and with no paragraph the plan keeps to take its elements.
const WORDS_NOWHERE: &str = "a text edit that takes every paragraph out and keeps none, with a zero-width element in one of them";

/// A zero-width element, a kept field or one end of a link of the file: where its element or its tag is, where it stood in its paragraph, and what it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Zero {
    /// The whole element, from its `<` to after its `>` (or its end tag): copied byte for byte wherever it is put.
    pub bytes: (usize, usize),
    /// The offset of the character it stands before, in the paragraph's characters as the reader counts them (a mark between two spaces that collapse is
    /// after the space; one after the last character is at the paragraph's length). After a land: the offset in the paragraph it lands in.
    pub at: usize,
    /// For a field: how many characters it shows (what the model holds of it); 0 for a mark and for a field that shows none.
    pub len: usize,
    /// The local name of a field, as the note names it; `None` for a mark.
    pub field: Option<&'static str>,
    /// The namespace scope of the paragraph the element stood in: what a prefix in its bytes is bound to.
    pub scope: u32,
    /// The order of the element in the text of the shape (by paragraph, then by place): elements at one offset are written in this order.
    pub seq: usize,
    /// A soft page break that stood **between paragraphs** (R10 item 1: an anchor at the start of the paragraph after it): its `bytes` begin where the white space
    /// before it does, and when it lands on a paragraph's start it is written between the paragraphs, or at the start of the paragraph's list item (item 5); where it
    /// lands inside a paragraph, or at the end of one, it is written there as a mark is, from the element's own start.
    pub between: bool,
    /// For a field the model holds as a field (a `fld` and its row) whose characters a refresh changed: the characters it shows now. Its element is written again
    /// around them, its start and end tags as the file had them, and `len` is their count (a field never loses its element in a save). `None` for
    /// every other element, which is written as its bytes.
    pub shown: Option<String>,
    /// For the start tag or the end tag of a link, whose `bytes` are the tag's: which link it is of. `None` for every other element.
    pub link: Option<links::LinkEnd>,
    /// For a tag of a link that the file has no more and the drawing has: the element that the drawing has kept, which the tag is made of. It has no `bytes`.
    pub back: Option<Arc<RawElement>>,
}

/// Where an element goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Target {
    /// The paragraph of the model with this number, at the element's `at`.
    New(usize),
    /// The start of the paragraph of the file with this number, which the plan keeps (or edits in place): the paragraph's own bytes stay, and the element is put
    /// in at the start.
    Start(usize),
    /// The end of the paragraph of the file with this number.
    End(usize),
}

/// An element and where it lands.
#[derive(Clone, Debug)]
pub(crate) struct Landed {
    pub target: Target,
    pub zero: Zero,
}

/// What the check of the bytes made expects of the zero-width elements and fields of a paragraph a retext wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expect {
    /// A paragraph written whole or put in, by its number in the model: the elements it holds are these, each as the offset it stands at and its bytes, in
    /// order, and no other (an empty list is a paragraph that holds none).
    Exact { index: usize, items: Vec<(usize, String)> },
    /// A paragraph kept or edited in place: the elements put in at its start and at its end (the bytes of each, in order). Its own stay where they are.
    Edges { index: usize, start: Vec<String>, end: Vec<String> },
    /// The paragraphs checked are those of the `draw:image` of the frame that is the `nth` of it, the one the words were written into (`picture_words`).
    Image { nth: usize },
}

/// What a block of the plan is, as texts: the paragraphs of the file it takes out or rewrites, and those of the model it puts in or rewrites, each with its
/// number and its characters, and the paragraphs the plan keeps just before and just after it (by the file's number).
pub(crate) struct Block<'a> {
    pub old: &'a [(usize, &'a str)],
    pub new: &'a [(usize, &'a str)],
    /// The fields the model held in each paragraph of `old`, and holds in each of `new`, in the same order (a paragraph past the end of a list holds none): see
    /// [`FieldAt`].
    pub old_fields: &'a [&'a [FieldAt]],
    pub new_fields: &'a [&'a [FieldAt]],
    pub before: Option<usize>,
    pub after: Option<usize>,
}

/// A field the model holds in a paragraph (a `fld`, whose shown characters are among the paragraph's): its first character's offset and how many characters it
/// shows, as the reader counts them, and the bytes of those characters in the paragraph's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FieldAt {
    pub at: usize,
    pub len: usize,
    pub bytes: (usize, usize),
    /// The `IX` of the row of the `Field` section that the field shows: no part of what two fields are the same by, which is their kind.
    pub ix: u32,
    pub kind: Kind,
}

/// Where a field element of the file goes in the new text of a block.
enum Place {
    /// It is kept, its characters at this offset.
    Kept(usize),
    /// Its characters changed, or it is a field of the model and the drawing has no field of its kind where they go.
    Out,
    /// It is a field the model held as plain text, and the drawing has a field where its characters go, at this offset.
    Replaced(usize),
}

/// Where a paragraph of a block starts in the block's text, and how many characters it has.
type Start = (usize, usize);

/// The local name of a zero-width element R10 places (a point or the two ends of a range of bookmarks and of reference marks, and a soft page break), as the
/// writer knows it: `None` for any other.
pub(crate) fn mark_name(local: &str) -> Option<&'static str> {
    Some(match local {
        "bookmark" => "bookmark",
        "bookmark-start" => "bookmark-start",
        "bookmark-end" => "bookmark-end",
        "reference-mark" => "reference-mark",
        "reference-mark-start" => "reference-mark-start",
        "reference-mark-end" => "reference-mark-end",
        "soft-page-break" => "soft-page-break",
        _ => return None,
    })
}

/// The local name of a text field the model holds as plain text, as the writer knows it: `None` for any other element.
pub(crate) fn field_name(local: &str) -> Option<&'static str> {
    FIELDS.binary_search(&local).ok().and_then(|at| FIELDS.get(at)).copied()
}

/// Whether characters a field shows can be written inside its element as plain text and read back as themselves: no white space that the collapsing of a
/// paragraph would change (a tab, a line feed, a space at either end or two in a row) and no character a part cannot hold.
fn plain_field_text(shown: &str) -> bool {
    !shown.is_empty()
        && !shown.starts_with(' ')
        && !shown.ends_with(' ')
        && !shown.contains("  ")
        && !shown.chars().any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
}

/// Carries the elements of the old paragraphs of one block over to where the new text has them (R10 item 3 and 4), adding them to `landed` in the
/// order they stood in, and the names of the fields whose characters changed (written as the new characters, without the element) to `plain`. `steps`
/// counts the characters compared. `Err` in words for what is not placed.
///
/// An element's offset in the model's text (as the reader counts) goes to the paragraph the new text has there, or, when the new side holds no
/// paragraph, to the start of the next paragraph the plan keeps, or the end of the last; a field is kept when its characters lie wholly in the prefix
/// or the suffix. **A field the model holds as a field** (a `fld`: a page number, a page count, a file name, a date or a time that is not fixed)
/// is kept only where the drawing has a field of its kind: where it has none, its letters are written and the element goes. A field the model holds as plain
/// text goes too where the drawing has a field in its letters. A field of the model whose characters a
/// refresh changed, or that moved, keeps its element, written again around the characters at its new place: the fields of a block that are not kept and
/// the model's fields no kept field lands on are paired in order when there are as many of each and their kinds agree, and anything else is R10 item 4's
/// plain text (with its note when the characters changed).
/// Gives how many links are left out because their words are nowhere in the new text ([`links::land_links`]).
pub(crate) fn land(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    steps: &mut u64,
    landed: &mut Vec<Landed>,
    plain: &mut Vec<&'static str>,
) -> Result<usize, &'static str> {
    land_but_links(block, anchors, steps, landed, plain)?;
    links::land_links(block, anchors, steps, landed)
}

/// [`land`], but for the links, whose places in the new text whoever calls it knows.
pub(crate) fn land_but_links(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    steps: &mut u64,
    landed: &mut Vec<Landed>,
    plain: &mut Vec<&'static str>,
) -> Result<(), &'static str> {
    let old: Vec<&str> = block.old.iter().map(|(_, s)| *s).collect();
    let new: Vec<&str> = block.new.iter().map(|(_, s)| *s).collect();
    let map = Mapping::of(&old, &new);
    *steps = steps.saturating_add(map.old_len as u64).saturating_add(map.new_len as u64);
    let starts = |parts: &[&str]| -> Result<Vec<(usize, usize)>, &'static str> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        out.try_reserve(parts.len()).map_err(|_| MEMORY_WORDS)?;
        let mut at = 0usize;
        for s in parts {
            let len = s.chars().count();
            out.push((at, len));
            at = at.saturating_add(len).saturating_add(1);
        }
        Ok(out)
    };
    let (old_at, new_at) = (starts(&old)?, starts(&new)?);
    let paired = pair_refreshed(block, anchors, &map, (&old_at, &new_at), steps)?;
    land_block(block, anchors, &map, (&old_at, &new_at), &paired, steps, (landed, plain))
}

/// Carries the elements of one block's old paragraphs over to the new side, in the order they stood in, but for the ends of links.
fn land_block(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    map: &Mapping,
    (old_at, new_at): (&[Start], &[Start]),
    paired: &Option<Vec<(usize, FieldAt)>>,
    steps: &mut u64,
    (landed, plain): (&mut Vec<Landed>, &mut Vec<&'static str>),
) -> Result<(), &'static str> {
    let mut changed = 0usize;
    for (k, ((index, _), (start, len))) in block.old.iter().zip(old_at).enumerate() {
        let Some(zeros) = anchors.get(index) else { continue };
        for z in zeros.iter().filter(|z| z.link.is_none()) {
            *steps = steps.saturating_add(1);
            let x = start.saturating_add(z.at.min(*len));
            let y = if z.field.is_some() && z.len > 0 {
                match kept_place(block, map, new_at, (k, z), x) {
                    Place::Kept(y) => y,
                    Place::Replaced(_) => continue,
                    Place::Out => {
                        let mine = changed;
                        changed = changed.saturating_add(1);
                        // A field the model holds still, whose characters a refresh changed or that moved: its element is written again around the characters,
                        // where the model has them.
                        if let Some(Some((paragraph, field))) = paired.as_ref().map(|p| p.get(mine).copied())
                            && let (Some((target, _)), Some(text)) =
                                (block.new.get(paragraph), block.new.get(paragraph).and_then(|(_, t)| t.get(field.bytes.0..field.bytes.1)))
                        {
                            landed.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                            let mut zero = z.clone();
                            zero.at = field.at;
                            zero.len = field.len;
                            zero.shown = Some(text.to_owned());
                            landed.push(Landed { target: Target::New(*target), zero });
                            continue;
                        }
                        // The characters stay as the new text has them and the element goes, with a note when they changed (unless the text went with its
                        // paragraph).
                        if let Some(name) = z.field.filter(|_| !block.new.is_empty() && map.kept(x, z.len).is_none()) {
                            plain.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                            plain.push(name);
                        }
                        continue;
                    }
                }
            } else {
                map.map(x)
            };
            landed.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            let mut zero = z.clone();
            if block.new.is_empty() {
                let target = match (block.after, block.before) {
                    (Some(after), _) => Target::Start(after),
                    (None, Some(before)) => Target::End(before),
                    (None, None) => return Err(WORDS_NOWHERE),
                };
                zero.at = 0;
                landed.push(Landed { target, zero });
            } else {
                let at = new_at.partition_point(|(s, _)| *s <= y).saturating_sub(1);
                let ((index, _), (s, _)) = block.new.get(at).zip(new_at.get(at)).ok_or(WORDS_NOWHERE)?;
                zero.at = y.saturating_sub(*s);
                landed.push(Landed { target: Target::New(*index), zero });
            }
        }
    }
    Ok(())
}

/// The field of `fields` that begins at the character `at`.
fn field_at<'a>(fields: Option<&&'a [FieldAt]>, at: usize) -> Option<&'a FieldAt> {
    let fields = fields.copied().unwrap_or_default();
    fields.binary_search_by_key(&at, |field| field.at).ok().and_then(|found| fields.get(found))
}

/// The field the model held where the element `z` of the paragraph `k` of the block stands: none for one the model held as plain text.
fn held<'a>(block: &Block<'a>, k: usize, z: &Zero) -> Option<&'a FieldAt> {
    field_at(block.old_fields.get(k), z.at).filter(|was| was.len == z.len)
}

/// Whether a field of `fields` shows any of the `len` characters from `at`.
fn takes(fields: Option<&&[FieldAt]>, at: usize, len: usize) -> bool {
    let fields = fields.copied().unwrap_or_default();
    let first = fields.partition_point(|field| field.at.saturating_add(field.len) <= at);
    fields.get(first).is_some_and(|field| field.at < at.saturating_add(len))
}

/// Where the field element `z` of the paragraph `k` of the block, at `x` of the old text, goes in the new text.
fn kept_place(block: &Block<'_>, map: &Mapping, new_at: &[Start], (k, z): (usize, &Zero), x: usize) -> Place {
    let Some(y) = map.kept(x, z.len) else { return Place::Out };
    let paragraph = new_at.partition_point(|(s, _)| *s <= y).saturating_sub(1);
    let offset = y.saturating_sub(new_at.get(paragraph).map_or(0, |(start, _)| *start));
    let fields = block.new_fields.get(paragraph);
    match held(block, k, z) {
        Some(was) if field_at(fields, offset).is_some_and(|now| now.len == z.len && agree(now.kind, was.kind)) => Place::Kept(y),
        Some(_) => Place::Out,
        None if takes(fields, offset, z.len) => Place::Replaced(y),
        None => Place::Kept(y),
    }
}

/// The fields of the file that the block does not keep where they were, each with the field of the model it is (the paragraph's place in `block.new` and the field),
/// or `None` when they are not the model's fields one for one. The model's fields of the new side that a kept field lands on, or that took the letters of a plain
/// one, are spoken for, and a field that no element says is none's; the others are taken in order, and only when there are as many of each, every field that is not kept is of a kind the model holds as a
/// field ([`MODEL_FIELDS`]) and of the kind of the one it takes, and that one shows characters a field can hold as text ([`plain_field_text`]): that is a refresh
/// or a move, which changes what a field shows or where it stands and nothing else. Anything else (a field taken out, another put in, a retyped fixed field) is
/// written as R10 item 4 says.
fn pair_refreshed(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    map: &Mapping,
    (old_at, new_at): (&[Start], &[Start]),
    steps: &mut u64,
) -> Result<Option<Vec<(usize, FieldAt)>>, &'static str> {
    if block.new_fields.iter().all(|f| f.is_empty()) {
        return Ok(None);
    }
    // The places of the new text that are spoken for, and the kind of each field that is not kept, which must be one the model holds.
    let mut kept_at: Vec<usize> = Vec::new();
    let mut changed: Vec<Kind> = Vec::new();
    for (k, ((index, _), (start, len))) in block.old.iter().zip(old_at).enumerate() {
        let Some(zeros) = anchors.get(index) else { continue };
        for z in zeros.iter().filter(|z| z.field.is_some() && z.len > 0) {
            *steps = steps.saturating_add(1);
            let x = start.saturating_add(z.at.min(*len));
            match kept_place(block, map, new_at, (k, z), x) {
                Place::Kept(y) | Place::Replaced(y) => {
                    kept_at.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                    kept_at.push(y);
                }
                Place::Out => {
                    // A field the model held as plain text pairs with nothing, and nor does any other field of the block.
                    let of_the_model = z.field.filter(|name| MODEL_FIELDS.contains(name) && held(block, k, z).is_some());
                    let Some(name) = of_the_model else { return Ok(None) };
                    changed.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                    changed.push(of_element(name));
                }
            }
        }
    }
    if changed.is_empty() {
        return Ok(None);
    }
    kept_at.sort_unstable();
    let mut free: Vec<(usize, FieldAt)> = Vec::new();
    for (k, ((_, text), (start, _))) in block.new.iter().zip(new_at).enumerate() {
        for field in block.new_fields.get(k).copied().unwrap_or_default() {
            *steps = steps.saturating_add(1);
            if field.kind == Some("") || kept_at.binary_search(&start.saturating_add(field.at)).is_ok() {
                continue;
            }
            if !text.get(field.bytes.0..field.bytes.1).is_some_and(plain_field_text) {
                return Ok(None);
            }
            free.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            free.push((k, *field));
        }
    }
    let same_kinds = free.len() == changed.len() && free.iter().zip(&changed).all(|((_, field), kind)| agree(field.kind, *kind));
    Ok(same_kinds.then_some(free))
}

/// Puts the elements that land in one paragraph in order and apart from what they cover (R10 item 4 and 5): by offset, in the order they stood in where they are at
/// one, and none inside the characters of a field before it (an element that maps inside a field's characters goes to the field's end). Returns the first offset
/// that does not lie within the paragraph (`total`), if there is one.
pub(crate) fn arrange(zeros: &mut [Zero], total: usize) -> Option<usize> {
    zeros.shared_sort_by_key(|z| (z.at, z.seq));
    links::order_ends(zeros);
    let mut floor = 0usize;
    let mut past = None;
    for z in zeros.iter_mut() {
        z.at = z.at.max(floor);
        if z.at.saturating_add(z.len) > total {
            past = Some(z.at);
        }
        floor = z.at.saturating_add(z.len);
    }
    past
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/tests.rs"]
mod tests;
