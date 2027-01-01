//! What is settled once the whole text is read: each class's label and styles, and the class each note is for.

use super::{DraftClass, Looks, Parser, cut, cuts, refuse};
use crate::class::{Class, ClassDiagram, Remark, member};
use crate::error::Refusal;
use crate::label::Written;
use crate::notes::{Notes, class};
use crate::style::Style;

/// The name of the style that every class has.
const EVERY_CLASS: &str = "default";

impl Parser<'_> {
    /// The diagram of what was read.
    pub(super) fn finish(mut self) -> Result<ClassDiagram, Refusal> {
        if let Some(open) = self.open.last() {
            return refuse(open.at, "a namespace is not closed: } is expected after what it holds");
        }
        let looks = std::mem::take(&mut self.looks);
        let (styles, given) = self.styled(looks);
        let mut notes = std::mem::take(&mut self.notes);
        let classes = std::mem::take(&mut self.classes);
        let classes = classes.into_iter().zip(given).map(|(draft, styles)| finished(draft, styles, &mut notes)).collect();
        let remarks = self.remarks.into_iter().map(|(text, name)| {
            let class = name.and_then(|name| self.places.get(name).copied());
            Remark { text, class, is_lost: name.is_some() && class.is_none() }
        });
        Ok(ClassDiagram {
            direction: self.direction,
            classes,
            relations: self.relations,
            namespaces: self.namespaces,
            remarks: remarks.collect(),
            styles,
            title: self.title,
            description: self.description,
            notes,
        })
    }

    /// Every style of the diagram, and the places of those each class is given, in the order they apply: the `default` one, then those attached in the order of the text, then its own.
    /// What names a class or a style that nothing makes is counted.
    fn styled(&mut self, looks: Looks<'_>) -> (Vec<Style>, Vec<Vec<usize>>) {
        let Looks { mut defined, places, attachments, own, .. } = looks;
        let every: Vec<usize> = places.get(EVERY_CLASS).copied().into_iter().collect();
        let mut given = vec![every; self.classes.len()];
        // A statement may give one style to very many classes: its place is looked up once.
        let mut last: (&str, Option<usize>) = ("", None);
        for (name, style) in attachments {
            if !std::ptr::eq(last.0, style) {
                last = (style, places.get(style).copied());
            }
            let Some(place) = last.1 else {
                self.notes.add(class::STYLE_UNSUPPORTED, &format!("class {style}"));
                continue;
            };
            match self.places.get(name).and_then(|at| given.get_mut(*at)) {
                Some(given) => given.push(place),
                None => self.notes.add(class::STYLE_UNSUPPORTED, &format!("class {name}")),
            }
        }
        for (name, style) in own.into_iter().filter(|(_, style)| *style != Style::default()) {
            match self.places.get(name).and_then(|at| given.get_mut(*at)) {
                Some(given) => {
                    given.push(defined.len());
                    defined.push(style);
                }
                None => self.notes.add(class::STYLE_UNSUPPORTED, &format!("style {name}")),
            }
        }
        (defined, given)
    }
}

/// The class of `draft`, whose styles are at the places `styles`. Its label is the one the text writes last or its name, and its generic type after it.
fn finished(draft: DraftClass<'_>, styles: Vec<usize>, notes: &mut Notes) -> Class {
    let DraftClass { name, generic, label, keywords, attributes, methods, namespace, is_lollipop } = draft;
    let cuts_before = cuts(notes);
    let mut shown = label.unwrap_or_else(|| Written::plain(name)).shown(name, notes);
    if let Some(generic) = generic {
        // Shown before the tildes are paired: the angle brackets they give are no tags.
        let generic = Written::plain(generic).shown(name, notes);
        shown.push('<');
        shown.push_str(&member::paired(&generic));
        shown.push('>');
    }
    cut(&mut shown, cuts_before, name, notes);
    Class { name: name.to_owned(), label: shown, keywords, attributes, methods, namespace, styles, is_lollipop }
}
