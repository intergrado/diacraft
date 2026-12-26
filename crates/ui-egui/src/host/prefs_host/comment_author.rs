//! The author a person's comments are given: the name and initials of File, Options, General, as `comment.author` takes them.

use diacraft_engine::Session;
use serde_json::{Map, Value, json};

use crate::commands::refusal::refusal_reason;

/// The parameters of `comment.author` for the name and the initials that are given.
pub(crate) fn author_params(name: Option<&str>, initials: Option<&str>) -> Value {
    let given = [("name", name), ("initials", initials)];
    Value::Object(given.into_iter().filter_map(|(key, text)| text.map(|text| (key.to_owned(), json!(text)))).collect::<Map<_, _>>())
}

/// The name and initials new comments get for what is given, as `comment.author` makes them: initials that are not given are made from the name. Else the engine's words for why
/// it takes what is given not at all.
pub(crate) fn author_of(name: Option<&str>, initials: Option<&str>) -> Result<(String, String), String> {
    let mut session = Session::new();
    session.execute("comment.author", &author_params(name, initials)).map_err(|error| refusal_reason(&error))?;
    Ok(session.comment_author())
}
