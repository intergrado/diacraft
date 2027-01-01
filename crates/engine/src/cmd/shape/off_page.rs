//! `shape.link_off_page`: an off-page reference linked to another page of the drawing, or to one made for it, and to a second reference there (M12).

use diacraft_doc::{Document, Owner, check_given_page_name};
use serde_json::{Value, json};

use super::dropping::{self, DropPlace};
use crate::Session;
use crate::cmd::params::{optional_bool, optional_whole, target_page};
use crate::cmd::{CommandSpec, from_doc, has_document, optional_text, required_u32};
use crate::draw::links::Target;
use crate::draw::off_page::{self, twin};
use crate::draw::subprocess::new_page::new_page_after;
use crate::draw::{self, Problem};
use crate::error::{Result, bad};
use crate::local_time::Now;
use crate::stencil;

/// The name of the undo step.
const LABEL: &str = crate::step!("Link Off-Page Reference");

/// What the call asks for, once every refusal that reads the drawing has been made.
struct Ask {
    page: u32,
    id: u32,
    to: Destination,
    partner: bool,
    links: bool,
    same_text: bool,
}

/// The page to link: one of the drawing, or one to make with a name.
enum Destination {
    Page(u32),
    New(String),
}

/// What the drop of the second reference takes from the session.
struct Dropped {
    above: u32,
    follow: bool,
    today: jiff::civil::Date,
    now: Option<Now>,
}

/// What the edit made.
struct Made {
    to: u32,
    made: bool,
    partner: Option<u32>,
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "shape.link_off_page",
        "Link Off-Page Reference",
        [],
        None,
        "id: whole number, the shape, an off-page reference; page: whole number, optional, the id of its page (default: the first page that holds the shape); to: whole number, optional, \
         the id of the page to link to, and give to or new_page but not both; new_page: text, optional, the name of a page to make right after the shape's page, set up like it; \
         partner: true or false, optional (default true). Put a second off-page reference on that page; links: true or false, optional (default true). Put hyperlinks on the \
         shapes; same_text: true or false, optional (default: what partner is). Keep the text of the two shapes the same",
        has_document,
        link_off_page
    )]
}

/// `shape.link_off_page` → `{id, page, to, name, made, partner, same_text}`, one undo step.
fn link_off_page(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.link_off_page";
    let ask = asked(s, p, ID)?;
    let now = s.local_now();
    let drop = Dropped {
        above: match ask.to {
            Destination::Page(to) => s.id_floor(to),
            Destination::New(_) => 0,
        },
        follow: s.apply_theme_to_new_shapes(),
        today: crate::schedule::dates::today(now.as_ref()).unwrap_or(jiff::civil::Date::constant(2000, 1, 1)),
        now,
    };
    let done = s.edit(LABEL, |doc| make(doc, &ask, &drop).map_err(|problem| problem.into_engine(ID)))?;
    if let Some(partner) = done.partner {
        let highest = s.page_stats(done.to).map_or(partner, |(highest, _)| highest.max(partner));
        s.note_id(done.to, highest);
    }
    let name = s.document().and_then(|doc| doc.page(done.to)).map(|page| page.name.to_string()).unwrap_or_default();
    Ok(json!({
        "id": ask.id, "page": ask.page, "to": done.to, "name": name, "made": done.made, "partner": done.partner, "same_text": ask.same_text
    }))
}

/// Reads the call, and refuses in words what cannot be linked, before anything is changed.
fn asked(s: &Session, p: &Value, cmd: &str) -> Result<Ask> {
    let id = required_u32(p, "id", cmd)?;
    let page = target_page(s, p, &[id], cmd)?;
    let doc = s.document_or(cmd)?;
    if doc.find_shape(Owner::Page(page), id).is_none() {
        return Err(bad(cmd, format!("page {page} has no shape {id}")));
    }
    if !off_page::is_reference(doc, page, id) {
        return Err(bad(cmd, format!("shape {id} is not an off-page reference")));
    }
    let partner = optional_bool(p, "partner", cmd)?.unwrap_or(true);
    let links = optional_bool(p, "links", cmd)?.unwrap_or(true);
    let same_text = optional_bool(p, "same_text", cmd)?.unwrap_or(partner);
    if same_text && !partner {
        return Err(bad(cmd, "`same_text` keeps the text of two references the same, and with `partner` false there is no second one"));
    }
    let to = destination(doc, p, page, cmd)?;
    if matches!(to, Destination::Page(_)) && !partner && !links {
        return Err(bad(cmd, "`partner` and `links` are both false, so there is nothing to do"));
    }
    Ok(Ask { page, id, to, partner, links, same_text })
}

/// The page `to` or `new_page` names, for the reference on page `page`.
fn destination(doc: &Document, p: &Value, page: u32, cmd: &str) -> Result<Destination> {
    match (optional_whole(p, "to", cmd)?, optional_text(p, "new_page", cmd)?) {
        (Some(to), None) => match doc.page(to) {
            None => Err(bad(cmd, format!("there is no page {to}"))),
            Some(found) if found.background => Err(bad(cmd, format!("page {to} is a background page, and a reference links a page that is not one"))),
            Some(_) if to == page => Err(bad(cmd, format!("page {to} is the page the shape is on"))),
            Some(_) => Ok(Destination::Page(to)),
        },
        (None, Some(name)) => {
            check_given_page_name(name).map_err(|e| from_doc(cmd, e))?;
            doc.check_free_page_name(name, None).map_err(|e| from_doc(cmd, e))?;
            Ok(Destination::New(name.to_owned()))
        }
        _ => Err(bad(cmd, "give one of `to` and `new_page`, and not both")),
    }
}

/// Makes the link in the edit: the page, the second reference and the rows of the two.
fn make(doc: &mut Document, ask: &Ask, drop: &Dropped) -> std::result::Result<Made, Problem> {
    let (to, made) = match &ask.to {
        Destination::Page(to) => (*to, false),
        Destination::New(name) => {
            // A background page has no place among the pages, so the page made goes after the last of them.
            let after = doc.page(ask.page).filter(|page| !page.background).map(|page| page.id);
            (new_page_after(doc, ask.page, Some(name), after)?.0, true)
        }
    };
    let partner = if ask.partner { Some(second(doc, ask, to, drop)?) } else { None };
    if ask.links {
        link(doc, ask, to, partner)?;
    }
    if let Some(partner) = partner.filter(|_| ask.same_text) {
        twin::write(doc, (ask.page, ask.id), (to, partner))?;
    }
    Ok(Made { to, made, partner })
}

/// Drops the second reference on page `to`, in the ordinary way, and makes it match the first → its `ID`.
fn second(doc: &mut Document, ask: &Ask, to: u32, drop: &Dropped) -> std::result::Result<u32, Problem> {
    let spec = stencil::builtin_of_shape(doc, ask.page, ask.id).ok_or_else(|| Problem::failed("the off-page reference went away"))?;
    let place = DropPlace {
        page: to,
        spec,
        // The second reference is of the first one's master.
        way: stencil::Way::ByIds,
        from: None,
        at: off_page::place(doc, (ask.page, ask.id), to, spec, drop.above)?,
        above: drop.above,
        ask: None,
        read: None,
        follow: drop.follow,
        today: drop.today,
        now: &drop.now,
        into_group: None,
        fit: true,
        zoom: crate::snap::DEFAULT_ZOOM,
    };
    let k = draw::units_per_inch(doc, to);
    let partner = dropping::place_dropped(doc, k, &place)?.info.id;
    off_page::dress(doc, (ask.page, ask.id), (to, partner), ask.same_text, drop.above)?;
    Ok(partner)
}

/// The rows: each of two references gets one to the other, and a reference alone one to the page.
fn link(doc: &mut Document, ask: &Ask, to: u32, partner: Option<u32>) -> std::result::Result<(), Problem> {
    let own = (ask.page, ask.id);
    match partner {
        Some(partner) => {
            off_page::link_to(doc, own, &Target::Shape { page: to, shape: partner })?;
            off_page::link_to(doc, (to, partner), &Target::Shape { page: ask.page, shape: ask.id })
        }
        None => off_page::link_to(doc, own, &Target::Page { page: to }),
    }
}
