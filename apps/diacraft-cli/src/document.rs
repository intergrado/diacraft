//! `diacraft-cli document`: the documentation of a drawing's processes written as a web page, a PDF or a Word document.
//!
//! The drawing is opened by `file.open` in a session of this process, as `report` opens it, and the file is the engine's `process.document` run through the registry: the choices that
//! the drawing keeps are repeated, those given here come first, and the drawing is never written. The line is the command's answer; its fields and the exit statuses are in
//! `docs/cli.md`, "document".

use serde_json::{Value, json};

use crate::args::DocumentArgs;
use crate::convert::engine_words;
use crate::export::{no_such_page, refuse_the_drawing_itself};
use crate::{Failure, write_answer};

pub fn run(args: DocumentArgs) -> Result<(), Failure> {
    let line = make(&args)?;
    write_answer(&line)
}

/// Opens the drawing and answers the line `document` prints.
pub fn make(args: &DocumentArgs) -> Result<Value, Failure> {
    let mut session = crate::new_session();
    // A template is the file itself, as `report` opens one: the file is what is documented.
    session
        .execute("file.open", &json!({ "path": args.file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    refuse_the_drawing_itself(&args.file, &args.out)?;
    let mut params = args.choices.clone();
    params.insert("path".to_owned(), Value::from(args.out.as_str()));
    if !args.pages.is_empty() {
        let doc = session.document().ok_or_else(|| Failure::Message("cannot open the drawing: it holds no document".to_owned()))?;
        let count = doc.pages.len();
        let ids: Vec<u32> = args
            .pages
            .iter()
            .map(|number| doc.page_numbered(*number).map(|page| page.id).ok_or_else(|| no_such_page(count, *number)))
            .collect::<Result<_, _>>()?;
        params.insert("pages".to_owned(), Value::from(ids));
    }
    session
        .execute("process.document", &Value::Object(params))
        .map_err(|e| Failure::Message(format!("cannot write the process document: {}", engine_words(&e))))
}
