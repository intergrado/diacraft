//! The styles that a file holds beside the drawing's style sheets: each comes back as it was, or is one that the save leaves out on purpose.

mod named;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Kept, KeptStyle, Page, RawElement, RawNode, ShapeList};

use super::super::class::Class;
use super::super::meter::Stop;
use super::{Compare, ELEMENT_STEPS, cut};
use named::Named;

/// What `content.xml` and `styles.xml` name.
#[derive(Default)]
pub(super) struct NamedInFile<'d> {
    content: Named<'d>,
    styles: Named<'d>,
}

impl<'d> NamedInFile<'d> {
    /// What the shapes of a page name: those of a background page are a master page's, which is in `styles.xml`.
    pub(super) fn of_part(&mut self, background: bool) -> &mut Named<'d> {
        if background { &mut self.styles } else { &mut self.content }
    }
}

impl<'d> Compare<'d, '_> {
    /// Compares the styles of the other families (paragraph, text, drawing page, list styles): the writer names an automatic one anew, and a common one keeps its name.
    pub(super) fn held_styles(&mut self, before: &[KeptStyle], after: &[KeptStyle]) -> Result<(), Stop> {
        self.step(before.len().saturating_add(after.len()))?;
        // The styles of the file by family and name, so that each of the drawing's is set beside those of its name alone: a drawing of thousands of shapes holds thousands of styles.
        let mut in_file: HashMap<(&str, &str), Vec<&KeptStyle>> = HashMap::new();
        for found in after {
            in_file.entry((&*found.family, &*found.name)).or_default().push(found);
        }
        let (mut named, mut went) = (None, None);
        for wanted in before.iter().filter(|s| !matches!(s.family.split_once(':'), Some(("auto" | "auto-styles", _)))) {
            let of_its_name = in_file.get(&(&*wanted.family, &*wanted.name)).map_or(&[][..], Vec::as_slice);
            self.step(of_its_name.len().saturating_mul(ELEMENT_STEPS))?;
            let held = of_its_name.iter().any(|found| found.element == wanted.element);
            if !held
                && !self.style_left_on_purpose(wanted)?
                && !self.states_an_older_look(wanted, of_its_name)?
                && !self.is_of_the_shapes(wanted, &mut named)?
                && !self.went_with_its_markup(wanted, &mut went)?
            {
                let (family, name) = (&wanted.family, &wanted.name);
                self.count(Class::StyleContent, 1, || {
                    format!("the style {:?} of the family {:?} is not in the file as it was", cut(name), cut(family))
                });
            }
        }
        Ok(())
    }

    /// Whether `style`, which the drawing holds whole since nothing named it or only markup kept as it was did, is in the file one that a shape, a paragraph or a run names and no kept markup
    /// does (words typed in a shape take the place of an empty paragraph that named it): a read of the file holds such a style with what names it, and the shapes are compared by what they show.
    fn is_of_the_shapes(&mut self, style: &KeptStyle, named: &mut Option<NamedInFile<'d>>) -> Result<bool, Stop> {
        let Some((container, kind)) = named_by_shapes(style) else { return Ok(false) };
        let named = match named {
            Some(named) => named,
            None => named.insert(self.named_in_the_file()?),
        };
        let part = if container == "unused" { &named.content } else { &named.styles };
        Ok(part.by_shapes.contains(&(kind, &*style.name)) && !part.by_markup.contains(&*style.name))
    }

    /// Whether `style`, an automatic style that only markup kept as it was named, **left the file with that markup**: the drawing that the file was last read or saved as names it there, and the
    /// drawing that is saved names it nowhere (its page was deleted, and with it the notes that named it). It draws nothing, and the drawing holds it for an undo. Once a style is found so, it is out of
    /// the file for every save after it, until something names it again.
    fn went_with_its_markup(&mut self, style: &KeptStyle, went: &mut Option<[NamedInFile<'d>; 2]>) -> Result<bool, Stop> {
        let Some((container @ ("unused" | "unused-styles"), kind)) = style.family.split_once(':') else { return Ok(false) };
        let Some(splice) = &self.splice else { return Ok(false) };
        let [was, is] = match went {
            Some(both) => both,
            None => {
                let held: Vec<&'d Page> = splice.pages.values().map(|page| &***page).collect();
                let mut was = NamedInFile::default();
                self.note_pages(&mut was, held.into_iter())?;
                let before = self.before;
                let mut is = NamedInFile::default();
                self.note_pages(&mut is, before.pages.iter().map(|page| &**page))?;
                self.note_styles(&mut is, before)?;
                went.insert([was, is])
            }
        };
        let names = |named: &NamedInFile<'d>| if container == "unused" { &named.content } else { &named.styles }.names(kind, &style.name);
        if names(is) {
            return Ok(false);
        }
        let key = (style.family.clone(), style.name.clone());
        let Some(splice) = self.splice.as_mut() else { return Ok(false) };
        if names(was) {
            splice.now.styles_gone.insert(key.clone());
        }
        Ok(splice.now.styles_gone.contains(&key))
    }

    /// The styles that the file names: one walk through its shapes and what they were read with, each shape, run, element and attribute a step.
    fn named_in_the_file(&mut self) -> Result<NamedInFile<'d>, Stop> {
        let after = self.after;
        // (What the shapes of a file read in parts name was noted as they came.)
        let mut named = self.parts.as_mut().map(|seen| std::mem::take(&mut seen.named)).unwrap_or_default();
        self.note_pages(&mut named, after.pages.iter().map(|page| &**page))?;
        self.note_styles(&mut named, after)?;
        Ok(named)
    }

    /// Notes what `pages` name: their own markup and their shapes.
    fn note_pages(&mut self, named: &mut NamedInFile<'d>, pages: impl Iterator<Item = &'d Page>) -> Result<(), Stop> {
        for page in pages {
            let part = named.of_part(page.background);
            let kept = page.ext.get().into_iter().flat_map(|ext| elements(&ext.odf.kept));
            self.note_markup(part, kept)?;
            self.note_shapes(part, &page.shapes)?;
        }
        Ok(())
    }

    /// Notes what the styles that `doc` holds whole name.
    fn note_styles(&mut self, named: &mut NamedInFile<'d>, doc: &'d Document) -> Result<(), Stop> {
        for style in doc.ext.get().into_iter().flat_map(|ext| &ext.odf.styles) {
            let of_content = matches!(style.family.split_once(':'), Some(("auto" | "unused" | "repeat", _)));
            let part = if of_content { &mut named.content } else { &mut named.styles };
            self.note_markup(part, std::iter::once(&*style.element))?;
        }
        Ok(())
    }

    /// Notes in `named` which of the styles in `asked` the shapes of a part of the file name.
    pub(super) fn styles_of_part<'a>(&mut self, shapes: &ShapeList, named: &mut Named<'a>, asked: &HashSet<&'a str>) -> Result<(), Stop> {
        let mut found = Named::default();
        self.note_shapes(&mut found, shapes)?;
        named.add(&found, asked);
        Ok(())
    }

    /// Notes what the shapes of `list` and of its groups name.
    fn note_shapes<'f>(&mut self, part: &mut Named<'f>, list: &'f ShapeList) -> Result<(), Stop> {
        for (shape, _) in list.walk() {
            self.step(1)?;
            let kept = part.shape(shape);
            self.note_markup(part, kept)?;
            let text = shape.text.as_deref().and_then(|text| text.ext.get());
            for paragraph in text.into_iter().flat_map(|ext| &ext.odf.paragraphs) {
                self.step(paragraph.runs.len().saturating_add(1))?;
                let kept = part.paragraph(paragraph);
                self.note_markup(part, kept)?;
            }
        }
        Ok(())
    }

    /// Notes what the elements `kept`, and those in them, name.
    fn note_markup<'f>(&mut self, part: &mut Named<'f>, kept: impl Iterator<Item = &'f RawElement>) -> Result<(), Stop> {
        let mut stack: Vec<&'f RawElement> = kept.collect();
        while let Some(el) = stack.pop() {
            self.step(el.attrs.len().saturating_add(1))?;
            part.by_markup.extend(el.attrs.iter().filter(|(name, _)| name.ends_with("style-name")).map(|(_, value)| value));
            stack.extend(el.children.iter().filter_map(element_of));
        }
        Ok(())
    }
}

/// Where the file has `style`, and its kind, when it is one that a shape, a paragraph or a run of the file may name.
fn named_by_shapes(style: &KeptStyle) -> Option<(&str, &str)> {
    style
        .family
        .split_once(':')
        .filter(|(container, kind)| matches!(*container, "unused" | "unused-styles") && matches!(*kind, "graphic" | "paragraph" | "text"))
}

/// The names of those of `styles`.
pub(super) fn asked_of_the_shapes(styles: &[KeptStyle]) -> impl Iterator<Item = &str> {
    styles.iter().filter(|style| named_by_shapes(style).is_some()).map(|style| &*style.name)
}

fn elements(kept: &Kept) -> impl Iterator<Item = &RawElement> {
    kept.kept.iter().filter_map(|placed| element_of(&placed.node))
}

fn element_of(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/held_styles/tests.rs"]
mod tests;
