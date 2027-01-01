//! Which dialog stands over which: a dialog that comes up stands over the ones that are up, for as long as both are.
//!
//! egui sorts the layers at the end of a pass by whether each asked to be on top, and keeps the order they had among those that did.
//! The press on a dialog and the dialog it opens can come in one pass, and then one that had been up before stays under the one
//! that opens it, for good. A sublayer is put directly above its parent whatever was asked, as a dialog's menus are, and every other
//! layer keeps its place. `modal_place.rs` notes each dialog as it makes it.

use egui::{Context, Id, LayerId};

use crate::app::DiacraftApp;

/// The dialogs that are up.
#[derive(Clone, Default)]
struct Stack {
    /// The pass that `made` belongs to.
    pass: u64,
    /// The dialogs of that pass, in the order in which they were made.
    made: Vec<LayerId>,
    /// The dialogs as they stood at the end of the pass before, bottom first.
    standing: Vec<LayerId>,
}

impl Stack {
    /// Runs `f` on the stack, in the context's memory. A new pass has made no dialog yet.
    fn with<R>(ctx: &Context, f: impl FnOnce(&mut Stack) -> R) -> R {
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|data| {
            let stack = data.get_temp_mut_or_default::<Stack>(Id::unique("dialog_stack"));
            if stack.pass != pass {
                stack.pass = pass;
                stack.made.clear();
            }
            f(stack)
        })
    }

    /// How the dialogs of this pass stand, bottom first: those that were up keep their order, and those that came up stand over
    /// them, in the order in which they were made.
    fn settle(&mut self) -> Vec<LayerId> {
        self.standing.retain(|layer| self.made.contains(layer));
        for layer in &self.made {
            if !self.standing.contains(layer) {
                self.standing.push(*layer);
            }
        }
        self.standing.clone()
    }
}

impl DiacraftApp {
    /// What follows the dialogs of a frame: which stands over which, and what they recorded for F1.
    pub(crate) fn after_dialogs(&mut self, ctx: &Context) {
        stack_dialogs(ctx);
        self.help_take_dialogs(ctx);
        self.uncover_outside(ctx);
    }
}

/// Notes a dialog made in this pass. A dialog made twice is noted once.
pub(super) fn note_dialog(ctx: &Context, layer: LayerId) {
    Stack::with(ctx, |stack| {
        if !stack.made.contains(&layer) {
            stack.made.push(layer);
        }
    });
}

/// Puts each dialog directly above the one that stands under it. egui does it at the end of the pass, so it is called every pass.
fn stack_dialogs(ctx: &Context) {
    let standing = Stack::with(ctx, Stack::settle);
    for (under, over) in standing.iter().zip(standing.iter().skip(1)) {
        ctx.set_sublayer(*under, *over);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/widgets/modal_stack/tests.rs"]
mod tests;
