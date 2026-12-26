//! The statements that give a look: `style`, `classDef` and `cssClass`, and the `:::` of a class statement.

use super::{CLASS_WANTED, Parser, refuse};
use crate::class::{name, statement};
use crate::error::Refusal;
use crate::limits::{MAX_ATTACHMENTS, MAX_CLASSES, MAX_LIST_BYTES};
use crate::style::Style;

impl<'a> Parser<'a> {
    /// `style Name styles`, whose keyword started at byte `at`. The class it names may come later, and one that nothing makes is counted at the end.
    pub(super) fn style(&mut self, at: usize) -> Result<(), Refusal> {
        let Some(name) = name::read(&mut self.cursor)? else { return refuse(at, CLASS_WANTED) };
        name::generic(&mut self.cursor)?;
        self.cursor.skip_blanks();
        let style = self.style_list()?;
        match self.looks.own_places.get(name).and_then(|place| self.looks.own.get_mut(*place)) {
            Some((_, own)) => own.take(style),
            None => {
                self.looks.own_places.insert(name, self.looks.own.len());
                self.looks.own.push((name, style));
            }
        }
        Ok(())
    }

    /// `classDef a,b styles`. A style defined twice has what both say, the later one first.
    pub(super) fn class_def(&mut self, at: usize) -> Result<(), Refusal> {
        let names = self.cursor.take_while(|c| !c.is_whitespace() && c != ';');
        self.cursor.skip_blanks();
        let style = self.style_list()?;
        for name in names.split(',').filter(|name| !name.is_empty()) {
            name::within_length(name, at)?;
            let place = *self.looks.places.entry(name).or_insert(self.looks.defined.len());
            if let Some(defined) = self.looks.defined.get_mut(place) {
                defined.take(style.clone());
            } else if place < MAX_CLASSES {
                self.looks.defined.push(style.clone());
            } else {
                return Err(Refusal::too_large(at, format!("it defines more than {MAX_CLASSES} styles")));
            }
        }
        Ok(())
    }

    /// `cssClass "A,B" name`.
    pub(super) fn css_class(&mut self, at: usize) -> Result<(), Refusal> {
        if !self.cursor.eat("\"") {
            return refuse(self.cursor.at, "a text in quotes is expected after cssClass");
        }
        let names = self.cursor.take_while(|c| c != '"');
        if !self.cursor.eat("\"") {
            return refuse(at, "a quote is not closed");
        }
        self.cursor.skip_blanks();
        let style = self.style_name("the name of a style is expected after the classes of cssClass")?;
        for name in names.split(',').map(|name| name.trim().trim_matches('`')).filter(|name| !name.is_empty()) {
            name::within_length(name, at)?;
            self.attach(name, style)?;
        }
        Ok(())
    }

    /// The name of a style at the cursor. `wanted` is what is said where none stands.
    pub(super) fn style_name(&mut self, wanted: &str) -> Result<&'a str, Refusal> {
        let at = self.cursor.at;
        let name = self.cursor.take_while(|c| c.is_alphanumeric() || c == '_' || c == '-');
        name::within_length(name, at)?;
        if name.is_empty() { refuse(at, wanted) } else { Ok(name) }
    }

    /// Gives the class `name` the style `style`.
    pub(super) fn attach(&mut self, name: &'a str, style: &'a str) -> Result<(), Refusal> {
        if self.looks.attachments.len() >= MAX_ATTACHMENTS {
            return Err(Refusal::too_large(self.cursor.at, format!("it gives styles to classes more than {MAX_ATTACHMENTS} times")));
        }
        self.looks.attachments.push((name, style));
        Ok(())
    }

    /// The styles that are the rest of the line.
    fn style_list(&mut self) -> Result<Style, Refusal> {
        let at = self.cursor.at;
        let list = statement::rest_of_line(&mut self.cursor, false);
        if list.len() > MAX_LIST_BYTES {
            return Err(Refusal::too_large(at, format!("a list of styles in it holds more than {MAX_LIST_BYTES} bytes")));
        }
        if list.is_empty() {
            return refuse(at, "styles such as fill:#f9f are expected");
        }
        Ok(Style::read(list, &mut self.notes))
    }
}
