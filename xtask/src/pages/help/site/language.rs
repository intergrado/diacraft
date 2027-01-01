//! The pages of the published languages: each published topic that a language has a catalog for, translated as the program translates it, in the language's
//! folder. A topic with no catalog has no page there, and links to it go to the English page.

use std::collections::BTreeMap;
use std::path::Path;

use diacraft_help::catalog::{Catalog, translate};

use super::frame::Frame;
use super::{Finish, Page, Pictures, Redirect, Source, Tree, Wording, redirect_page, render};
use crate::generators::stencils::names::Named;
use crate::pages::help::keys::Keys;
use crate::pages::help::site_html::Context;
use crate::pages::help::translated::language::Language;
use crate::pages::help::translated::{self, pieces};

/// What the pages of every language are made from.
pub(super) struct Kit<'a> {
    pub(super) root: &'a Path,
    pub(super) keys: &'a Keys,
    pub(super) frame: &'a Frame,
    pub(super) pictures: &'a Pictures,
    /// The names of the shapes of each stencil a page may show, by id.
    pub(super) shapes: &'a BTreeMap<String, Named>,
    pub(super) english: &'a Tree<'a>,
    /// The addresses of the English pages by topic id, merged topics included.
    pub(super) links: &'a BTreeMap<String, String>,
    pub(super) moved: &'a [Redirect],
    pub(super) domain: &'a str,
    pub(super) finish: &'a Finish<'a>,
}

/// The pages of a language's topics by id, and whether each shows English that changed since its translation.
type Translated = BTreeMap<String, (Source, bool)>;

impl Kit<'_> {
    /// The pages of every published language.
    pub(super) fn pages(&self) -> Result<Vec<Page>, String> {
        let mut pages = Vec::new();
        for language in Language::all(self.root)?.iter().filter(|language| language.published) {
            self.language(language, &mut pages)?;
        }
        Ok(pages)
    }

    fn language(&self, language: &Language, pages: &mut Vec<Page>) -> Result<(), String> {
        let code = &language.code;
        let made = self.translated(code)?;
        if made.is_empty() {
            return Ok(());
        }
        let wording = Wording::of(self.root, code)?;
        let mut sources = self.english.sources.clone();
        let mut links = self.links.clone();
        for (id, (source, _)) in &made {
            sources.insert(id.clone(), source.clone());
            links.insert(id.clone(), source.address.clone());
        }
        for redirect in self.moved {
            if let Some((owner, _)) = made.get(&redirect.owner) {
                links.insert(redirect.id.clone(), owner.address.clone());
            }
        }
        let cx = Context { keys: self.keys, links: &links, pictures: self.pictures, shapes: self.shapes, words: &wording };
        let tree = Tree { sources: &sources, guides: self.english.guides, sections: self.english.sections };
        for (id, (source, behind)) in &made {
            let page = render::render(source, &tree, &cx, self.frame, self.pictures, Some(&language.tag), *behind)
                .and_then(|raw| (self.finish)(&raw, &source.name));
            let html = page.map_err(|e| format!("{}/{code}/{id}.tsv: {e}", translated::CATALOGS))?;
            pages.push(Page { name: source.name.clone(), html });
        }
        for redirect in self.moved {
            if let Some((owner, _)) = made.get(&redirect.owner) {
                let html = redirect_page(self.domain, owner, Some((code.as_str(), language.tag.as_str())), &wording);
                pages.push(Page { name: format!("{code}/{}", redirect.name), html });
            }
        }
        Ok(())
    }

    /// The published topics that the language `code` has a catalog for, translated.
    fn translated(&self, code: &str) -> Result<Translated, String> {
        let stencils = pieces::stencil_names(self.root);
        let mut made = Translated::new();
        for (id, english) in self.english.sources {
            let Some(text) = translated::catalog(self.root, code, id)? else { continue };
            let (catalog, _) = Catalog::parse(&text, false);
            let done = translate(&english.topic, &catalog);
            let rows = pieces::rows(&text);
            let lacking = pieces::of(&english.topic).iter().any(|piece| {
                !pieces::is_names(&english.topic, piece, &stencils)
                    && !rows.iter().any(|row| row.context == piece.context && row.english == piece.english)
            });
            let behind = lacking || !done.skipped.is_empty();
            let mut topic = done.topic;
            // The English heading's emphasis does not fit the translated words.
            topic.header.site.h1 = None;
            let source = Source {
                file: english.file.clone(),
                topic,
                name: format!("{code}/{}", english.name),
                address: format!("/{code}{}", english.address),
                kind: english.kind,
            };
            made.insert(id.clone(), (source, behind));
        }
        Ok(made)
    }
}
