//! Which pages a published PDF holds: `scope` and its own params, as `file.print` takes them, and the sheets they make.

use diacraft_doc::Document;
use diacraft_render::print::{PrintError, Sheet, published_page, published_selection, published_view};
use serde_json::{Map, Value, json};

use crate::Result;
use crate::cmd::file::export_page;
use crate::cmd::file::picture::refuse_if_nothing_prints;
use crate::cmd::params::{page_for, required_ids};
use crate::error::bad;
use crate::print::{Pages, custom_range, printable_pages, top_shapes};

/// The words of a `scope` that is none of these.
const SCOPES: &str = "`scope` must be `all`, `page`, `view`, `selection` or `custom`";

/// The pages `p` asks for. `page`, which is what leaving `scope` out means, is the page named or the first that is not a background.
pub(super) fn asked(cmd: &str, p: &Value, doc: &Document, scope: Option<&str>) -> Result<Pages> {
    let given = |key: &str| p.get(key).filter(|v| !v.is_null());
    let word = match scope {
        None | Some("page") => "current",
        Some(word @ ("all" | "view" | "selection" | "custom")) => word,
        Some("content") => return Err(bad(cmd, "`pdf` is not for the scope `content`: publish `all`, `page`, `view`, `selection` or `custom`")),
        Some(_) => return Err(bad(cmd, SCOPES)),
    };
    if word == "current"
        && let Some(key) = ["view", "shapes", "from", "to"].into_iter().find(|key| given(key).is_some())
    {
        return Err(bad(cmd, format!("`{key}` is not a param of the scope page")));
    }
    let mut asked = Map::from_iter([("scope".to_owned(), json!(word))]);
    for key in ["page", "view", "shapes", "from", "to"] {
        if let Some(value) = given(key) {
            asked.insert(key.to_owned(), value.clone());
        }
    }
    if !asked.contains_key("page") && matches!(word, "current" | "view" | "selection") {
        // A selection is on the first page that holds all its shapes.
        let page = if word == "selection" && given("shapes").is_some_and(Value::is_array) {
            page_for(doc, None, &required_ids(p, "shapes", cmd)?, cmd)?
        } else {
            export_page(cmd, doc, None)?.id
        };
        asked.insert("page".to_owned(), json!(page));
    }
    Pages::from_params(&Value::Object(asked), cmd)
}

/// The sheets of `pages`: each page as large as itself, the part in view, or the page with the shapes chosen alone. Without `background` the
/// background pages are left out.
pub(super) fn sheets(cmd: &str, doc: &Document, pages: &Pages, background: bool) -> Result<Vec<Sheet>> {
    let refuse = |error: PrintError| bad(cmd, error.to_string());
    let whole = |ids: &[u32]| ids.iter().map(|&id| published_page(doc, id, background).map_err(refuse)).collect::<Result<Vec<_>>>();
    match pages {
        Pages::All => {
            let all = printable_pages(doc);
            match all.is_empty() {
                true => Err(refuse(PrintError::NothingToPrint)),
                false => whole(&all),
            }
        }
        Pages::One(id) => whole(&[*id]),
        Pages::Custom { from, to } => {
            let all = printable_pages(doc);
            let chosen = custom_range(*from, *to, all.len()).and_then(|range| all.get(range));
            whole(chosen.ok_or_else(|| refuse(PrintError::PagesOutOfRange { from: *from, to: *to, count: all.len() }))?)
        }
        Pages::View { page, area } => Ok(vec![published_view(doc, *page, *area, background).map_err(refuse)?]),
        Pages::Selection { page, shapes } => {
            let tops = top_shapes(doc, *page, shapes).map_err(refuse)?;
            refuse_if_nothing_prints(cmd, doc, *page, &tops)?;
            Ok(vec![published_selection(doc, *page, &tops).map_err(refuse)?])
        }
    }
}
