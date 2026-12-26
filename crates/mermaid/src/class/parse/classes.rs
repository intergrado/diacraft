//! A class statement with its body, an annotation and a member statement.

use super::{CLASS_WANTED, Parser, cut, cuts, refuse};
use crate::class::member;
use crate::class::{name, statement};
use crate::cursor::is_blank;
use crate::error::Refusal;
use crate::label::Written;
use crate::limits::{MAX_ALL_MEMBERS, MAX_ANNOTATIONS, MAX_CLASS_MEMBERS};

/// What is said of a body whose `}` has not come.
const BODY_OPEN: &str = "a brace is not closed: } is expected after the members";

impl<'a> Parser<'a> {
    /// `class Name~T~["label"]:::style <<annotation>> { body }`, each part after the name once or not at all. The statement started at byte `at`.
    pub(super) fn class_statement(&mut self, at: usize) -> Result<(), Refusal> {
        let Some(name) = name::read(&mut self.cursor)? else { return refuse(self.cursor.at, CLASS_WANTED) };
        let generic = name::generic(&mut self.cursor)?;
        let place = self.class_named(name, generic, at)?;
        let namespace = self.open.last().map(|open| open.place);
        if let Some(class) = self.classes.get_mut(place).filter(|_| namespace.is_some()) {
            class.namespace = namespace;
        }
        self.cursor.skip_blanks();
        if self.cursor.rest().starts_with('[') {
            let label = self.bracket_label()?;
            if let Some(class) = self.classes.get_mut(place) {
                class.label = Some(label);
            }
        }
        loop {
            self.cursor.skip_blanks();
            if self.cursor.eat(":::") {
                let style = self.style_name("the name of a style is expected after :::")?;
                self.attach(name, style)?;
            } else if self.cursor.rest().starts_with("<<") {
                let at = self.cursor.at;
                let word = self.annotation()?;
                self.add_keyword(place, word, at)?;
            } else {
                break;
            }
        }
        let opened = self.cursor.at;
        if self.cursor.eat("{") { self.body(place, opened) } else { Ok(()) }
    }

    /// `["label"]` at the cursor.
    pub(super) fn bracket_label(&mut self) -> Result<Written<'a>, Refusal> {
        let opened = self.cursor.at;
        self.cursor.eat("[");
        self.cursor.skip_blanks();
        if !self.cursor.rest().starts_with('"') {
            return refuse(self.cursor.at, "a text in quotes is expected after [");
        }
        let label = Written::quoted(&mut self.cursor)?.unwrap_or_default();
        self.cursor.skip_blanks();
        if self.cursor.eat("]") { Ok(label) } else { refuse(opened, "a [ is not closed by ] after the text in quotes") }
    }

    /// `<<word>>` at the cursor. → the word.
    fn annotation(&mut self) -> Result<&'a str, Refusal> {
        let opened = self.cursor.at;
        self.cursor.eat("<<");
        let word = self.cursor.take_while(|c| c != '>' && c != '\n').trim();
        if !self.cursor.eat(">>") {
            return refuse(opened, "an annotation is not closed by >>");
        }
        if word.is_empty() { refuse(opened, "a word is expected between << and >>") } else { Ok(word) }
    }

    /// `<<word>> Name` on a line of its own, for a class that the text named before.
    pub(super) fn annotation_line(&mut self, at: usize) -> Result<(), Refusal> {
        let word = self.annotation()?;
        self.cursor.skip_blanks();
        let Some(name) = name::read(&mut self.cursor)? else { return refuse(self.cursor.at, CLASS_WANTED) };
        let generic = name::generic(&mut self.cursor)?;
        if !self.places.contains_key(name) {
            return refuse(at, "an annotation is for a class that is not there yet: name the class before it");
        }
        let place = self.class_named(name, generic, at)?;
        self.add_keyword(place, word, at)
    }

    fn add_keyword(&mut self, place: usize, word: &str, at: usize) -> Result<(), Refusal> {
        let Some(class) = self.classes.get_mut(place) else { return Ok(()) };
        if class.keywords.len() >= MAX_ANNOTATIONS {
            return Err(Refusal::too_large(at, format!("a class in it has more than {MAX_ANNOTATIONS} annotations")));
        }
        let shown = Written::plain(word).shown(class.name, &mut self.notes);
        class.keywords.push(shown);
        Ok(())
    }

    /// The lines of a body up to its `}`, each a member or an annotation. The brace was opened at byte `opened`.
    fn body(&mut self, place: usize, opened: usize) -> Result<(), Refusal> {
        loop {
            self.cursor.take_while(|c| is_blank(c) || c == '\n' || c == ';');
            if self.cursor.is_done() {
                return refuse(opened, BODY_OPEN);
            }
            if self.cursor.eat("}") {
                return Ok(());
            }
            let at = self.cursor.at;
            let line = statement::body_line(&mut self.cursor)?;
            let annotation = line.strip_prefix("<<").and_then(|rest| rest.strip_suffix(">>")).map(str::trim).filter(|word| !word.is_empty());
            match annotation {
                Some(word) => self.add_keyword(place, word, at)?,
                None if line.is_empty() => {}
                None => self.add_member(place, line, at)?,
            }
        }
    }

    /// `Name : member`, whose `:` is taken. The statement started at byte `at`.
    pub(super) fn member_statement(&mut self, name: &'a str, generic: Option<&'a str>, at: usize) -> Result<(), Refusal> {
        let place = self.class_named(name, generic, at)?;
        self.cursor.skip_blanks();
        let text = statement::rest_of_line(&mut self.cursor, true);
        if text.is_empty() {
            return refuse(at, "a member is expected after the colon");
        }
        self.add_member(place, text, at)
    }

    fn add_member(&mut self, place: usize, written: &str, at: usize) -> Result<(), Refusal> {
        let Some(owner) = self.classes.get_mut(place) else { return Ok(()) };
        if owner.attributes.len().saturating_add(owner.methods.len()) >= MAX_CLASS_MEMBERS {
            return Err(Refusal::too_large(at, format!("a class in it has more than {MAX_CLASS_MEMBERS} members")));
        }
        if self.members >= MAX_ALL_MEMBERS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_ALL_MEMBERS} members")));
        }
        let cuts_before = cuts(&self.notes);
        let shown = Written::plain(written).shown(owner.name, &mut self.notes);
        let Some((mut member, is_method)) = member::split(&shown) else { return refuse(at, "a method has no name before its (") };
        cut(&mut member.text, cuts_before, owner.name, &mut self.notes);
        let members = if is_method { &mut owner.methods } else { &mut owner.attributes };
        members.push(member);
        self.members = self.members.saturating_add(1);
        Ok(())
    }
}
