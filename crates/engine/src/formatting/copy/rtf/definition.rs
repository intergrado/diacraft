//! One way of marking a paragraph of a list in Rich Text Format.

use super::super::mark::Mark;
use super::super::para::Para;
use super::super::units::twips;
use super::{Out, Tables, character, half_points, name_of, place};

/// One way of marking a paragraph: the mark's characters, face, size and colour, and the indents of its paragraphs.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Definition {
    sign: String,
    font: usize,
    half_points: u32,
    colour: usize,
    left: i64,
    first: i64,
}

impl Definition {
    pub(super) fn of(mark: &Mark, paragraph: &Para, tables: &mut Tables) -> Definition {
        Definition {
            sign: mark.sign(),
            font: place(&mut tables.fonts, name_of(&mark.font)),
            half_points: half_points(mark.size),
            colour: place(&mut tables.colours, mark.color).saturating_add(1),
            left: twips(paragraph.sides().0),
            first: twips(paragraph.indent_first),
        }
    }

    /// Adds the characters of the mark.
    pub(super) fn write_sign(&self, out: &mut Out) -> Option<()> {
        self.sign.chars().try_for_each(|c| character(out, c))
    }

    /// The words of the mark's face, size and colour.
    pub(super) fn run_words(&self) -> String {
        format!("\\f{}\\fs{}\\cf{}", self.font, self.half_points, self.colour)
    }

    /// Adds the list of number `id`, which has one level.
    pub(super) fn write_list(&self, out: &mut Out, id: usize) -> Option<()> {
        out.push(&format!(
            "{{\\list\\listtemplateid{id}\\listsimple1{{\\listlevel\\levelnfc23\\levelnfcn23\\leveljc0\\leveljcn0\\levelfollow0\\levelstartat1\
             {{\\leveltext\\'{:02x}",
            self.sign.encode_utf16().count()
        ))?;
        self.write_sign(out)?;
        let mut indents = String::new();
        for (word, value) in [("\\fi", self.first), ("\\li", self.left)] {
            if value != 0 {
                indents.push_str(&format!("{word}{value}"));
            }
        }
        out.push(&format!(";}}{{\\levelnumbers;}}{}{indents}}}{{\\listname ;}}\\listid{id}}}", self.run_words()))
    }
}
