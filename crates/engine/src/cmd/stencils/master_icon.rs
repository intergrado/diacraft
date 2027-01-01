//! `master.update_icon`, `master.icon` and `master.icon_pixels`: a master's icon drawn from its shapes, stored from a picture made by hand, and read as pixels.
//!
//! An icon is 32 by 32 pixels, kept in the master's `Icon` as an `.ico` of one picture. One set by hand writes `IconUpdate` 0, which an Update of a master window and a save leave alone;
//! `master.update_icon` takes the 0 away. `master.update_icon` reads nothing but the document and draws with the fonts of the computer it runs on, so two computers may draw it differently.

mod pixels;

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_doc::{Master, RawAttrs};
use serde_json::{Value, json};

use super::masters::{self, Target};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::{Result, bad, failed, shown};
use crate::session::DocId;
use crate::stencil::document_stencil;
use crate::stencil::store::icon::{IconMaker, ico_of, picture_of};
use crate::{Session, undo_label};

/// The words of a master that has nothing to draw, or is past the limits of an icon.
const CANNOT_DRAW: &str = crate::said!("This master cannot be drawn as an icon: it has nothing to draw, or it is too large.");

/// The attribute that says whether the icon is drawn again from the shapes: `0` for one set by hand.
const UPDATE: &str = "IconUpdate";

/// How an icon gets to a master.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Set by hand: kept by an Update and a save.
    ByHand,
    /// Drawn from the shapes: drawn again when they change.
    Drawn,
}

impl Session {
    /// Why the icon of the master `master` of `stencil` (`document` for the drawing's own) is not edited from the window that is in front: the words, when that window is the master's own.
    pub fn master_window_in_front(&self, stencil: &str, master: u32) -> Option<String> {
        let owner = if stencil == document_stencil::ID { DocId::Drawing } else { DocId::Stencil(stencil.to_owned()) };
        let doc = self.document_of(&owner)?;
        let held = doc.master(master)?;
        let window = self.master_window_of(&owner, master, &held.mark)?.to_string();
        self.master_windows().find(|shown| shown.in_front && shown.id == window)?;
        let name = masters::named(held);
        Some(format!(crate::said!("{name} is open in a master window: close the window first."), name = name))
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "master.update_icon",
            "Update Icon",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose master is drawn, as master.rename takes it; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden \
             master. The master is drawn whole, in its proportions, in the middle of a clear ground of 32 by 32, and that is its icon from then on. An icon set by hand with master.icon is drawn over, and an Update of the \
             master window draws the icon again. A master that has nothing to draw, or is too large, is refused. One undo step named Update Icon",
            has_document,
            update_icon
        ),
        cmd!(
            "master.icon",
            "Edit Icon",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose master has the icon, as master.rename takes it; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a \
             hidden master; pixels: array of 32 rows, each an array of 32 colors, each #RRGGBB, #RRGGBBAA or null for a clear pixel. The picture is stored as the master's icon and marked as set by hand, so that an \
             Update of the master window and a save leave it as it is. The same picture as the one stored is no step. One undo step named Edit Icon",
            has_document,
            set_icon
        ),
        cmd!(
            query "master.icon_pixels",
            "Icon Pixels",
            [],
            None,
            "stencil: text, optional, the id of the stencil whose master is read, as master.rename takes it; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden \
             master; from: text, optional, icon (the default) for the icon stored, scaled to 32 by 32, or shapes for the picture that master.update_icon would draw. The pixels are 32 rows of 32 colors as master.icon takes \
             them, or null where there is no icon that can be read or nothing to draw",
            has_document,
            icon_pixels
        ),
    ]
}

/// Draws the master's shapes as its icon → `{stencil, master, icon: {format, bytes}, changed}`.
fn update_icon(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.update_icon";
    let (key, target) = asked(s, p, ID)?;
    s.in_document(ID, &target.owner(), |s| {
        let doc = s.document_or(ID)?;
        let at = masters::position(&document_stencil::opened(doc), &key, ID, &target)?;
        let master = doc.masters.get(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
        let rgba = IconMaker::new(doc).pixels_of(master).ok_or_else(|| failed(ID, CANNOT_DRAW))?;
        store(s, ID, at, &target, &rgba, Way::Drawn)
    })
}

/// Stores the picture of `pixels` as the master's icon → `{stencil, master, icon: {format, bytes}, changed}`.
fn set_icon(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.icon";
    let rgba = pixels::parse(p.get("pixels"), ID)?;
    let (key, target) = asked(s, p, ID)?;
    s.in_document(ID, &target.owner(), |s| {
        let doc = s.document_or(ID)?;
        let at = masters::position(&document_stencil::opened(doc), &key, ID, &target)?;
        store(s, ID, at, &target, &rgba, Way::ByHand)
    })
}

/// The pixels of a master's icon, or of what its shapes give → `{stencil, master, from, pixels}`. It writes nothing.
fn icon_pixels(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.icon_pixels";
    let from = match optional_text(p, "from", ID)? {
        None | Some("icon") => "icon",
        Some("shapes") => "shapes",
        Some(other) => return Err(bad(ID, format!("`from` is icon or shapes, not {}", shown(other)))),
    };
    let (key, target) = asked(s, p, ID)?;
    let doc = s.document_of(&target.owner()).ok_or_else(|| failed(ID, "no document open"))?;
    let at = masters::position(&document_stencil::opened(&doc), &key, ID, &target)?;
    let master = doc.masters.get(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
    let rgba = match from {
        "shapes" => IconMaker::new(&doc).pixels_of(master),
        _ => master.icon.as_deref().and_then(picture_of),
    };
    Ok(json!({ "stencil": target.id(), "master": master.id, "from": from, "pixels": rgba.map(|rgba| pixels::rows(&rgba)) }))
}

/// The master a call names and the masters it is one of.
fn asked(s: &Session, p: &Value, cmd: &str) -> Result<(String, Target)> {
    let key = crate::cmd::stencils::master_key(p, cmd)?;
    let target = masters::resolve(s, optional_text(p, "stencil", cmd)?, cmd)?;
    Ok((key, target))
}

/// Gives the master at `at` of the active document the icon of the picture `rgba`, in the one step of its kind: a new `UniqueID` with it, and nothing where the master has it.
fn store(s: &mut Session, cmd: &str, at: usize, target: &Target, rgba: &[u8], way: Way) -> Result<Value> {
    let id = s.document_or(cmd)?.masters.get(at).ok_or_else(|| failed(cmd, "the master is no longer there"))?.id;
    let bytes = ico_of(rgba);
    let (text, size) = (STANDARD.encode(&bytes), bytes.len());
    let label = if way == Way::ByHand { undo_label::EDIT_ICON } else { undo_label::UPDATE_ICON };
    s.edit_if(label, |doc| {
        masters::changing(doc, &[id], cmd, |doc| {
            let slot = doc.masters.get_mut(at).ok_or_else(|| failed(cmd, "the master is no longer there"))?;
            let changed = write(Arc::make_mut(slot), &text, rgba, way);
            Ok((json!({ "stencil": target.id(), "master": id, "icon": { "format": "ico", "bytes": size }, "changed": changed }), changed))
        })
    })
}

/// Writes the icon `text`, whose pixels are `rgba`, and the mark of its kind. → whether anything changed: a picture the master holds is not written again.
fn write(master: &mut Master, text: &str, rgba: &[u8], way: Way) -> bool {
    let held = master.icon.as_deref().and_then(picture_of).is_some_and(|held| same_picture(&held, rgba));
    let by_hand = master.raw.get(UPDATE) == Some("0");
    if held && (way == Way::ByHand || !by_hand) {
        return false;
    }
    if !held {
        master.icon = Some(Arc::from(text));
    }
    match way {
        Way::ByHand => masters::set_raw(&mut master.raw, UPDATE, "0"),
        Way::Drawn => remove_raw(&mut master.raw, UPDATE),
    }
    true
}

/// Whether two pictures look the same: a clear pixel is clear whatever color it says.
fn same_picture(held: &[u8], rgba: &[u8]) -> bool {
    held.len() == rgba.len() && held.as_chunks::<4>().0.iter().zip(rgba.as_chunks::<4>().0).all(|(a, b)| a == b || (a[3] == 0 && b[3] == 0))
}

/// Takes the attribute `name` away.
fn remove_raw(raw: &mut RawAttrs, name: &str) {
    if raw.get(name).is_none() {
        return;
    }
    let pairs: Vec<(String, String)> = raw.iter().filter(|(n, _)| *n != name).map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    *raw = RawAttrs::from_pairs(pairs);
}
