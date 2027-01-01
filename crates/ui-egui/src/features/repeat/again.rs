//! Repeat: the record made again, through the commands, locks and refusals of the first time.

use diacraft_engine::draw::text_write_refusal;
use diacraft_engine::{EngineError, Result, find_command, param_keys};
use serde_json::{Map, Value, json};

use super::{Action, Record};
use crate::answer::{id_of, ids_of};
use crate::app::DiacraftApp;
use crate::features::format::OnView;

/// The window's command that repeats.
const ID: &str = "edit.repeat";

impl DiacraftApp {
    /// `edit.repeat`: the last thing a person did, once more, as a step of its own → `{label}`, the step's name. A refusal makes no step and leaves the record.
    pub(crate) fn repeat_again(&mut self) -> Result<Value> {
        let Some(record) = self.current_record() else { return Err(refused("there is nothing to repeat")) };
        let (command, label, action) = (record.command, record.label.clone(), record.action.clone());
        let next = self.without_recording(|app| app.go_again(&action, &label))?;
        if self.records_for_repeat()
            && let Some((mark, _)) = self.session.newest_change()
        {
            self.ui.repeat.record = Some(Record { command, generation: self.ui.generation, mark, label: label.clone(), action: next });
        }
        Ok(json!({ "label": &*label }))
    }

    /// Runs `action`, whose first time made a step named `label` → what the next repeat does.
    fn go_again(&mut self, action: &Action, label: &str) -> Result<Action> {
        match action {
            Action::Make { command, params } => self.make_again(command, params)?,
            Action::Copy { dx, dy } => self.copy_again(None, (*dx, *dy))?,
            Action::Paste => self.copy_again(Some(label), (None, None))?,
            Action::Picture { page, id } => return self.picture_again((*page, *id), label),
            Action::Words(text) => self.words_again(text, label)?,
            Action::Symbol { text, font } => self.symbol_again(text, font.as_deref(), label)?,
            Action::Change { command, params } => self.change_again(command, params, label)?,
        }
        Ok(action.clone())
    }

    /// The command that made the shapes, on the page on view: the shapes are selected, and a drop by a person asks what a drop asks.
    fn make_again(&mut self, command: &'static str, params: &Value) -> Result<()> {
        let page = self.page_for_repeat()?;
        let zoom = self.cx_of(page).map(|cx| cx.view.scale());
        let (command, params) = Action::on(command, params, page, zoom);
        let answer = self.execute(command, &params)?;
        let person = !self.in_control_request;
        match command {
            "shape.drop" if person => {
                self.finish_drop(page, &answer);
            }
            "command.batch" if person => self.finish_insert(page, &answer),
            _ => {
                let ids = made_by(&answer);
                self.show_repeated(page, &ids);
                self.after_user_copy(page, &ids);
            }
        }
        Ok(())
    }

    /// One copy more of the shapes selected, `by` as far as the first copy went. With `label` the step has that name instead of Duplicate's.
    fn copy_again(&mut self, label: Option<&str>, by: (Option<f64>, Option<f64>)) -> Result<()> {
        let (page, ids) = self.selection_target(ID)?;
        let mut params = json!({ "ids": ids, "page": page });
        let zoom = self.cx_of(page).map(|cx| cx.view.scale());
        for (key, value) in [("dx", by.0), ("dy", by.1), ("zoom", zoom)] {
            if let (Some(value), Some(map)) = (value, params.as_object_mut()) {
                map.insert(key.to_owned(), json!(value));
            }
        }
        let answer = self.run_as("shape.duplicate", params, label)?;
        let ids = ids_of(&answer, "ids");
        self.show_repeated(page, &ids);
        self.after_user_copy(page, &ids);
        Ok(())
    }

    /// One picture more, the same as `made` (a page and a shape of it): at the same place on the page on view.
    fn picture_again(&mut self, made: (u32, u32), label: &str) -> Result<Action> {
        let (source, id) = made;
        let page = self.page_for_repeat()?;
        let (command, params) = if page == source {
            ("shape.duplicate", json!({ "ids": [id], "dx": 0.0, "dy": 0.0, "page": page }))
        } else {
            ("shape.transfer_page", json!({ "ids": [id], "page": source, "to": page, "copy": true }))
        };
        let answer = self.run_as(command, params, Some(label))?;
        let ids = ids_of(&answer, "ids");
        self.show_repeated(page, &ids);
        Ok(Action::Picture { page, id: ids.first().copied().unwrap_or(id) })
    }

    /// The words `text` in each shape selected, in place of their own.
    fn words_again(&mut self, text: &str, label: &str) -> Result<()> {
        let (page, ids) = self.selection_target(ID)?;
        let doc = self.session.document();
        if let Some(why) = ids.iter().find_map(|id| doc.and_then(|doc| text_write_refusal(doc, page, *id))) {
            return Err(refused(&why));
        }
        let each: Vec<Value> = ids.iter().map(|id| json!({ "id": id, "page": page, "text": text })).collect();
        self.run_on_each("shape.set_text", each, label)
    }

    /// The character `text` at the end of the text of each shape selected.
    fn symbol_again(&mut self, text: &str, font: Option<&str>, label: &str) -> Result<()> {
        let (page, ids) = self.selection_target(ID)?;
        let each: Vec<Value> = ids
            .iter()
            .map(|id| {
                let mut params = json!({ "id": id, "page": page, "text": text });
                if let (Some(font), Some(map)) = (font, params.as_object_mut()) {
                    map.insert("font".to_owned(), json!(font));
                }
                params
            })
            .collect();
        self.run_on_each("text.insert", each, label)
    }

    /// The change `command` with `params` on the shapes selected, in place of those it named. With nothing selected, a format or a batch of formats alone
    /// becomes `document.next_format`, with the same keys and step name, for the shapes drawn next.
    fn change_again(&mut self, command: &'static str, params: &Value, label: &str) -> Result<()> {
        if matches!(self.selection_on_view(), OnView::Nothing)
            && let Some(page) = self.current_page()
            && let Some(next) = next_format_params(command, params, label, page)
        {
            return self.execute("document.next_format", &next).map(|_| ());
        }
        let (page, ids) = self.selection_target(ID)?;
        let zoom = self.cx_of(page).map(|cx| cx.view.scale());
        let (command, mut params) = Action::on(command, params, page, zoom);
        if command == "command.batch" {
            for step in params.get_mut("commands").and_then(Value::as_array_mut).into_iter().flatten() {
                if let Some(step) = step.get_mut("params").and_then(Value::as_object_mut) {
                    step.insert("ids".to_owned(), json!(ids));
                }
            }
            return self.execute(command, &params).map(|_| ());
        }
        let one = params.get("id").is_some() && params.get("ids").is_none();
        let with = |key: &str, value: Value| {
            let mut params = params.clone();
            if let Some(map) = params.as_object_mut() {
                map.insert(key.to_owned(), value);
            }
            params
        };
        if !one {
            return self.execute(command, &with("ids", json!(ids))).map(|_| ());
        }
        let each = ids.iter().map(|id| with("id", json!(id))).collect();
        self.run_on_each(command, each, label)
    }

    /// Runs `command` once for one of `each`, and as one step named `label` for several.
    fn run_on_each(&mut self, command: &str, each: Vec<Value>, label: &str) -> Result<()> {
        if let [one] = each.as_slice() {
            return self.execute(command, one).map(|_| ());
        }
        let steps: Vec<Value> = each.into_iter().map(|params| json!({ "command": command, "params": params })).collect();
        self.execute("command.batch", &json!({ "commands": steps, "label": label })).map(|_| ())
    }

    /// Runs `command`: with `label`, as a step of that name → the command's own answer.
    fn run_as(&mut self, command: &str, params: Value, label: Option<&str>) -> Result<Value> {
        let Some(label) = label else { return self.execute(command, &params) };
        let mut answer = self.execute("command.batch", &json!({ "commands": [{ "command": command, "params": params }], "label": label }))?;
        Ok(answer.get_mut("results").and_then(|results| results.get_mut(0)).map(Value::take).unwrap_or_default())
    }

    /// The new shapes are selected, as after the first time, and keep their outlines until the picture shows them.
    fn show_repeated(&mut self, page: u32, ids: &[u32]) {
        if ids.is_empty() {
            return;
        }
        self.select(ids);
        self.keep_preview(page, ids);
    }

    fn page_for_repeat(&mut self) -> Result<u32> {
        self.current_page().ok_or_else(|| refused("no document open"))
    }
}

/// The params of `document.next_format` for a record of `shape.format`, `text.format` or a batch of those alone, when every format key is one
/// `document.next_format` takes; without the shapes and page of the first, with `page` and `label` as now.
fn next_format_params(command: &str, params: &Value, label: &str, page: u32) -> Option<Value> {
    let spec = find_command("document.next_format")?;
    let allowed = param_keys(spec.params).ok()?;
    let mut out = Map::new();
    if command == "command.batch" {
        let steps = params.get("commands")?.as_array()?;
        if steps.is_empty() {
            return None;
        }
        for step in steps {
            let name = step.get("command")?.as_str()?;
            let values = step.get("params")?;
            collect_format_keys(name, values, &allowed, &mut out)?;
        }
    } else {
        collect_format_keys(command, params, &allowed, &mut out)?;
    }
    if out.is_empty() {
        return None;
    }
    out.insert("page".to_owned(), json!(page));
    out.insert("label".to_owned(), json!(label));
    Some(Value::Object(out))
}

/// Adds the format keys of one step of `shape.format` or `text.format` to `out`, skipping the keys that name shapes, page or step; `None` when a step is
/// another command or a key is not one `document.next_format` takes.
fn collect_format_keys(command: &str, params: &Value, allowed: &[&str], out: &mut Map<String, Value>) -> Option<()> {
    if !matches!(command, "shape.format" | "text.format") {
        return None;
    }
    for (key, value) in params.as_object()? {
        if matches!(key.as_str(), "ids" | "id" | "page" | "label") {
            continue;
        }
        if !allowed.contains(&key.as_str()) {
            return None;
        }
        out.insert(key.clone(), value.clone());
    }
    Some(())
}

/// The shapes the answer of a command that made shapes names: one `id`, or the `id` of each step of a batch.
fn made_by(answer: &Value) -> Vec<u32> {
    let steps = answer.get("results").and_then(Value::as_array);
    match steps {
        Some(steps) => steps.iter().filter_map(|step| id_of(step, "id")).collect(),
        None => id_of(answer, "id").into_iter().collect(),
    }
}

fn refused(reason: &str) -> EngineError {
    EngineError::Disabled { cmd: ID.to_owned(), reason: reason.to_owned() }
}
