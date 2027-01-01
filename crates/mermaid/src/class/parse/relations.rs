//! A relation: two classes, the marks and multiplicities at its ends, its line and its label.

use std::borrow::Cow;

use super::{CLASS_WANTED, Parser, UNKNOWN, refuse};
use crate::class::{End, Mark, Relation, name, statement};
use crate::cursor::is_blank;
use crate::error::Refusal;
use crate::label::Written;
use crate::limits::MAX_RELATIONS;

/// The marks as they are written, each before any that starts it. A mark belongs to the class it stands beside, whichever way its character points.
const MARKS: [(&str, Sign); 7] = [
    ("<|", Sign::Mark(Mark::Triangle)),
    ("|>", Sign::Mark(Mark::Triangle)),
    ("()", Sign::Lollipop),
    ("*", Sign::Mark(Mark::FilledDiamond)),
    ("o", Sign::Mark(Mark::HollowDiamond)),
    ("<", Sign::Mark(Mark::Arrow)),
    (">", Sign::Mark(Mark::Arrow)),
];

/// What stands at an end of the line as it is written: a mark, or the `()` that makes the class beside it the interface of a lollipop.
#[derive(Clone, Copy)]
enum Sign {
    Mark(Mark),
    Lollipop,
}

/// An end as it is read, before its class is made.
struct ReadEnd<'a> {
    name: &'a str,
    generic: Option<&'a str>,
    sign: Option<Sign>,
    count: String,
    at: usize,
}

impl<'a> Parser<'a> {
    /// The rest of a relation, whose left class `name` with its `generic` type was taken at byte `at`.
    pub(super) fn relation(&mut self, name: &'a str, generic: Option<&'a str>, at: usize) -> Result<(), Refusal> {
        let count = self.count(name)?;
        self.cursor.skip_blanks();
        let sign = self.sign_before_line();
        let left = ReadEnd { name, generic, sign, count, at };
        self.cursor.skip_blanks();
        let is_dotted = self.line(left.sign.is_none() && left.count.is_empty(), at)?;
        self.cursor.skip_blanks();
        let sign = self.sign_after_line();
        self.cursor.skip_blanks();
        let count = self.count(name)?;
        self.cursor.skip_blanks();
        let right_at = self.cursor.at;
        let Some(other) = name::read(&mut self.cursor)? else { return refuse(right_at, CLASS_WANTED) };
        let right = ReadEnd { name: other, generic: name::generic(&mut self.cursor)?, sign, count, at: right_at };
        let label = self.relation_label(&format!("{name} --> {other}"));
        if self.relations.len() >= MAX_RELATIONS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_RELATIONS} relations")));
        }
        let left = self.end_of(left)?;
        let right = self.end_of(right)?;
        self.relations.push(Relation { left, right, is_dotted, label });
        Ok(())
    }

    /// The multiplicity in quotes at the cursor, empty for none.
    fn count(&mut self, owner: &str) -> Result<String, Refusal> {
        if !self.cursor.rest().starts_with('"') {
            return Ok(String::new());
        }
        let written = Written::quoted(&mut self.cursor)?.unwrap_or_default();
        Ok(written.shown(owner, &mut self.notes))
    }

    /// The `--` or `..` at the cursor: whether it is dotted. Where nothing of a relation stood before it, the statement at byte `at` is none of the syntax.
    fn line(&mut self, is_bare: bool, at: usize) -> Result<bool, Refusal> {
        if self.cursor.eat("--") {
            Ok(false)
        } else if self.cursor.eat("..") {
            Ok(true)
        } else if is_bare {
            refuse(at, UNKNOWN)
        } else {
            refuse(self.cursor.at, "a line such as -- or .. is expected")
        }
    }

    /// The sign on the left of the line, which the line follows.
    fn sign_before_line(&mut self) -> Option<Sign> {
        let rest = self.cursor.rest();
        let (written, sign) = *MARKS.iter().find(|(written, _)| rest.strip_prefix(written).is_some_and(starts_line))?;
        self.cursor.take(written.len());
        Some(sign)
    }

    /// The sign on the right of the line. An `o` is a mark only where no letter or digit follows it: `oB` is a name.
    fn sign_after_line(&mut self) -> Option<Sign> {
        let rest = self.cursor.rest();
        let (written, sign) = *MARKS
            .iter()
            .find(|(written, _)| rest.strip_prefix(written).is_some_and(|after| *written != "o" || !after.starts_with(char::is_alphanumeric)))?;
        self.cursor.take(written.len());
        Some(sign)
    }

    /// `: text` at the cursor, empty for none. A Markdown string in quotes keeps its marks out of the text.
    fn relation_label(&mut self, owner: &str) -> String {
        self.cursor.skip_blanks();
        if !self.cursor.eat(":") {
            return String::new();
        }
        self.cursor.skip_blanks();
        let text = statement::rest_of_line(&mut self.cursor, true);
        let markdown = text.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')).filter(|inside| inside.starts_with('`'));
        let written = markdown.map_or_else(|| Written::plain(text), |inside| Written::unquoted(Cow::Borrowed(inside)));
        written.shown(owner, &mut self.notes)
    }

    /// The end of the relation that `read` is, with its class made where it was not before. The interface of a lollipop is made anew.
    fn end_of(&mut self, read: ReadEnd<'a>) -> Result<End, Refusal> {
        let ReadEnd { name, generic, sign, count, at } = read;
        let (class, mark) = match sign {
            Some(Sign::Lollipop) => (self.add_class(name, generic, true, at)?, None),
            Some(Sign::Mark(mark)) => (self.class_named(name, generic, at)?, Some(mark)),
            None => (self.class_named(name, generic, at)?, None),
        };
        Ok(End { class, mark, count })
    }
}

/// Whether a relation starts with `text`: with its line, or with a mark and then its line.
pub(super) fn starts_relation(text: &str) -> bool {
    starts_line(text) || MARKS.iter().filter_map(|(written, _)| text.strip_prefix(written)).any(starts_line)
}

/// Whether the line of a relation stands next in `text`, after blanks.
fn starts_line(text: &str) -> bool {
    let text = text.trim_start_matches(is_blank);
    text.starts_with("--") || text.starts_with("..")
}
