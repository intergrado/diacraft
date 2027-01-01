//! The statements that give a look: `classDef`, `class`, `style` and `linkStyle`.

use super::nodes::END_IS_NO_ID;
use super::{Parser, within_length};
use crate::error::Refusal;
use crate::ident;
use crate::limits::{MAX_CLASSES, MAX_LIST_BYTES};
use crate::notes::class;
use crate::style::Style;

impl<'a> Parser<'a> {
    /// The styles that are the rest of the statement.
    fn list(&mut self) -> Result<Style, Refusal> {
        let at = self.cursor.at;
        let list = self.words();
        if list.len() > MAX_LIST_BYTES {
            return Err(Refusal::too_large(at, format!("a list of styles in it holds more than {MAX_LIST_BYTES} bytes")));
        }
        if list.is_empty() {
            return Err(Refusal::syntax(at, "styles such as fill:#f9f are expected"));
        }
        Ok(Style::read(list, &mut self.draft.notes))
    }

    /// `classDef a,b styles`. A class defined twice has what both say, the later one first.
    pub(super) fn class_def(&mut self, word: &str) -> Result<(), Refusal> {
        self.pass(word);
        let at = self.cursor.at;
        let names = self.cursor.take_while(|c| !c.is_whitespace() && c != ';');
        self.cursor.skip_blanks();
        let style = self.list()?;
        for name in names.split(',').filter(|name| !name.is_empty()) {
            within_length(name, at)?;
            let place = *self.draft.class_places.entry(name).or_insert(self.draft.classes.len());
            if let Some(class) = self.draft.classes.get_mut(place) {
                class.take(style.clone());
            } else if place < MAX_CLASSES {
                self.draft.classes.push(style.clone());
            } else {
                return Err(Refusal::too_large(at, format!("it defines more than {MAX_CLASSES} classes")));
            }
        }
        Ok(())
    }

    /// `class a,b name`.
    pub(super) fn class(&mut self, word: &str) -> Result<(), Refusal> {
        self.pass(word);
        let at = self.cursor.at;
        let wanted = || Refusal::syntax(at, "ids with a comma between two, and then the name of a class, are expected after class");
        let (names, class) = self.words().rsplit_once(char::is_whitespace).ok_or_else(wanted)?;
        within_length(class, at)?;
        for name in names.split(',').map(str::trim) {
            if name.is_empty() || ident::start(name) != name {
                return Err(wanted());
            }
            within_length(name, at)?;
            self.attach(name, class)?;
        }
        Ok(())
    }

    /// `style A,B styles`, which Mermaid reads as a style of one node `A,B` that it makes. The statement, whose id starts at byte `at`, is left out and counted.
    fn style_of_a_list(&mut self, at: usize) -> Result<(), Refusal> {
        self.cursor.take_while(|c| !c.is_whitespace() && c != ';');
        let list = self.cursor.between(at, self.cursor.at);
        self.cursor.skip_blanks();
        if self.words().is_empty() {
            return Err(Refusal::syntax(at, "styles such as fill:#f9f are expected"));
        }
        self.draft.notes.add(class::STYLE_UNSUPPORTED, &format!("style {list}"));
        Ok(())
    }

    /// `style id styles`. A node that is not there yet is made.
    pub(super) fn style(&mut self, word: &str) -> Result<(), Refusal> {
        self.pass(word);
        let at = self.cursor.at;
        let id = self.id("the id of a node is expected after style")?;
        if self.cursor.peek() == Some(',') {
            return self.style_of_a_list(at);
        }
        if !self.cursor.peek().is_some_and(char::is_whitespace) {
            return self.refuse("a blank and styles such as fill:#f9f are expected after the id");
        }
        self.cursor.skip_blanks();
        let style = self.list()?;
        if let Some(link) = self.draft.link_ids.get(id).and_then(|place| self.draft.links.get_mut(*place)) {
            link.style.take(style);
            return Ok(());
        }
        if id == "end" {
            return Err(Refusal::syntax(at, END_IS_NO_ID));
        }
        let place = self.mention(id, at)?;
        if let Some(node) = self.draft.nodes.get_mut(place) {
            node.style.take(style);
        }
        Ok(())
    }

    /// `linkStyle 0,2 styles` or `linkStyle default styles`, with `interpolate name` before the styles or without.
    pub(super) fn link_style(&mut self, word: &str) -> Result<(), Refusal> {
        self.pass(word);
        let is_every_link = self.cursor.eat("default");
        let numbers = if is_every_link { "" } else { self.cursor.take_while(|c| c.is_ascii_digit() || matches!(c, ',' | ' ' | '\t')) };
        if !is_every_link && !numbers.contains(|c: char| c.is_ascii_digit()) {
            return self.refuse("the numbers of links or default are expected after linkStyle");
        }
        self.cursor.skip_blanks();
        if self.cursor.eat("interpolate") {
            self.cursor.skip_blanks();
            self.cursor.take_while(|c| !c.is_whitespace() && c != ';');
            self.draft.notes.add(class::EDGE_OPTION_IGNORED, "interpolate");
            self.cursor.skip_blanks();
            if self.cursor.is_at_end() {
                return Ok(());
            }
        }
        let style = self.list()?;
        if is_every_link {
            self.draft.every_link = style;
            return Ok(());
        }
        for number in numbers.split([',', ' ', '\t']).filter(|number| !number.is_empty()) {
            // A later statement for a link takes the place of an earlier one.
            match number.parse().ok().and_then(|place: usize| self.draft.links.get_mut(place)) {
                Some(link) => link.style = style.clone(),
                None => self.draft.notes.add(class::STYLE_UNSUPPORTED, &format!("linkStyle {number}")),
            }
        }
        Ok(())
    }
}
