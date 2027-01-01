//! The outlines of nodes and the ways the text asks for them.

mod named;

use crate::cursor::Cursor;
use crate::error::Refusal;
use crate::ident;
use crate::label::Written;
use crate::notes::{Notes, class};

pub(crate) use named::{is_documented, named};

/// The pairs, a longer opening before one it starts with.
const BRACKETS: [Brackets; 12] = [
    Brackets { open: "(((", closes: &[(")))", Asked::approximate(Outline::DoubleCircle, "double circle", "dbl-circ"))] },
    Brackets { open: "((", closes: &[("))", Asked::exact(Outline::Circle))] },
    Brackets { open: "([", closes: &[("])", Asked::exact(Outline::Terminator))] },
    Brackets { open: "(", closes: &[(")", Asked::approximate(Outline::Rounded, "round", "rounded"))] },
    Brackets { open: "[[", closes: &[("]]", Asked::exact(Outline::Subroutine))] },
    Brackets { open: "[(", closes: &[(")]", Asked::exact(Outline::Cylinder))] },
    Brackets { open: "[/", closes: &[("/]", Asked::exact(Outline::LeanRight)), ("\\]", Asked::own(Outline::Trapezoid, "trap-b"))] },
    Brackets { open: "[\\", closes: &[("\\]", Asked::own(Outline::LeanLeft, "lean-l")), ("/]", Asked::exact(Outline::ManualOperation))] },
    Brackets { open: "[", closes: &[("]", Asked::exact(Outline::Process))] },
    Brackets { open: "{{", closes: &[("}}", Asked::exact(Outline::Hexagon))] },
    Brackets { open: "{", closes: &[("}", Asked::exact(Outline::Decision))] },
    Brackets { open: ">", closes: &[("]", Asked::approximate(Outline::Asymmetric, "odd", "odd"))] },
];

/// The outline of a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outline {
    #[default]
    Process,
    Rounded,
    Terminator,
    Subroutine,
    /// A cylinder that stands on one of its faces.
    Cylinder,
    /// A cylinder that lies on its side (`h-cyl`).
    LyingCylinder,
    Circle,
    /// A box whose left side is a notch that points in.
    Asymmetric,
    Decision,
    Hexagon,
    LeanRight,
    LeanLeft,
    /// A trapezoid wide at the bottom.
    Trapezoid,
    /// A trapezoid wide at the top.
    ManualOperation,
    DoubleCircle,
    Document,
    Documents,
    Delay,
    Display,
    InternalStorage,
    ManualInput,
    CrossedCircle,
    Triangle,
    /// A triangle that points down.
    FlippedTriangle,
    /// A block of text with no line and no fill.
    Text,
    SmallCircle,
    /// A small circle filled in the colour of its line, its label hidden.
    FilledCircle,
}

/// An outline that is asked for, and the name it is counted by where the drawing has a stand-in for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Asked<'a> {
    pub(crate) outline: Outline,
    pub(crate) stands_for: Option<&'a str>,
    /// The short name a node of this shape keeps: of one the drawing only stands in for, or draws with geometry of its own.
    pub(crate) kept: Option<&'static str>,
}

/// A way to write a node's brackets: the opening one, and each closing one with the outline the pair asks for.
struct Brackets {
    open: &'static str,
    closes: &'static [(&'static str, Asked<'static>)],
}

impl Asked<'_> {
    const fn exact(outline: Outline) -> Asked<'static> {
        Asked { outline, stands_for: None, kept: None }
    }

    /// An outline that no master has, asked for by brackets, and the short name of its shape.
    const fn own(outline: Outline, short: &'static str) -> Asked<'static> {
        Asked { outline, stands_for: None, kept: Some(short) }
    }

    /// An outline that stands for another, the name it is counted by and the short name of its shape.
    const fn approximate(outline: Outline, name: &'static str, short: &'static str) -> Asked<'static> {
        Asked { outline, stands_for: Some(name), kept: Some(short) }
    }
}

/// Reads the brackets of a node at `cursor`, with the label in them. `None` when no bracket stands there. A field before the label is left out, and counted in `notes`.
pub(crate) fn bracketed<'a>(cursor: &mut Cursor<'a>, notes: &mut Notes) -> Result<Option<(Asked<'static>, Written<'a>)>, Refusal> {
    let opened = cursor.at;
    let Some(brackets) = BRACKETS.iter().find(|brackets| cursor.eat(brackets.open)) else { return Ok(None) };
    if brackets.open == "[" && cursor.eat("|") {
        let wanted = || Refusal::syntax(opened, "a node with a field is written [|name:value|text], as in [|borders:lr|text]");
        notes.add(class::METADATA_IGNORED, field(cursor).ok_or_else(wanted)?);
    }
    let quoted = Written::quoted(cursor)?;
    let text = cursor.at;
    loop {
        let end = cursor.at;
        if let Some((_, asked)) = brackets.closes.iter().find(|(close, _)| cursor.eat(close)) {
            let text = cursor.between(text, end);
            let label = match quoted {
                Some(quoted) => quoted.followed_by(text),
                None => Written::plain(text),
            };
            return Ok(Some((*asked, label)));
        }
        match cursor.peek() {
            None => return Err(Refusal::syntax(opened, "the bracket of the node is not closed")),
            Some('[' | ']' | '(' | ')' | '{' | '}' | '|' | '"') => {
                return Err(Refusal::syntax(opened, "a bracket, a bar or a quote in the text of a node needs the whole text in double quotes"));
            }
            Some(c) => cursor.take(c.len_utf8()),
        };
    }
}

/// Takes `name:value|`, which stands between `[|` and the text of a node. → the field's name.
fn field<'a>(cursor: &mut Cursor<'a>) -> Option<&'a str> {
    let word = |cursor: &mut Cursor<'a>| cursor.take(ident::start(cursor.rest()).len());
    let name = word(cursor);
    let is_whole = cursor.eat(":") && !word(cursor).is_empty() && cursor.eat("|");
    (!name.is_empty() && is_whole).then_some(name)
}

/// Whether no master of the drawing has `outline`, so that its shape has geometry of its own.
fn is_own(outline: Outline) -> bool {
    matches!(outline, Outline::Asymmetric | Outline::LeanLeft | Outline::Trapezoid | Outline::DoubleCircle | Outline::FlippedTriangle | Outline::Text)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/outline/tests.rs"]
mod tests;
