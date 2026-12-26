//! The notes of a sequence diagram: each an instance of `uml-sequence.note`, as wide and as tall as the plan says, in letters of 8 points.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_mermaid::{Sequence, Step};

use super::maker::{Maker, small_letters};
use super::plan::Plan;
use crate::graphpage::instances::Unmade;
use crate::graphpage::node::{pin, set_size};

const NOTE: &str = "uml-sequence.note";

/// Makes the notes.
pub(super) fn make(maker: &mut Maker, doc: &mut Document, sequence: &Sequence, plan: &Plan) -> Result<(), Unmade> {
    for card in &plan.notes {
        let Some(Step::Note(note)) = sequence.steps.get(card.step) else { continue };
        let mut shape = maker.instance(doc, NOTE, &note.label)?;
        set_size(Arc::make_mut(&mut shape.sheet), (card.width, card.height));
        small_letters(&mut shape);
        pin(&mut shape, maker.at(card.x, card.top + card.height / 2.0));
        maker.push(shape);
    }
    Ok(())
}
