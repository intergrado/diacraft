//! A detail as it goes into the file: with the ids and the references of the new file, and without what was left out of it.

use std::borrow::Cow;

use diacraft_container::xml::{El, Node};

use super::detail::What;
use super::inner::{Leads, Word, is_of_model};
use super::piece::Piece;
use super::plan::Plan;
use super::settle::Answer;
use crate::model::Measure;
use crate::names::declared;

/// A detail as it goes into the file.
pub(in crate::write) enum Built<'a> {
    /// The name and the value of an attribute, and the prefixes that the value may count on, each with what it stands for.
    Attribute {
        name: &'static str,
        value: Cow<'a, str>,
        needs: &'a [(&'a str, &'a str)],
    },
    Child(El),
}

/// A walk through one detail that writes it anew.
struct Walk<'p, 'q, 'a> {
    one: &'p Piece<'p, 'a>,
    /// The prefixes that the elements round it in the detail declare. One of the root's means something else among them.
    declared: Vec<&'a str>,
    /// The number of the element that comes next.
    next: usize,
    prefix: Prefix<'q>,
    /// Whether a word needs a prefix and there is none.
    lacks_prefix: bool,
}

/// Gives a prefix that the root declares for a namespace. `None` when it has no more.
type Prefix<'p> = &'p mut dyn FnMut(&str) -> Option<String>;

impl<'a> Plan<'_, 'a> {
    /// How large the detail with the number `piece` is, as the entry has it, and what it costs to look at it.
    pub(in crate::write) fn size(&self, piece: usize) -> (Measure, usize) {
        self.pieces.get(piece).map(|one| (one.detail.size, one.detail.cost)).unwrap_or_default()
    }

    /// The detail with the number `piece`. `None` when a word in it needs a prefix and `prefix` has none.
    pub(in crate::write) fn build(&self, piece: usize, prefix: Prefix<'_>) -> Option<Built<'_>> {
        let one = self.pieces.get(piece)?;
        let mut walk = Walk { one, declared: Vec::new(), next: 0, prefix, lacks_prefix: false };
        let built = match one.detail.what {
            What::Attribute { name, value, .. } => {
                let value = match (one.says, one.detail.words_of(None).next()) {
                    (Some(says), _) => Cow::Borrowed(says),
                    (None, Some((number, word))) => self.value(&mut walk, number, word, value),
                    (None, None) => Cow::Borrowed(value),
                };
                Built::Attribute { name, value, needs: &one.detail.needs }
            }
            What::Child { el, .. } => {
                let mut built = self.child(&mut walk, el)?;
                self.add_ports(piece, &mut built);
                Built::Child(built)
            }
        };
        (!walk.lacks_prefix).then_some(built)
    }

    /// What the word with the number `number` of a detail says in the file, which is `raw` in the entry.
    fn value(&self, walk: &mut Walk<'_, '_, 'a>, number: usize, word: &Word<'a>, raw: &'a str) -> Cow<'a, str> {
        match (word.leads, self.words.get(walk.one.words.saturating_add(number))) {
            (Leads::Type, _) => Cow::Owned(format!("bpmn:{}", word.says)),
            (_, Some(Answer::To(target))) => Cow::Owned(target.id.as_ref().to_owned()),
            // The file would take it for a name of its own.
            (Leads::Open { space: Some(space), .. }, _) => match (walk.prefix)(space).filter(|prefix| !walk.declared.contains(&prefix.as_str())) {
                Some(prefix) => Cow::Owned(format!("{prefix}:{}", word.says)),
                None => {
                    walk.lacks_prefix = true;
                    Cow::Borrowed(raw)
                }
            },
            _ => Cow::Borrowed(raw),
        }
    }

    /// The element `el`, the next of the detail that `walk` goes through, with all it holds. `None` when it is not in the file. It is no deeper than a detail may be, which bounds the calls.
    fn child(&self, walk: &mut Walk<'_, '_, 'a>, el: &'a El) -> Option<El> {
        let (one, number) = (walk.one, walk.next);
        let inner = one.detail.walk.inner.get(number)?;
        let Some(state) = self.inner.get(one.inner.saturating_add(number)).filter(|state| !state.is_out) else {
            walk.next = inner.end;
            return None;
        };
        walk.next = number.saturating_add(1);
        let outside = walk.declared.len();
        walk.declared.extend(el.attrs.iter().filter_map(|(name, _)| declared(name)));
        let mut attrs = Vec::with_capacity(el.attrs.len());
        for (name, value) in &el.attrs {
            let word = one.detail.words_of(Some(number)).find(|(_, word)| word.attribute == Some(name.as_str()));
            let value = match (word, &state.id) {
                (Some((at, _)), _) if self.words.get(one.words.saturating_add(at)) == Some(&Answer::Nowhere) => continue,
                (Some((at, word)), _) => self.value(walk, at, word, value),
                (None, Some(id)) if name == "id" => Cow::Owned(id.as_ref().to_owned()),
                (None, _) => Cow::Borrowed(value.as_str()),
            };
            attrs.push((name.clone(), value.into_owned()));
        }
        // An element that names another holds nothing but that.
        let own = one.detail.words_of(Some(number)).find(|(_, word)| word.attribute.is_none());
        let children = match own.and_then(|(at, _)| to(self.words.get(one.words.saturating_add(at))?)) {
            Some(id) => vec![Node::Text(id)],
            None => self.children(walk, el),
        };
        walk.declared.truncate(outside);
        Some(El { name: el.name.clone(), attrs, children })
    }

    fn children(&self, walk: &mut Walk<'_, '_, 'a>, el: &'a El) -> Vec<Node> {
        let mut children = Vec::with_capacity(el.children.len());
        for node in &el.children {
            match node {
                Node::El(child) if is_of_model(child) && !child.is("extensionElements") => {
                    children.extend(self.child(walk, child).map(Node::El));
                }
                node => children.push(node.clone()),
            }
        }
        children
    }
}

/// The id that `answer` leads to.
fn to(answer: &Answer) -> Option<String> {
    if let Answer::To(target) = answer { Some(target.id.as_ref().to_owned()) } else { None }
}
