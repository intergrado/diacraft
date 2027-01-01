//! Where an item's `HYPERLINK` or `GOTOPAGE` call says to go, checked as a click on a link is.

use diacraft_calc::Go;
use diacraft_doc::Document;

use crate::draw::Problem;
use crate::draw::links::{self, Link, Target};
use crate::text::shown;

/// Where a click on the link would go.
#[derive(Debug)]
pub(crate) struct Followed {
    /// The link the item names: its row's name, with what the call gave.
    pub link: Link,
    pub target: Target,
    /// Words about a shape the link names that its page does not hold.
    pub note: Option<String>,
}

/// Where `go` of the item of the row `row` goes in `doc`, by the one set of rules of a link ([`links::follow`]); a `GOTOPAGE` goes to the first page of its name and never to an address. Refused in
/// words.
pub(crate) fn followed(doc: &Document, row: &str, go: &Go) -> Result<Followed, Problem> {
    let link = as_link(row, go);
    let (target, note) = match go {
        Go::Link { .. } => links::follow(doc, &link)?,
        Go::Page { name } => {
            let found = doc.pages.iter().find(|page| *page.name == **name);
            let page = found.ok_or_else(|| {
                let words = format!(crate::said!("no page of this drawing is named \"{name}\", so the item goes nowhere"), name = shown(name, 64));
                Problem::failed(words)
            })?;
            (Target::Page { page: page.id }, None)
        }
    };
    Ok(Followed { link, target, note })
}

/// The link the call gives, under the row's name; one longer than a link may be is kept as cut, which is not followed.
fn as_link(row: &str, go: &Go) -> Link {
    let (address, sub_address, extra_info, new_window, frame) = match go {
        Go::Link { address, sub_address, extra_info, new_window, frame } => {
            (address.clone(), sub_address.clone(), extra_info.clone(), *new_window, frame.clone())
        }
        Go::Page { name } => (String::new(), name.clone(), String::new(), false, String::new()),
    };
    let long = |text: &str| text.chars().count() > links::MAX_TEXT_CHARS;
    Link {
        cut: long(&address) || long(&sub_address),
        name: row.to_owned(),
        description: String::new(),
        address,
        sub_address,
        extra_info,
        frame,
        new_window,
        default: false,
        invisible: false,
        sort_key: String::new(),
    }
}
