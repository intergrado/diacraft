//! The tools: their names, descriptions and schemas, and what each does on a [`Backend`].
//!
//! Seven tools, which are the whole of what an agent needs at this stage. Everything the app can do is a command,
//! so three of them reach the command registry (`command_list`, `command_run`, `command_batch`) and the other
//! four look: at the document (`doc_inspect`), at a page as a picture (`page_picture`) and, with the app attached,
//! at its window (`ui_inspect`, `ui_screenshot`).

mod image;
mod tool_result;

pub use image::Image;
pub use tool_result::ToolResult;

use diacraft_engine::prefs::hidden_escaped;
use diacraft_engine::{MAX_BATCH_STEPS, guard, shown};
use serde_json::{Map, Value, json};

use crate::backend::{Backend, Refused};
use crate::protocol::{MOST_PANIC, MOST_SHOWN};

/// Every tool, in the order `tools/list` gives them.
const TOOLS: &[Tool] = &[
    Tool {
        name: "command_list",
        title: "List commands",
        description: "List the commands: id, label, menu place, shortcut, parameter doc and whether each can run now (disabled_reason says why not). \
                      Every action in DiaCraft is a command. Narrow the list with filter (a case-insensitive part of the id or label), enabled_only, \
                      and brief, which leaves out the parameter docs.",
        read_only: true,
        schema: command_list_schema,
        run: command_list,
        image: None,
    },
    Tool {
        name: "command_run",
        title: "Run a command",
        description: "Run one command by id with its params (an object; the parameter doc from command_list says what it takes). \
                      An unknown parameter is an error that names the nearest known one. A command that fails changes nothing. \
                      The result is the command's own. drawing names one of the open drawings of the window, which stays where it is.",
        read_only: false,
        schema: command_run_schema,
        run: command_run,
        image: None,
    },
    Tool {
        name: "command_batch",
        title: "Run several commands",
        description: "Run commands in order as one undo step, all or nothing: if a step fails, none of them has any effect and the error names the step \
                      (counting from 0). At most 256 steps, all of them in one drawing. A batch needs a document to be open, and results come back in order. These are refused in \
                      a batch, and then none of it has any effect: another batch; edit.undo and edit.redo; file.new, file.open, file.save, \
                      file.save_as, file.check_compatibility, file.export and file.print; report.export; process.document; page.picture; orgchart.export; simulation.export; stencil.save and stencil.save_as; \
                      drawing.compare with results; master.add_to_my_shapes into a file; the commands that change the person's dictionaries or \
                      proofing settings (dictionary.add_word, dictionary.remove_word, dictionary.new, dictionary.attach, dictionary.detach, \
                      dictionary.set_default, dictionary.set_language, dictionary.clear, proofing.options, language.add_dictionary and \
                      language.remove_dictionary); the commands that change the AutoCorrect settings (autocorrect.options, autocorrect.set_entry, \
                      autocorrect.remove_entry and autocorrect.exceptions); and any command that has to switch to another document, such as document.activate, document.run, \
                      master.edit or a master command on an open stencil.",
        read_only: false,
        schema: command_batch_schema,
        run: command_batch,
        image: None,
    },
    Tool {
        name: "doc_inspect",
        title: "Inspect the document",
        description: "The open document: title, version, pages (id, name and whether it is a background page) and the undo and redo depth. The pages are listed in the order they are numbered: the foreground pages first, in the file's order, then the background pages, so page N is the N-th. An error says so when no document is open. drawing names one of the open drawings of the window; without it, it is the one in front.",
        read_only: true,
        schema: doc_inspect_schema,
        run: doc_inspect,
        image: None,
    },
    Tool {
        name: "page_picture",
        title: "Picture of a page",
        description: "A picture of a page as an export draws it, on white paper, not the window: the PNG comes back as an image in the answer, after its size and what was left out. \
                      page is a page id as doc_inspect lists them (default: the first page that is not a background). max_side is the length in pixels of the longer side, \
                      from 32 to 4096 (default 1024). It needs neither the app nor a folder, and writes no file. ui_screenshot is for the window. \
                      drawing names one of the open drawings of the window; without it, it is the one in front.",
        read_only: true,
        schema: page_picture_schema,
        run: page_picture,
        image: Some("png"),
    },
    Tool {
        name: "ui_inspect",
        title: "Inspect the window",
        description: "The state of the DiaCraft window: frames drawn, size, status bar text, any notice, and how many panics the guards caught. \
                      Needs the app (diacraft-cli mcp --connect, or the default mode with the app running).",
        read_only: true,
        schema: no_arguments_schema,
        run: ui_inspect,
        image: None,
    },
    Tool {
        name: "ui_screenshot",
        title: "Screenshot the window",
        description: "Write the next frame the window presents to path as a PNG and answer its size. path must be absolute, end in .png and be in a \
                      folder that exists; a file already there is replaced. Needs the app. Take it after the commands whose effect you want to see.",
        read_only: false,
        schema: screenshot_schema,
        run: ui_screenshot,
        image: None,
    },
];

/// One tool.
pub(crate) struct Tool {
    pub(crate) name: &'static str,
    title: &'static str,
    description: &'static str,
    /// Whether it only looks. A tool that writes a file (a screenshot) does not, though it leaves the document alone.
    read_only: bool,
    schema: fn() -> Value,
    /// Takes the arguments by value: they can be as big as a line may be, and the tool moves what it passes on.
    run: fn(&mut Backend, Args) -> Result<Value, Refused>,
    /// The key of the answer that is the picture, for the tool that answers one: it goes in an image block and not in the text.
    image: Option<&'static str>,
}

/// What a tool is given: the `arguments` of the call.
pub(crate) type Args = Map<String, Value>;

impl Tool {
    /// The names of the arguments this tool takes.
    pub(crate) fn arguments(&self) -> Vec<String> {
        match (self.schema)().get("properties") {
            Some(Value::Object(properties)) => properties.keys().cloned().collect(),
            _ => Vec::new(),
        }
    }
}

/// The tool called `name`.
pub(crate) fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.name == name)
}

/// The names of all the tools, in order.
pub(crate) fn names() -> Vec<&'static str> {
    TOOLS.iter().map(|t| t.name).collect()
}

/// All the tools as `tools/list` gives them: name, title, description, input schema and annotations.
pub fn tool_definitions() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "title": t.title,
                "description": t.description,
                "inputSchema": (t.schema)(),
                "annotations": {
                    "title": t.title,
                    "readOnlyHint": t.read_only,
                    "destructiveHint": !t.read_only,
                    "idempotentHint": t.read_only,
                    "openWorldHint": false,
                },
            })
        })
        .collect()
}

/// Runs `tool` with `args`, which the protocol layer has checked for unknown keys.
pub(crate) fn call(backend: &mut Backend, tool: &Tool, args: Args) -> ToolResult {
    let mut picture = None;
    let result = guarded(tool.name, || {
        let mut answer = (tool.run)(backend, args)?;
        if let Some(key) = tool.image {
            picture = Some(take_picture(&mut answer, key)?);
        }
        Ok(answer)
    });
    ToolResult { image: picture, ..result }
}

/// Takes the picture that `answer` holds under `key` out of it, so that it is moved on and not copied, and what is left is the
/// text block. An answer with no such text is an error in words: an app may say anything.
fn take_picture(answer: &mut Value, key: &str) -> Result<Image, String> {
    match answer.as_object_mut().and_then(|members| members.remove(key)) {
        Some(Value::String(data)) if !data.is_empty() => Ok(Image { data, mime: "image/png" }),
        _ => Err("the app gave no picture".to_owned()),
    }
}

/// The result of `run`, which is a tool's work: its value as the result, its error as an `isError` result, and a
/// panic (a bug, caught) as an `isError` result that says so. Nothing escapes as a panic or as a protocol error.
pub(crate) fn guarded(name: &str, run: impl FnOnce() -> Result<Value, Refused>) -> ToolResult {
    let result = match guard::catch_panic(run) {
        // Compact JSON: one line of it is a few tokens, and the model reads either.
        Ok(Ok(value)) => ToolResult { text: value.to_string(), is_error: false, image: None, fields: None },
        Ok(Err(Refused { words, fields })) => ToolResult { text: words, is_error: true, image: None, fields },
        Err(panic) => ToolResult {
            text: shown(&format!("internal error in `{name}`: {panic} (please report this bug)"), MOST_PANIC),
            is_error: true,
            image: None,
            fields: None,
        },
    };
    // The model reads the text as it is: nothing in it may be there and not be seen.
    ToolResult { text: hidden_escaped(result.text), ..result }
}

// ---------- schemas ----------

fn string(description: &str) -> Value {
    json!({"type": "string", "description": description})
}

fn boolean(description: &str) -> Value {
    json!({"type": "boolean", "description": description})
}

/// An object schema that takes only the properties it lists.
fn object(properties: &Value, required: &[&str]) -> Value {
    let mut schema = json!({"type": "object", "properties": properties, "additionalProperties": false});
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

fn no_arguments_schema() -> Value {
    object(&json!({}), &[])
}

fn command_list_schema() -> Value {
    object(
        &json!({
            "filter": string("Case-insensitive text that the command's id or label contains"),
            "enabled_only": boolean("Only the commands that can run now"),
            "brief": boolean("Leave out each command's parameter doc, which is most of the list"),
        }),
        &[],
    )
}

/// The `drawing` of the tools that work on one.
fn drawing() -> Value {
    json!({
        "type": "integer",
        "minimum": 1,
        "description": "The number of an open drawing, as ui_inspect lists them in ui.drawings (default: the drawing in front). It is worked on where it is and does not come to the front. Needs the app",
    })
}

fn command_run_schema() -> Value {
    object(
        &json!({
            "id": string("The command id, such as file.new or page.add"),
            "params": {"type": "object", "description": "The command's parameters"},
            "drawing": drawing(),
        }),
        &["id"],
    )
}

fn command_batch_schema() -> Value {
    let step = object(&json!({"id": string("The command id"), "params": {"type": "object", "description": "The command's parameters"}}), &["id"]);
    object(
        &json!({
            "steps": {"type": "array", "maxItems": MAX_BATCH_STEPS, "items": step, "description": "The commands to run, in order"},
            "label": string("The name of the one undo step the batch makes (default Batch)"),
            "drawing": drawing(),
        }),
        &["steps"],
    )
}

fn doc_inspect_schema() -> Value {
    object(&json!({"drawing": drawing()}), &[])
}

fn page_picture_schema() -> Value {
    let page = json!({"type": "integer", "minimum": 0, "description": "The id of a page, as doc_inspect lists them (default: the first page that is not a background)"});
    let max_side = json!({
        "type": "integer",
        "minimum": 32,
        "maximum": 4096,
        "description": "The length in pixels of the longer side of the picture (default 1024)",
    });
    object(&json!({"page": page, "max_side": max_side, "drawing": drawing()}), &[])
}

fn screenshot_schema() -> Value {
    object(&json!({"path": string("Absolute path of the PNG to write")}), &["path"])
}

// ---------- the tools' work ----------

/// The text `args` gives for `key`; `None` when it is left out or `null`.
fn optional_text<'a>(args: &'a Args, key: &str) -> Result<Option<&'a str>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(format!("`{key}` must be text")),
    }
}

/// The text `args` must give for `key`.
fn required_text<'a>(args: &'a Args, key: &str) -> Result<&'a str, String> {
    optional_text(args, key)?.ok_or_else(|| format!("missing `{key}`: it must be text"))
}

/// The flag `args` gives for `key`, `false` when it is left out or `null`.
fn flag(args: &Args, key: &str) -> Result<bool, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(_) => Err(format!("`{key}` must be true or false")),
    }
}

/// Takes the text `args` must give for `key` out of it, so that it is moved on and not copied.
fn take_text(args: &mut Args, key: &str) -> Result<String, String> {
    match args.remove(key) {
        None | Some(Value::Null) => Err(format!("missing `{key}`: it must be text")),
        Some(Value::String(text)) => Ok(text),
        Some(_) => Err(format!("`{key}` must be text")),
    }
}

/// Takes the object `args` gives for `key` out of it (`{}` when it is left out or `null`), so that it is moved on and not
/// copied: it may be as big as a line.
fn take_params(args: &mut Args, key: &str) -> Result<Value, String> {
    match args.remove(key) {
        None | Some(Value::Null) => Ok(Value::Object(Map::new())),
        Some(object @ Value::Object(_)) => Ok(object),
        Some(_) => Err(format!("`{key}` must be an object")),
    }
}

/// Takes the `drawing` that `args` name out of them, as the params of a request to the app: none when it is left out or `null`. Whether it is a drawing that is open, the app says.
fn take_drawing(args: &mut Args) -> Map<String, Value> {
    args.remove("drawing").filter(|drawing| !drawing.is_null()).map(|drawing| ("drawing".to_owned(), drawing)).into_iter().collect()
}

/// The params of `engine.execute` for `command` with `params`, which are moved into it, in the drawing that `request` names.
fn execute_params(mut request: Map<String, Value>, command: String, params: Value) -> Value {
    request.insert("command".to_owned(), Value::String(command));
    request.insert("params".to_owned(), params);
    Value::Object(request)
}

/// Fails, saying what the tool needs, unless a window is attached.
fn need_app(backend: &Backend, tool: &str) -> Result<(), String> {
    if backend.has_app() {
        return Ok(());
    }
    Err(format!(
        "`{tool}` needs the app: this server runs a headless session, which has no window. Start DiaCraft with `diacraft --control 7997`, \
         then `diacraft-cli mcp --connect 127.0.0.1:7997` (or `diacraft-cli mcp` with no flag, which looks for the app there)"
    ))
}

fn command_list(backend: &mut Backend, args: Args) -> Result<Value, Refused> {
    let filter = optional_text(&args, "filter")?.map(str::to_lowercase).filter(|f| !f.is_empty());
    let (enabled_only, brief) = (flag(&args, "enabled_only")?, flag(&args, "brief")?);
    let Value::Array(commands) = backend.call("engine.commands", &json!({}))? else {
        return Err("the list of commands is not an array (please report this bug)".to_owned().into());
    };
    let text = |command: &Value, key: &str| command.get(key).and_then(Value::as_str).unwrap_or_default().to_lowercase();
    let listed = commands
        .into_iter()
        .filter(|c| !enabled_only || c.get("enabled").and_then(Value::as_bool) != Some(false))
        .filter(|c| filter.as_ref().is_none_or(|f| text(c, "id").contains(f.as_str()) || text(c, "label").contains(f.as_str())))
        .map(|mut command| {
            if let (true, Some(fields)) = (brief, command.as_object_mut()) {
                fields.remove("params");
            }
            command
        })
        .collect();
    Ok(Value::Array(listed))
}

fn command_run(backend: &mut Backend, mut args: Args) -> Result<Value, Refused> {
    let id = take_text(&mut args, "id")?;
    let params = take_params(&mut args, "params")?;
    backend.call("engine.execute", &execute_params(take_drawing(&mut args), id, params))
}

fn command_batch(backend: &mut Backend, mut args: Args) -> Result<Value, Refused> {
    let steps = match args.remove("steps") {
        Some(Value::Array(steps)) => steps,
        Some(_) => return Err("`steps` must be an array of {id, params} objects".to_owned().into()),
        None => return Err("missing `steps`: an array of {id, params} objects".to_owned().into()),
    };
    // Refused before a command is built for any step, and before a request is sent: a line may hold more than a million steps.
    // The engine's `command.batch` limits the count as well, but only once the request has been built and, for the app, sent.
    if steps.len() > MAX_BATCH_STEPS {
        return Err(format!("`steps` holds {} steps; a batch takes at most {MAX_BATCH_STEPS}", steps.len()).into());
    }
    let mut commands = Vec::with_capacity(steps.len());
    for (index, step) in steps.into_iter().enumerate() {
        let Value::Object(mut step) = step else {
            return Err(format!("steps[{index}] must be an object {{id, params}}").into());
        };
        if let Some(key) = step.keys().find(|k| *k != "id" && *k != "params") {
            return Err(format!("steps[{index}] has an unknown key `{}`; a step takes `id` and `params`", shown(key, MOST_SHOWN)).into());
        }
        let id = take_text(&mut step, "id").map_err(|e| format!("steps[{index}]: {e}"))?;
        let params = take_params(&mut step, "params").map_err(|e| format!("steps[{index}]: {e}"))?;
        let mut command = Map::new();
        command.insert("command".to_owned(), Value::String(id));
        command.insert("params".to_owned(), params);
        commands.push(Value::Object(command));
    }
    // Every step is checked before any runs, so a bad one at the end leaves nothing half done.
    let mut batch = Map::new();
    batch.insert("commands".to_owned(), Value::Array(commands));
    if let Some(label) = optional_text(&args, "label")? {
        batch.insert("label".to_owned(), Value::String(label.to_owned()));
    }
    backend.call("engine.execute", &execute_params(take_drawing(&mut args), "command.batch".to_owned(), Value::Object(batch)))
}

fn doc_inspect(backend: &mut Backend, mut args: Args) -> Result<Value, Refused> {
    backend.call("document.inspect", &Value::Object(take_drawing(&mut args)))
}

/// Runs `page.picture` with what `args` give, a `null` as left out: what each value must be, the command says, so that the
/// words are in one place.
fn page_picture(backend: &mut Backend, mut args: Args) -> Result<Value, Refused> {
    let request = take_drawing(&mut args);
    args.retain(|_, value| !value.is_null());
    backend.call("engine.execute", &execute_params(request, "page.picture".to_owned(), Value::Object(args)))
}

fn ui_inspect(backend: &mut Backend, _: Args) -> Result<Value, Refused> {
    need_app(backend, "ui_inspect")?;
    backend.call("ui.inspect", &json!({}))
}

fn ui_screenshot(backend: &mut Backend, args: Args) -> Result<Value, Refused> {
    need_app(backend, "ui_screenshot")?;
    let path = required_text(&args, "path")?;
    backend.call("ui.screenshot", &json!({"path": path}))
}
