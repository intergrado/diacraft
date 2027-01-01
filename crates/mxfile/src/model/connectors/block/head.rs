//! The measures of one head of a wide arrow, in inches of the drawing.

use super::Kind;
use crate::style::{Key, Style};

/// The size and the width a head has when no style gives them, in px (S-R44).
const SIZE: f64 = 6.0;
const WIDTH: f64 = 20.0;

/// The measures of one head of a wide arrow, in inches of the drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Head {
    /// `startSize` or `endSize`: a third of how long the head is, less the line's weight.
    pub size: f64,
    /// `startWidth` or `endWidth`: how much wider the head is than the body, less the line's weight.
    pub width: f64,
}

impl Head {
    /// The head at the begin (else the end) of a connector of `style` that draw.io draws as `name`, which is a `kind`.
    pub(super) fn of_style(style: &Style, name: &str, kind: Kind, begin: bool) -> Head {
        let (size, width) = if begin { (Key::StartSize, Key::StartWidth) } else { (Key::EndSize, Key::EndWidth) };
        match kind {
            Kind::Link => Head::default(),
            Kind::Straight => Head { size: super::inches(10.0), width: super::inches(WIDTH) },
            Kind::Arrow => {
                let own = (name == "flexArrow").then(|| style.num(width)).flatten();
                Head { size: super::inches(style.num(size).unwrap_or(SIZE)), width: super::inches(own.unwrap_or(WIDTH)) }
            }
        }
    }
}
