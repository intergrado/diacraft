//! A template's texts in a language of the window: the one place that looks a template's text up.
//!
//! A text of what a drawing holds is a row of the context `template.` and the template's id. A name, a text or a category that File > New shows is a row of the context
//! `template`, but a template with content of its own keeps its name and its text in its own context. A text with no row stays English.

use diacraft_i18n::{Lang, catalogs};
use serde_json::{Value, json};

use crate::Result;
use crate::error::{bad, shown};

/// The context of what File > New shows of every template.
const LISTED: &str = "template";

/// The language `code` names, as `file.new`, `template.list` and `document.inspect` take it: `None` without one, and for a code the window does not offer a refusal that lists them.
pub(crate) fn requested(cmd: &str, code: Option<&str>) -> Result<Option<Lang>> {
    let Some(code) = code else { return Ok(None) };
    let catalogs = catalogs();
    // The debug build's `pseudo` is looked up like a language, and the window does not offer it.
    let offered = catalogs.lang(code).filter(|lang| catalogs.info(*lang).code.eq_ignore_ascii_case(code.trim()));
    offered.map(Some).ok_or_else(|| {
        let codes: Vec<&str> = catalogs.offered().iter().map(|info| info.code).collect();
        bad(cmd, format!("no language `{}`: give one of {}", shown(code), codes.join(", ")))
    })
}

/// A text of what the drawing of the template `id` holds, in `lang`.
pub(crate) fn content<'a>(lang: Lang, id: &str, text: &'a str) -> &'a str {
    own_row(lang, id, text).unwrap_or(text)
}

/// The name, the text or a kind's name that File > New shows for the template `id`, in `lang`.
pub fn listed<'a>(lang: Lang, id: &str, text: &'a str) -> &'a str {
    own_row(lang, id, text).or_else(|| row(lang, LISTED, text)).unwrap_or(text)
}

/// The category `text` that File > New shows, in `lang`.
pub fn category(lang: Lang, text: &str) -> &str {
    row(lang, LISTED, text).unwrap_or(text)
}

/// Adds `shown`, the name in `language`, beside the `name` of `template`, the answer about a template. Without a language, and for one that has no id, a template file's, the answer is left as it is.
pub(crate) fn add_shown(template: &mut Value, language: Option<Lang>) {
    let Some(lang) = language else { return };
    let (Some(id), Some(name)) = (template.get("id").and_then(Value::as_str), template.get("name").and_then(Value::as_str)) else { return };
    let said = listed(lang, id, name).to_owned();
    template["shown"] = json!(said);
}

/// `text` as the row of the template `id`'s own context has it, if it has one.
fn own_row<'a>(lang: Lang, id: &str, text: &'a str) -> Option<&'a str> {
    if lang == Lang::EN || text.is_empty() {
        return None;
    }
    row(lang, &format!("{LISTED}.{id}"), text)
}

/// `text` as `lang` has it in `context`, if it has a row there. English has none to look up.
fn row<'a>(lang: Lang, context: &str, text: &'a str) -> Option<&'a str> {
    if lang == Lang::EN || text.is_empty() {
        return None;
    }
    catalogs().get(lang, context, text)
}
