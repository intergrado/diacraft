//! What the window does after a command: the notice it says and the state it follows.

use diacraft_engine::{EngineError, Result};
use diacraft_i18n::{filled, reason, tl, tn};
use serde_json::Value;

use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::window::sentence::sentence;

/// The most characters of the words of one step of a batch that are shown with the count after them: the status bar's notice is one line cut at its length, and the count is
/// never the part that is cut.
const MAX_STEP_CHARS: usize = 340;

/// What the answer of a command says in the status bar, and where the words stay.
struct Note {
    words: String,
    place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// About the window, or about something done.
    Window,
    /// About the drawing open: another drawing takes it away.
    Drawing,
    /// Why a lock, or a rule of the engine, passed over a shape: kept until the outermost command has ended, whatever window command wrapped the engine's.
    Kept,
}

impl DiacraftApp {
    /// [`DiacraftApp::execute`] of one command, at any depth.
    pub(super) fn execute_one(&mut self, id: &str, params: &Value) -> Result<Value> {
        // A command finds the shapes where they are (`canvas/glide.rs`).
        if self.ui.exec_depth == 1 {
            self.end_glides();
        }
        // The simulation view keeps the drawing as it is (`features/simulation/lock.rs`).
        if let Some(reason) = self.refused_call(id, params) {
            return Err(EngineError::Disabled { cmd: id.to_owned(), reason });
        }
        // In the window of a group, what lays a page out is refused, and what shows or changes a page goes on in the window of the page (`window/drawing_views/group_view/commands.rs`).
        self.follow_to_the_page(id, params);
        // A command that keeps the editor open sends what was typed, and the editor opens again where it was (`edit/typing/kept_open.rs`).
        let kept = self.editor_kept_open(id, params);
        // A label being typed is sent before a command changes the drawing or the page on view. Copy and Cut of characters selected
        // in the box are the box's own.
        if crate::commands::ends_text_edit(id) && !self.acts_on_the_box_text(id) {
            self.commit_pending_text();
        }
        // An Undo of a command that closed the text editor opens it again (`edit/typing/reopen.rs`): what it closed is read before the step is taken back.
        let reopen = self.editor_to_reopen(id, params);
        // The views are where the drawing is before the command, so that they follow what the command has Auto Size carry, and no more.
        self.follow_carried_pages();
        let revision = self.session.revision();
        // A command that puts another drawing in the place of the one in front: what is kept of it is taken before it goes.
        let replaced = self.before_a_replacement(id);
        let glide = self.before_a_glide(id);
        let windows = self.run_window_command(id, params).or_else(|| self.import_rules_from_drawing(id, params));
        let result = match windows.or_else(|| self.snap_settings_with_the_persons(id, params)) {
            Some(result) => result,
            None => self.execute_in_engine(id, params),
        };
        // The window of the document that is active now is in front before anything is read of the document (`window/drawing_views/documents.rs`).
        self.follow_documents();
        self.after_command(id, params, &result);
        self.after_a_replacement(replaced);
        if let Ok(answer) = &result
            && self.session.revision() != revision
        {
            self.step_was_made(id);
            self.repeat_saw(id, params, answer);
            if let Some(before) = glide {
                self.glide_from(before);
            }
        }
        // The editor left open comes first: where it cannot open again, an Undo may open the one that its step closed.
        if let Some(kept) = kept {
            self.open_editor_where_it_was(&kept);
        }
        if let Some(editor) = reopen.filter(|_| result.is_ok() && !self.ui.edit.editing_text()) {
            self.open_editor_again(&editor, None);
        }
        result
    }

    /// Runs once the outermost command has ended, whatever its answer and whatever commands it ran: what was selected before the steps it made is told to the history, and what they left to be
    /// said is said.
    pub(super) fn outermost_ended(&mut self, id: &str, params: &Value, result: &Result<Value>) {
        self.step_ends();
        // The window of a group that is gone closes, whatever took the group away.
        self.settle_group_windows();
        self.repeat_ended(id);
        // A command that needs a stencil's file that has not come waits for it, and runs again when it has (`stencil_host.rs`).
        if let Err(error @ EngineError::NotLoaded { .. }) = result {
            self.wait_for_stencil(id, params, error);
        }
        // A command that selects, or that shows another page or drawing, forgets the click a paste would go to.
        self.forget_stale_click();
        // The outer command has cleared the previous notice. Show the notes gathered by its inner commands: what a lock made a command pass over is said now, whatever window
        // command wrapped the engine's.
        let kept = self.ui.take_kept_notes();
        if !kept.is_empty() {
            self.set_notice(&kept.join(" "));
        }
    }

    /// Runs after one command, whatever its answer: follows what a save means for the recovery copy, clears the notice something done takes
    /// away, then says the command's names and follows the window state the answer changes.
    pub(crate) fn after_command(&mut self, id: &str, params: &Value, result: &Result<Value>) {
        // Something done takes away the notice it follows (`notice.rs`), before what this command says itself is put in its place.
        if result.is_ok() {
            if let ("file.save" | "file.save_as", Ok(done)) = (id, result) {
                self.recovery_after_save(done);
            }
            // The page that a step went to is shown as part of that step, whose words stay.
            if !self.shows_page_of_step() {
                self.notice_after_command(id);
            }
        }
        if let Ok(value) = result {
            self.notes_of(id, params, value);
        }
        self.follow_command(id, params, result);
    }

    /// Puts in the status bar what the command's answer says of itself, and notes what a stencil command changed.
    fn notes_of(&mut self, id: &str, params: &Value, value: &Value) {
        if id == "command.batch" {
            self.notes_of_batch(params, value);
        } else {
            self.say_window_words(id);
            for note in said_by(id, value) {
                self.say(note);
            }
            self.note_stencils(id, params, value);
        }
        // What the follow rules of the garden and panel said of an edit, in the status bar (`follow_notice.rs`): a batch's rules speak on its own answer.
        self.note_follow(value);
        self.note_routing(value);
    }

    /// What routing could not do in an edit: a page too large to be read whole, which the engine says once, and the connectors and groups it gave up,
    /// which each command that gives some up says. A window command that wraps an engine one takes the notice away when it succeeds (`window/notice.rs`): both are kept until
    /// the outermost command has ended, the page's words first.
    fn note_routing(&mut self, answer: &Value) {
        let page = page_cut_words(answer);
        let gave_up = self.ui.given_up.take_in(answer);
        if page.is_none() && !gave_up {
            return;
        }
        if page.is_some() {
            self.ui.page_cut_note = page;
        }
        let words: Vec<String> = [self.ui.page_cut_note.clone(), self.ui.given_up.words()].into_iter().flatten().collect();
        self.set_notice(&words.join(" "));
    }

    /// What each step of a batch said of itself, and what a stencil step changed, as if the step had been sent alone. The status bar shows the words of the first step that had some,
    /// and how many more had.
    fn notes_of_batch(&mut self, params: &Value, value: &Value) {
        let mut said = Vec::new();
        self.steps_of_batch(params, value, &mut said);
        // What the engine says of the whole batch (the `SETF` calls it dropped past the caps) is on the batch's own answer.
        said.extend(main_note(said_by("command.batch", value)));
        let more = said.len().saturating_sub(1);
        let Some(mut first) = said.into_iter().next() else { return };
        if more > 0 {
            first.words = format!("{} {}", cut(first.words), and_more(more));
        }
        self.say(first);
    }

    /// The notes of the steps of a batch with the params `params` and the answer `value`, one for each step that has words, in order; a batch in a batch is read the same way.
    fn steps_of_batch(&mut self, params: &Value, value: &Value, said: &mut Vec<Note>) {
        let steps = params.get("commands").and_then(Value::as_array).into_iter().flatten();
        let answers = value.get("results").and_then(Value::as_array).into_iter().flatten();
        for (step, answer) in steps.zip(answers) {
            let Some(id) = step.get("command").and_then(Value::as_str) else { continue };
            let params = step.get("params").unwrap_or(&Value::Null);
            if id == "command.batch" {
                self.steps_of_batch(params, answer, said);
                continue;
            }
            said.extend(main_note(said_by(id, answer)));
            self.note_stencils(id, params, answer);
        }
    }

    /// What a window command that wraps an engine one left to be said.
    fn say_window_words(&mut self, id: &str) {
        // What a picture inserted by the window command, or a change of the Org Chart tab, says of itself goes in the place of the notice the command took away.
        if matches!(id, "window.insertPicture" | "window.orgChartDo" | "window.dropFiles") {
            self.say_picture_note();
        }
        // So does what Change Shape left as it was, what Align's move locks held, what a group's lock kept in it, why Auto Align left a selection, how many shapes Select All left out, and what a shape operation left as it was or took with a group.
        if (id.starts_with("operations.")
            || matches!(
                id,
                "arrange.changeShape"
                    | "arrange.align"
                    | "arrange.convert_to_group"
                    | "arrange.ungroup"
                    | "arrange.remove_from_group"
                    | "window.autoAlign"
                    | "window.autoAlignAndSpace"
                    | "edit.selectAll"
            ))
            && let Some(note) = self.ui.change_note.take()
        {
            self.set_notice(&note);
        }
        // So does why Feedback opened nothing (`help/feedback.rs`).
        if id == "app.feedback"
            && let Some(note) = self.ui.help.said.take()
        {
            self.set_notice(&note);
        }
        // So does what a doubling or a halving of connection points did (`edit/connectors/conn_edges.rs`).
        if id == "window.connectionPointsDo"
            && let Some(note) = self.ui.points_note.take()
        {
            self.set_notice(&note);
        }
        // So does how the run of a process ended that the command stopped (`features/simulation/stepping.rs`).
        self.say_simulation_note(id);
    }

    fn say(&mut self, note: Note) {
        match note.place {
            Place::Window => self.set_notice(&note.words),
            Place::Drawing => self.set_drawing_notice(&note.words),
            Place::Kept => {
                self.set_notice(&note.words);
                self.ui.lock_note = Some(note.words);
            }
        }
    }

    /// Follows what a stencil command changed: the open stencils and their Quick Shapes.
    fn note_stencils(&mut self, id: &str, params: &Value, value: &Value) {
        match id {
            "stencil.open" => self.noted_stencil_open(params, value),
            "stencil.close" => self.noted_stencil_close(params),
            "stencil.new" => self.noted_stencil_new(value),
            "stencil.save_as" => self.noted_stencil_save_as(params, value),
            // The Quick Shapes of a stencil changed (by the window, a program or a batch): the list that holds them is read again.
            "stencil.add_quick" | "stencil.remove_quick" | "stencil.reset" => self.ui.stencils.forget_list(),
            _ => {}
        }
        // The list of My Shapes says which of its files are open and editable, and these change it or what it says.
        if matches!(id, "stencil.open" | "stencil.close" | "stencil.edit" | "stencil.save" | "stencil.save_as" | "master.add_to_my_shapes") {
            self.ui.stencils.my_shapes.list = None;
        }
    }

    /// Follows in the window the state the command changed: a drawing Auto Size carried, a new or opened drawing, the selection after an undo,
    /// the page a duplicate shows, and the drawing's window settings.
    fn follow_command(&mut self, id: &str, params: &Value, result: &Result<Value>) {
        self.follow_carried_pages();
        if let Err(EngineError::Internal { cmd, msg }) = result {
            // i18n: {cmd}: the command's id, as "shape.drop"; {msg}: what the program said, in English.
            let form = tl!("internal error in `{cmd}`: {msg} (the document was left as it was; please report this bug)");
            self.set_notice(&filled(form, &[("cmd", cmd), ("msg", msg)]));
        }
        if let (Ok(value), true) = (result, id == "file.new") {
            self.new_drawing_took_over(value);
        }
        // An Undo selects again what was selected before the step, and a Redo what was selected just after it, whatever route it came by.
        if let (Ok(value), "edit.undo" | "edit.redo") = (result, id) {
            self.step_was_undone();
            // In the window of a master that the Undo opened nothing is selected: the shapes the answer names are the drawing's.
            if value.get("master_window").is_none_or(|window| window.get("document").is_none()) {
                self.select_after_undo(value);
            }
        }
        // A copy of a page is the page on view (Duplicate This Page; the page tab's Duplicate): the way a page chosen by its tab is.
        if let (Ok(value), "page.duplicate") = (result, id)
            && let Some(copy) = id_of(value, "id")
        {
            self.ui.page = Some(copy);
        }
        if let (Ok(value), true) = (result, id == "file.open") {
            let from = params.get("path").and_then(Value::as_str).map(std::path::Path::new);
            self.count_a_new_drawing(value);
            self.began_opened_drawing(value, from);
        }
        // The boxes of View are each window's and the drawing's set is the first window's: a command that changed what the drawing holds (a batch, a program's
        // `window.settings.set`) has that window show it.
        self.followed_window_settings(id, params, result.is_ok());
    }
}

/// What `value`, the answer of the command `id`, says, in the order the status bar takes it (the last stays). The words are read in English, as the engine wrote them, and then
/// said in the display language.
fn said_by(id: &str, value: &Value) -> Vec<Note> {
    let mut said = Vec::new();
    let mut note = |words: &str, place: Place| said.push(Note { words: words.to_owned(), place });
    // The `SETF` calls an edit dropped past the caps ("dropped with a note") are said in the status bar, in the words the engine puts in the answer's notes: a person
    // who typed a call that sets itself off sees that it stopped, and why.
    if let Some(dropped) = value.get("setf_dropped").and_then(Value::as_u64) {
        note(&reason(&diacraft_engine::setf_dropped_words(dropped)), Place::Window);
    }
    // The kind of a new flow that is no sequence flow. What an `.odg` file would not keep of the connector is said after it, and is what stays.
    if let Some(words) = flow_words(id, value) {
        note(words, Place::Window);
    }
    // An Undo of an Update that did not open the master's window with the changes says why.
    if let Some(words) = value.get("master_window").and_then(|window| window.get("says")).and_then(Value::as_str) {
        note(&reason(words), Place::Window);
    }
    // What a command warns of on a drawing saved as an `.odg` (a shape or a connector the `.odg` save does not write yet) is in the status bar, where the
    // save's own refusal would show it too late.
    if matches!(id, "shape.drop" | "connector.add" | "connector.style")
        && let Some(warning) = value.get("warnings").and_then(Value::as_array).and_then(|w| w.first()).and_then(Value::as_str)
    {
        note(&reason(warning), Place::Drawing);
    }
    // A change of an event's type that its trigger could not follow says why (`shapedata.set`, as the Shape Data window and pane enter a value): the menu's item says it through its
    // own answer. An import of employees says how many of their values it cut.
    if matches!(id, "shapedata.set" | "orgchart.import") {
        for words in value.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            note(&reason(words), Place::Window);
        }
    }
    // A drain part that joined another without its size, or that no longer has the size of an end it is joined to, says so.
    let joined = matches!(id, "shape.drop" | "shape.move" | "shape.move_by") && value.get("fitted").is_some();
    if joined || id == "connector.reconnect" {
        for words in value.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            note(&reason(words), Place::Window);
        }
    }
    // A shape dropped or moved on a connector that could not be split says why. The notes said for a part that joined hold these words already.
    if !joined && matches!(id, "shape.drop" | "shape.move" | "shape.move_by") {
        let notes = value.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
        for words in notes.filter(|words| words.starts_with(diacraft_engine::draw::NOT_SPLIT)) {
            note(&sentence(&reason(words)), Place::Window);
        }
    }
    // Edit Stencil reads the file again: one that changed on the disk since it was opened is edited as it is now, and the person hears of it.
    if id == "stencil.edit" && value.get("changed_on_disk").and_then(Value::as_bool) == Some(true) {
        let name = value.get("name").and_then(Value::as_str).unwrap_or_default();
        note(&filled(tl!("{name} changed on the disk after it was opened: it is edited as it is now."), &[("name", name)]), Place::Window);
    }
    if let Some(words) = paste_words(id, value) {
        note(&words, Place::Window);
    }
    // A move that left a member or a callout a GUARD holds where it was says which, in the status bar: a person who dragged a container sees why
    // a shape stayed behind.
    if matches!(id, "shape.move" | "shape.move_by")
        && value.get("left").is_some()
        && let Some(guard) =
            value.get("notes").and_then(Value::as_array).and_then(|notes| notes.iter().filter_map(Value::as_str).find(|n| n.contains("GUARD")))
    {
        note(&reason(guard), Place::Window);
    }
    // A member dragged out of a locked container moves and stays its member, which the status bar says once: the shape left the box, so a later move says nothing.
    if matches!(id, "shape.move" | "shape.move_by")
        && value.get("kept").is_some()
        && let Some(kept) = value
            .get("notes")
            .and_then(Value::as_array)
            .and_then(|notes| notes.iter().filter_map(Value::as_str).find(|n| n.contains("stays a member")))
    {
        note(&sentence(&reason(kept)), Place::Window);
    }
    // The shapes of several whose field does not take the value typed or chosen keep their own: the status bar counts them and says why, and what a lock said
    // of others after them.
    if id == "shapedata.set"
        && let Some(words) = own_value_words(value)
    {
        note(&words, Place::Kept);
    }
    // A command a lock made pass over a shape (a move a shape's move locks held: a drag, an arrow key, Size & Position, Align; and every route of the other
    // Protection locks: a resize, a flip, a turn, a format, an ungroup) says why in the status bar, in the engine's words, once the
    // outermost command has ended: the window holds no rule of its own. A command a lock refused whole is no `Ok` answer but an error: its words
    // are shown by the caller, as for any refusal, with the selection kept and no dialog. Reverse Ends says as much of an end it left as it was,
    // and of a flow that BPMN does not allow the other way round.
    // A delete or a cut that left shapes for their lock against deletion alone says nothing in the window.
    let left_alone = (value.get("locked").is_some_and(Value::is_array) && value.get("quiet").is_none())
        || (id == "connector.reverse_ends" && ["skipped", "forbidden", "geometry_kept"].iter().any(|key| value.get(*key).is_some()));
    if left_alone && let Some(says) = value.get("says").and_then(Value::as_str) {
        note(&reason(says), Place::Kept);
    }
    // Add Simulation Rows says how many of the shapes selected it passed over.
    if id == "simulation.rows_add"
        && let Some(skipped) = value.get("skipped").and_then(Value::as_u64).filter(|skipped| *skipped > 0)
    {
        note(&tn!(skipped, "{n} shape was passed over.", "{n} shapes were passed over."), Place::Window);
    }
    // The shapes that keep their own sketch setting when the drawing is switched, in the engine's words (`hand-drawn.md`).
    if id == "document.sketch"
        && let Some(says) = value.get("says").and_then(Value::as_str)
    {
        note(&reason(says), Place::Drawing);
    }
    said
}

/// How many shapes a paste, or a copy to a page's tab, left out and why (`docs/commands/clipboard.md` "What cannot leave its page"), and that a paste from another drawing brought whole documents,
/// in one note; `None` when there is nothing of these to say.
fn paste_words(id: &str, value: &Value) -> Option<String> {
    if !matches!(id, "edit.paste" | "shape.transfer_page") {
        return None;
    }
    let notes = value.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    let is_said =
        |words: &&str| words.contains(diacraft_engine::draw::LEFT_OUT_OF_A_PASTE) || diacraft_engine::draw::BROUGHT_WHOLE_DOCUMENTS.contains(words);
    let said: Vec<String> = notes.filter(is_said).map(|words| sentence(&reason(words))).collect();
    (!said.is_empty()).then(|| said.join(" "))
}

/// What a person is told of the shapes of `shapedata.set` that kept their own value (`kept`), with what a lock said of others (`says`); `None` where all
/// took it.
fn own_value_words(answer: &Value) -> Option<String> {
    let kept = answer.get("kept")?.as_array()?;
    let mut words: Vec<String> = kept
        .iter()
        .filter_map(|shapes| {
            let count = u64::try_from(shapes.get("ids")?.as_array()?.len()).unwrap_or(u64::MAX);
            let form = tn!(count, "{n} shape kept its own value: {why}", "{n} shapes kept their own value: {why}");
            Some(filled(&form, &[("why", &reason(shapes.get("why")?.as_str()?))]))
        })
        .collect();
    words.extend(answer.get("says").and_then(Value::as_str).map(|says| reason(says).into_owned()));
    (!words.is_empty()).then(|| words.join(" "))
}

/// What a person is told of the flow that the Connector tool or AutoConnect drew on a BPMN page, read from `flow` of the answer; `None` for a sequence flow and for a plain connector.
fn flow_words(id: &str, value: &Value) -> Option<&'static str> {
    if !matches!(id, "connector.add" | "connector.autoconnect") {
        return None;
    }
    match value.get("flow").and_then(Value::as_str)? {
        "message" => Some(tl!("Drawn as a message flow, since the two shapes are in different pools.")),
        "association" => Some(tl!("Drawn as an association.")),
        _ => None,
    }
}

/// The words about pages read in part for routing that `answer` holds, in `notes` or in `groups_left` with the kind `page`, each once and in the display language; `None` where
/// it holds none.
fn page_cut_words(answer: &Value) -> Option<String> {
    let notes = answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    let notes = notes.filter(|words| words.starts_with(diacraft_engine::draw::PAGE_CUT_START));
    let left = answer.get("groups_left").and_then(Value::as_array).into_iter().flatten();
    let left = left.filter(|one| one.get("kind").and_then(Value::as_str) == Some("page"));
    let mut said: Vec<&str> = notes.chain(left.filter_map(|one| one.get("why").and_then(Value::as_str))).collect();
    said.dedup();
    (!said.is_empty()).then(|| said.into_iter().map(reason).collect::<Vec<_>>().join(" "))
}

/// The one note of an answer that the status bar is left showing: a kept one, else the last.
fn main_note(mut said: Vec<Note>) -> Option<Note> {
    let kept = said.iter().position(|note| note.place == Place::Kept);
    match kept {
        Some(at) => Some(said.swap_remove(at)),
        None => said.pop(),
    }
}

/// `words` cut to [`MAX_STEP_CHARS`], so that the count after them stays on the notice.
fn cut(words: String) -> String {
    if words.chars().count() <= MAX_STEP_CHARS {
        return words;
    }
    words.chars().take(MAX_STEP_CHARS).chain(std::iter::once('\u{2026}')).collect()
}

/// How many more steps of a batch had words.
fn and_more(more: usize) -> String {
    // i18n: After the words of the first command of a batch that had some: how many more commands of the batch had.
    tl!("(and {n} more)").replace("{n}", &more.to_string())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/app/execute/tests.rs"]
mod tests;
