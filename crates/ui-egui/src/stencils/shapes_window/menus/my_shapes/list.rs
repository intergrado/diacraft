//! The files of My Shapes as the two submenus draw them, from the answer of `stencil.my_shapes`.

use std::collections::HashMap;

use serde_json::Value;

use crate::commands::refusal::refusal_reason;

/// The list, as it was when it was read.
pub(crate) struct MyShapesList {
    /// By name, then Favorites: the engine's order.
    pub files: Vec<ListedFile>,
    /// How many files the engine left out of the list.
    pub more: u64,
    /// Why My Shapes could not be listed, in words for the person: the rows that open the submenus are greyed with them.
    pub problem: Option<String>,
}

/// A file of My Shapes.
pub(crate) struct ListedFile {
    /// The file's name with its type, which the commands take.
    pub name: String,
    /// The name without its type, and with it where another file has the same one.
    pub label: String,
    /// The name without its type.
    pub title: String,
    /// The id of the stencil open from it.
    pub open: Option<String>,
    /// Whether that stencil is open for editing.
    pub editable: bool,
}

impl MyShapesList {
    /// The list of the answer `answer`, or why there is none.
    pub(crate) fn of(answer: diacraft_engine::Result<Value>) -> MyShapesList {
        match answer {
            Ok(answer) => MyShapesList::read(&answer),
            Err(e) => MyShapesList { files: Vec::new(), more: 0, problem: Some(refusal_reason(&e)) },
        }
    }

    fn read(answer: &Value) -> MyShapesList {
        let text = |file: &Value, key: &str| file.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        let mut files: Vec<ListedFile> = answer
            .get("files")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|file| ListedFile {
                name: text(file, "name"),
                label: text(file, "title"),
                title: text(file, "title"),
                open: file.get("open").and_then(Value::as_str).map(str::to_owned),
                editable: file.get("editable").and_then(Value::as_bool) == Some(true),
            })
            .collect();
        let mut titles: HashMap<String, usize> = HashMap::new();
        for file in &files {
            let count = titles.entry(file.title.to_lowercase()).or_default();
            *count = count.saturating_add(1);
        }
        for file in &mut files {
            if titles.get(&file.title.to_lowercase()).copied().unwrap_or_default() > 1 {
                file.label.clone_from(&file.name);
            }
        }
        let more = answer.get("more").and_then(Value::as_u64).unwrap_or_default();
        MyShapesList { files, more, problem: None }
    }
}
