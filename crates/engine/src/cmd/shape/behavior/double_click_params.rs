//! The words of the Double-Click tab in `shape.set_behavior`: `double_click` and the parameters that go with its choices.

use serde_json::Value;

use crate::Session;
use crate::cmd::optional_text;
use crate::cmd::params::optional_bool;
use crate::draw::double_click::{ClickChoice, MOST_HELP};
use crate::error::{Result, bad, shown};

/// The choice a call asks for: `None` when it names none. `help_text`, `goto_page` and `new_window` go with the choice that takes them.
pub(super) fn click_choice(s: &Session, p: &Value, cmd: &str) -> Result<Option<ClickChoice>> {
    let word = optional_text(p, "double_click", cmd)?;
    let help = optional_text(p, "help_text", cmd)?;
    let page = optional_text(p, "goto_page", cmd)?;
    let new_window = optional_bool(p, "new_window", cmd)?;
    let takes = word.unwrap_or("");
    if (help.is_some() && takes != "help") || ((page.is_some() || new_window.is_some()) && takes != "page") {
        return Err(bad(cmd, "`help_text` goes with `double_click` help, and `goto_page` and `new_window` with `double_click` page"));
    }
    let Some(word) = word else { return Ok(None) };
    Ok(Some(match word {
        "default" => ClickChoice::Default,
        "nothing" => ClickChoice::Nothing,
        "text" => ClickChoice::EditText,
        "sheet" => ClickChoice::Sheet,
        "group_window" => ClickChoice::GroupWindow,
        "help" => {
            let words = help.ok_or_else(|| bad(cmd, "`double_click` help takes `help_text`"))?;
            if words.chars().count() > MOST_HELP {
                return Err(bad(cmd, format!("`help_text` holds at most {MOST_HELP} characters")));
            }
            ClickChoice::Help(words.to_owned())
        }
        "page" => {
            let name = page.ok_or_else(|| bad(cmd, "`double_click` page takes `goto_page`, the name of a page"))?;
            let known = s.document().is_some_and(|doc| doc.pages.iter().any(|p| &*p.name == name));
            if !known {
                return Err(bad(cmd, format!("the drawing has no page named `{}`", shown(name))));
            }
            ClickChoice::Page { name: name.to_owned(), new_window: new_window.unwrap_or(false) }
        }
        other => {
            let words = "default, nothing, text, group_window, sheet, help or page";
            return Err(bad(cmd, format!("`double_click` must be {words}, not `{}`", shown(other))));
        }
    }))
}

/// The keys of the Double-Click tab of a shape, `null` for one that the tab does not show.
pub(super) fn click_json(choice: Option<&ClickChoice>) -> Value {
    let (help, page, new_window) = match choice {
        Some(ClickChoice::Help(words)) => (Some(words.as_str()), None, None),
        Some(ClickChoice::Page { name, new_window }) => (None, Some(name.as_str()), Some(*new_window)),
        _ => (None, None, None),
    };
    serde_json::json!({
        "double_click": choice.map(ClickChoice::word),
        "help_text": help,
        "goto_page": page,
        "new_window": new_window,
    })
}
