//! Item 7: parking stalls and strips lay themselves out from their stall width, length and angle. A
//! stall's size, and a strip's depth, are their data's (guarded formulas of `User.W`, `User.L` and `User.A`, which read the Stall width, Stall length and Stall angle rows), in drawing
//! units on every page; a strip is as long as a person stretches it, and holds as many whole stalls as fit (`User.StallCount`), which its text reports with its size and its stalls' size
//! (`User.Text`). The first stall leads by `User.Lead`, the way that a slanted line goes along. Tightly Enclose ([`ENCLOSE`]) makes the strip as long as its whole stalls. Hide Text, Show Text and Show Background turn the text and a filled background over.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;

/// What a closed strip is longer than its stalls, as a share of a stall: it counts the whole stalls in its width, and a width a hair short of them holds one less.
const HAIR: f64 = 1.0e-10;

/// Tightly Enclose: the strip's width becomes its whole stalls' run.
pub(in crate::stencil) const ENCLOSE: Handler = Handler { key: "tightly_enclose", word: "tightly_enclose", run: enclose };

fn enclose(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::bad(format!("shape {id} is not on page {page}")))?;
    let me = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let user = |name: &str| res.resolve(&me, &CellAddr::in_row("User", None, RowKey::name(name), "Value"))?.value.cell?.value.as_ref()?.number();
    // A strip of an older release holds no `Lead`: its stalls lead by `Xo`.
    let (Some(count), Some(stall), Some(lead)) = (user("StallCount"), user("PW"), user("Lead").or_else(|| user("Xo"))) else {
        return Err(Problem::bad(format!("shape {id} is not a parking strip")));
    };
    let width = closed(count.max(1.0), stall, lead);
    if !(width.is_finite() && width > 0.0) {
        return Err(Problem::bad("the strip's stalls have no length"));
    }
    let write = Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::direct("Width"),
        // With every digit: nine places would take the hair away.
        text: format!("{width} in"),
        force: false,
    };
    apply(doc, &[write], true).map(|_| ())
}

/// The width of a strip that holds `count` stalls, each `stall` along the strip, the first of which leans over by `lead`.
fn closed(count: f64, stall: f64, lead: f64) -> f64 {
    (count + HAIR) * stall + lead
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/parking/tests.rs"]
mod tests;
