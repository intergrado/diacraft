//! The look of the characters the Format Painter picked up in an open text, and what is being selected to paint with it (`docs/commands/format.md`). The box
//! reads the pointer and the keys and changes the second (`edit/typing/text/draw/painter_words.rs`).

use egui::Pos2;
use serde_json::{Map, Value};

/// The characters' look the painter holds, and the selection it waits on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Words {
    /// The letter keys of `text.format` that make characters look as the source did.
    pub(crate) format: Map<String, Value>,
    pub(crate) gesture: Gesture,
}

/// What the person has done to the text since the last paint.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Gesture {
    #[default]
    Idle,
    /// The primary button is down on the text, at `at`, with Shift held or not.
    Pressed { at: Pos2, shift: bool },
    /// It came up at `time`, in the pass `pass`. A `dragged` release selected by itself; a click waits until no second press can follow.
    Released { at: Pos2, time: f64, pass: u64, dragged: bool, several: bool },
    /// The keyboard selected: the paint comes when Shift, Ctrl and Command are let go.
    Keys,
}

impl Words {
    pub(crate) fn new(format: Map<String, Value>) -> Words {
        Words { format, gesture: Gesture::Idle }
    }
}
