//! The children of a shape's element that no field reads: kept in place, and the element of an outline that many shapes have once for all of them.

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Passthrough, RawNode};

use super::{Keep, beside_text};
use crate::error::OdgError;
use crate::ext::words_image::{self, ShownWords};
use crate::read::Reader;
use crate::read::elements::shapes::{Shared, element_cost, kept_word, raw_element_in};
use crate::read::elements::{alt, text};
use crate::read::values::names::{Names, Ns};

use std::sync::Arc;

/// The items of a list of nodes that a shape has of its own, where the one node in it was another shape's too.
const LIST: usize = 3;

/// The image that comes first for the words though another is shown, with what that one held.
pub(super) type WordsFirst<'t> = Option<(&'t El, ShownWords)>;

/// Keeps the children of `el` it did not read in `passthrough`, each counted by kind: for a shape, all but its text; for a frame, all but
/// the child it shows (a second picture or text box, or text outside a text box, is kept too). Those of `among`, in order, are the text's own ([`beside_text`]). Those of `same_words` are images that
/// held the shape's words, which are marked with the fingerprint of those words, `held` (`words_image`). `first` is of the image that comes first for the words though another is shown.
///
/// **A frame's kept child says which side of the child it shows it stood on**: its `after` is 0 for a child before the shown one and 1 for a child after it (the one child the
/// frame shows is the one typed child it has), so that a writer that puts the frame's picture back writes the images in the order the file had them. A frame of two PNGs shows the first and
/// keeps the second, and a writer that wrote the kept one first would give the frame the other picture on its next read.
///
/// **The element of an outline is held once for the shapes of one drawing that have the same** ([`Shared::outline`]): a drawing of thousands of symbols has a few outlines, and each one's text may be long.
/// A repeat costs nothing, and a shape that keeps more beside it has a list of its own, which it pays for.
pub(super) fn keep_children<'t>(
    r: &mut Reader,
    shared: &mut Shared,
    (names, el): (&mut Names<'t>, &'t El),
    passthrough: &mut Passthrough,
    keep: Keep<'t>,
    alt: &alt::Alt<'t>,
    (among, same_words, held, first): (&[&'t El], &[&'t El], &str, WordsFirst<'t>),
) -> Result<(), OdgError> {
    if matches!(keep, Keep::Members) {
        return Ok(());
    }
    let mut after = 0u32;
    let mut among = among.iter().peekable();
    // (In the order of the children, as `among` is: a search for each child would grow with the square of the images.)
    let mut same_words = same_words.iter().peekable();
    let mut of_another = false;
    for node in &el.children {
        match node {
            Node::El(child) => {
                let mark = names.enter(child);
                let held_words = same_words.next_if(|image| std::ptr::eq(**image, child)).is_some();
                let own_text = matches!(keep, Keep::NotText { .. }) && text::is_text(names, child);
                let skip = alt.took(child)
                    || among.next_if(|taken| std::ptr::eq(**taken, child)).is_some()
                    || match keep {
                        Keep::NotText { empty } => own_text && !(empty && !beside_text::is_bare(names, child)),
                        Keep::AllBut(shown) => shown.is_some_and(|s| std::ptr::eq(s, child)),
                        Keep::Members => true,
                    };
                if !skip {
                    r.keep(if own_text { "empty_text_markup" } else { kept_word(names, child, matches!(keep, Keep::AllBut(_))) });
                    if passthrough.is_empty() && after == 0 && is_plain_outline(names, child) {
                        (*passthrough, of_another) = outline(r, shared, names, child)?;
                    } else {
                        r.take_items(element_cost(child).saturating_add(if std::mem::take(&mut of_another) { LIST } else { 0 }))?;
                        let mut made = raw_element_in(r, names, child)?;
                        words_image::mark_same_words(&mut made, held_words.then_some(held));
                        words_image::mark_words_first(&mut made, first.filter(|(image, _)| std::ptr::eq(*image, child)).map(|(_, shown)| shown));
                        passthrough.push(after, RawNode::Element(made));
                    }
                } else if matches!(keep, Keep::AllBut(Some(_))) {
                    after = 1;
                }
                names.leave(mark);
            }
            Node::Text(t) | Node::CData(t) if !t.bytes().all(|b| b.is_ascii_whitespace()) => {
                r.keep("shape_text_node");
                r.take_items(1usize.saturating_add(if std::mem::take(&mut of_another) { LIST } else { 0 }))?;
                r.take_bytes(t.len())?;
                passthrough.push(after, RawNode::Text(Arc::from(t.as_str())));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Whether `el` is the element of a custom shape's outline that is the same wherever it stands: nothing is in it, no prefix is declared for it alone, and it names no style, which each part notes for itself.
fn is_plain_outline(names: &Names<'_>, el: &El) -> bool {
    el.children.is_empty()
        && !names.has_locals()
        && names.is(el, Ns::Draw, "enhanced-geometry")
        && !el.attrs.iter().any(|(name, _)| name.ends_with("style-name"))
}

/// The list that holds the element `el` of an outline alone, and whether it is another shape's: the first shape that has it pays for it.
fn outline(r: &mut Reader, shared: &mut Shared, names: &Names<'_>, el: &El) -> Result<(Passthrough, bool), OdgError> {
    let key = shared.outline_key(el);
    if let Some(kept) = shared.outline(key, el) {
        return Ok((kept, true));
    }
    let items = element_cost(el);
    r.take_items(items)?;
    let mut kept = Passthrough::new();
    kept.push(0, RawNode::Element(raw_element_in(r, names, el)?));
    shared.keep_outline(r, key, (&kept, items));
    Ok((kept, false))
}
