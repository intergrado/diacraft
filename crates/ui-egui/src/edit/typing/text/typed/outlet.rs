//! Where the commands of a closed text box go, and in what order: the window's session when the box is left, or a trial copy of it, which a recovery copy is taken from while the box stays open
//! (`unsent.rs`). One order of commands for both, so that the copy holds what leaving the box would make.

use diacraft_engine::draw::shown_text_view;
use serde_json::{Value, json};

use super::{Changes, Step};
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::edit::typing::text::NewBox;
use crate::edit::typing::text::box_format::new_box_params;

/// Where the commands of a closed box are run.
pub(in crate::edit::typing::text) trait Outlet {
    /// The characters shape `id` of `page` shows.
    fn shown(&self, page: u32, id: u32) -> Option<String>;

    /// Runs a command that may be refused and then tried another way: nothing is said of the refusal. → its answer, none where it was refused.
    fn try_send(&mut self, command: &str, params: Value) -> Option<Value>;

    /// Runs a command whose refusal is told.
    fn send(&mut self, command: &str, params: Value) -> Option<Value>;
}

impl Outlet for DiacraftApp {
    fn shown(&self, page: u32, id: u32) -> Option<String> {
        self.session.document().and_then(|doc| shown_text_view(doc, page, id)).map(|view| view.chars)
    }

    fn try_send(&mut self, command: &str, params: Value) -> Option<Value> {
        self.execute(command, &params).ok()
    }

    fn send(&mut self, command: &str, params: Value) -> Option<Value> {
        self.run_edit(command, &params)
    }
}

/// Makes the box `new` with the characters typed and their formats (`text.box`), if there are any characters. → the box made.
pub(in crate::edit::typing::text) fn make_new_box(out: &mut impl Outlet, page: u32, new: NewBox, typed: &Changes) -> Option<u32> {
    let params = new_box_params(page, new, typed)?;
    out.send("text.box", params).and_then(|answer| id_of(&answer, "id"))
}

/// Sends what was typed to shape `id` of `page`: each of `steps` as the command it is, and where one is refused (a program may have changed the text or locked it while the box was open), or
/// where `in_one` is set, all that is typed as one command, `whole`.
pub(in crate::edit::typing::text) fn send_words<'a>(
    out: &mut impl Outlet,
    (page, id): (u32, u32),
    mut steps: impl Iterator<Item = &'a Step>,
    in_one: bool,
    whole: &Changes,
) {
    if in_one || !steps.all(|step| send_step(out, page, id, step)) {
        send_whole(out, page, id, whole);
    }
}

/// Makes the step `step` on the text of shape `id`. → whether it was made.
fn send_step(out: &mut impl Outlet, page: u32, id: u32, step: &Step) -> bool {
    let Some(chars) = out.shown(page, id) else { return false };
    let Some((command, mut params)) = step.command(&chars) else { return false };
    params.insert("id".to_owned(), json!(id));
    params.insert("page".to_owned(), json!(page));
    out.try_send(command, params.into()).is_some()
}

/// Sends the changes `typed` of the text of shape `id`, each place that changed as a range of its own, as one command and one step.
fn send_whole(out: &mut impl Outlet, page: u32, id: u32, typed: &Changes) {
    let Some(chars) = out.shown(page, id) else { return };
    let Some(mut params) = typed.params(&chars) else { return };
    params.insert("id".to_owned(), json!(id));
    params.insert("page".to_owned(), json!(page));
    out.send("shape.set_text", params.into());
}
