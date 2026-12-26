//! The words of a refused `.odg` save: the words a person is told of the cause, and the way out that follows them.
//!
//! The writer's technical sentence goes to the log. The person is told the words of its kind (`WriteError::for_a_person`) and what to do now; a
//! way out that depends on the cause is chosen by the kind or by the technical sentence, never by the person's words.

use diacraft_odg::{Say, WriteError};

use super::super::flatten::{PUT_BACK, TOO_MUCH, is_of_an_object};
use crate::error::{NotMade, failed};
use crate::said;

/// The longest message a refused save makes, in characters: a cause is a sentence or two, with no name from the file but a group's or a page's.
pub(super) const MOST_SHOWN: usize = 600;

/// What a refusal tells a person to do, after the cause: take the change back, or **save the drawing as a `.diacraft` file**, which holds all the
/// drawing does (Save As writes a drawing of an `.odg` as `.diacraft` and as a VSDX type, so the words name it). Save into the file is still an
/// `.odg`.
pub(super) const WAY_OUT: &str = concat!(
    " ",
    said!(
        "Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save."
    )
);

/// The way out of a refusal when the drawing came from a flat file: the same words, for a flat file's own form, and the other
/// way, which a flat drawing has: Save As writes it as a `.diacraft` file, which holds all the drawing does, so what the flat writer refuses is written there.
pub(super) const FLAT_WAY_OUT: &str = concat!(
    " ",
    said!(
        "Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save."
    )
);

/// The way out of a refusal whose cause is an undo, for a flat file: a redo gives the drawing the file has.
pub(super) const FLAT_WAY_OUT_REDO: &str = concat!(
    " ",
    said!(
        "Redo the change you took back (edit.redo) to save, or delete the shape or the page again, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save."
    )
);

/// The way out of a refusal whose cause is an undo of a style sheet the file holds and the save cannot take out of it, for a flat file.
pub(super) const FLAT_WAY_OUT_REDO_STYLE: &str = concat!(
    " ",
    said!(
        "Redo the change you took back (edit.redo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save."
    )
);

/// The way out of a refusal whose cause is an undo: a shape of the file that an undo put back, with a connector of the file glued to it. The change to take back
/// is the undo, and undoing once more does not save (it goes round: the refusal is the same), so the words name a redo, which gives the drawing the file has, and
/// the other way out, to delete the shape (or the page) again.
pub(super) const WAY_OUT_REDO: &str = concat!(
    " ",
    said!(
        "Redo the change you took back (edit.redo) to save, or delete the shape or the page again, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save."
    )
);

/// What a refusal to save as another kind of document (the writer's `write_media_type`: the file has no place to say it) tells a person to do. The change
/// is not what the save cannot write, so taking it back (`WAY_OUT`) is no way out of it.
pub(super) const KIND_WAY_OUT: &str = concat!(
    " ",
    said!(
        "Nothing was written, and undoing a change does not help: the file this drawing was made from cannot say it is another kind of document. \
     Save it as the kind it is, or start again from another file."
    )
);

/// The way out of a refusal whose cause is an undo of a style sheet the file holds and the save cannot take out of it (the writer's words say "taken back by an undo"): a
/// redo gives the drawing the file has: the undo of a saved `theme.apply` is taken out of the file, and this is for what cannot be.
pub(super) const WAY_OUT_REDO_STYLE: &str = concat!(
    " ",
    said!(
        "Redo the change you took back (edit.redo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save."
    )
);

/// The way out of a refusal whose cause is how the file is written (`Say::FileForm`): no change to take back would make the file another, and a new one can be written.
pub(super) const FILE_FORM_WAY_OUT: &str =
    concat!(" ", said!("Use Save As to save the drawing as a .diacraft file. Save As from there writes a new .odg."));

/// The way out of a refusal that is a fault of DiaCraft's own (`Say::Own`): no change of the person's made it.
pub(super) const OWN_WAY_OUT: &str = concat!(" ", said!("Nothing was written. Save As a .diacraft file keeps everything."));

/// What the writer says of a style sheet an undo took back that it cannot take out of the file.
pub(super) const STYLE_TAKEN_BACK: &str = "taken back by an undo";

/// The way out a refusal of a save from the model alone tells a person: nothing was written, and a `.diacraft` file holds all that the drawing does (a VSDX type is the other way out: the model
/// writer of it writes a drawing made here). A change is not taken back to save: the drawing is not the file's, and the cause is what it holds, not what was last done to it.
pub(super) const MODEL_WAY_OUT: &str = concat!(
    " ",
    said!(
        "Nothing was written. A .diacraft file holds everything the drawing does: save it as .diacraft, or as a VSDX type (.vsdx), or take out what an .odg cannot say."
    )
);

/// What a refusal of a save for another limit of size says after the cause: nothing was written, and, into a file, to undo the change when there is one.
pub(super) const NOTHING_WRITTEN: &str = concat!(" ", said!("Nothing was written."));
pub(super) const UNDO_TO_SAVE: &str = concat!(" ", said!("Nothing was written. Undo the change (edit.undo) to save into this file."));

/// The way out of a refusal for the work or memory a save would take, whatever the drawing came from. The command takes it out and names the types that take the drawing first.
pub(crate) const MEMORY_WAY_OUT: &str = concat!(" ", said!("Use Save As to save the drawing as a .diacraft file, which holds it."));

/// The most characters of a page's name a refusal repeats: the name is a file's, and as long as the file made it.
const MOST_PAGE_NAME: usize = 40;

/// The words of a refusal of a save into a file for `cause`, a reason of the engine's own: the cause, cut to leave room for the way out, which is never cut.
pub(super) fn refused_words(cause: &str, flat: bool) -> String {
    with_way_out(cause, way_out_after(cause, None, flat))
}

/// The words of a refusal of the writer's to save into a file: what a person is told of its cause, and the way out the cause asks for. The technical sentence
/// is the caller's to log.
pub(super) fn writer_refused_words(e: &WriteError, flat: bool) -> String {
    with_way_out(&e.for_a_person(), way_out_after(&e.to_string(), Some(e.say()), flat))
}

/// The words of a refusal of a save from the model alone for `cause`: the cause, cut to leave room for the way out, which is never cut.
pub(super) fn model_refused_words(cause: &str) -> String {
    with_way_out(cause, MODEL_WAY_OUT)
}

/// The error of a save from the model alone that the writer refused, with the technical sentence in the log: one for the work or memory the save would take has the
/// words of every such limit ([`size_words`]), and any other is what a person is told of its cause, with the way out.
pub(super) fn model_refusal(cmd: &str, e: &WriteError, changed: bool) -> NotMade {
    log::warn!("`{cmd}` could not save the drawing: {e}");
    if e.is_past_room() {
        return NotMade::TooLarge(failed(cmd, size_words(changed)));
    }
    let way_out = if e.is_too_large() {
        NOTHING_WRITTEN
    } else if e.say() == Say::Own {
        OWN_WAY_OUT
    } else {
        MODEL_WAY_OUT
    };
    NotMade::of(failed(cmd, with_way_out(&e.for_a_person(), way_out)), e.is_too_large())
}

/// Whether `cause`, why there is no copy of the drawing for the writer (`flatten`), is a size: every cause but an object that no save writes whole is.
pub(super) fn is_of_a_size(cause: &str) -> bool {
    !is_of_an_object(cause)
}

/// The refusal of a save from the model alone for `cause`, a reason of the engine's own. One of a size names no other type: the caller does, which knows the ones that
/// take the drawing.
pub(super) fn model_refusal_of(cmd: &str, cause: &str, too_large: bool, changed: bool) -> NotMade {
    let words = if cause == TOO_MUCH {
        size_words(changed)
    } else if too_large {
        with_way_out(cause, NOTHING_WRITTEN)
    } else {
        model_refused_words(cause)
    };
    NotMade::of(failed(cmd, words), too_large)
}

/// The refusal of a save into a file for `cause`, as [`model_refusal_of`] gives one of a save from the model.
pub(super) fn splice_refusal(cmd: &str, cause: &str, flat: bool, too_large: bool, changed: bool) -> NotMade {
    let words = if cause == TOO_MUCH {
        size_words(changed)
    } else if too_large {
        with_way_out(cause, if changed { UNDO_TO_SAVE } else { NOTHING_WRITTEN })
    } else {
        refused_words(cause, flat)
    };
    NotMade::of(failed(cmd, words), too_large)
}

/// The error of a save into a file that the writer refused, with the technical sentence in the log. One for the work or memory the save would take has the words of
/// every such limit ([`size_words`]: the writer's own figures say nothing to a person). A group with no name that holds data has words of its own
/// ([`group_refused_words`]), and so have a group of a flat drawing and a file that cannot say another kind of document.
pub(super) fn refusal(cmd: &str, e: &WriteError, flat: bool, changed: bool) -> NotMade {
    log::warn!("`{cmd}` could not save the drawing: {e}");
    let words = match e {
        _ if e.is_past_room() => return NotMade::TooLarge(failed(cmd, size_words(changed))),
        WriteError::Group { page, page_nth, nth, .. } => group_refused_words(page, *page_nth, *nth),
        WriteError::MediaType(_) => kind_refused_words(e),
        // A group of a flat drawing that holds data of its own: a flat file has no place for it. The group first (the window shows the first 1,000 characters of a message), what to do
        // with the data, and nothing to take back: the cause is the group's data, which a later change does not undo, so the way out of the other refusals of a flat file ("Undo the change") is not said.
        WriteError::FlatGroup { .. } => {
            crate::shown(&format!(said!("the drawing could not be saved: {why}. Nothing was written."), why = e), MOST_SHOWN)
        }
        other if other.is_too_large() => {
            let way_out = if changed { UNDO_TO_SAVE } else { NOTHING_WRITTEN };
            return NotMade::TooLarge(failed(cmd, with_way_out(&other.for_a_person(), way_out)));
        }
        other => writer_refused_words(other, flat),
    };
    NotMade::Refused(failed(cmd, words))
}

/// The words of a refusal of a save of an `.odg` for the work or memory it would take, the same for the steps of the copy, for the memory and for the reader's own items:
/// **one reason**, with no count in it, and the undo only when the drawing has a change to take back. The way out ([`MEMORY_WAY_OUT`]) is taken out by the command, which names
/// the types that take the drawing.
pub(super) fn size_words(changed: bool) -> String {
    let why = if changed { format!(said!("{why}; undo the change (edit.undo) to save as an .odg"), why = TOO_MUCH) } else { TOO_MUCH.to_owned() };
    format!("{}{MEMORY_WAY_OUT}", refused(&why))
}

/// The sentence that the drawing could not be saved, for the cause `why`.
fn refused(why: &str) -> String {
    format!(said!("the drawing could not be saved: {why}."), why = why)
}

/// The way out of a refusal of a save into a file: a redo for a cause an undo made (found in the technical sentence `cause`), the form's or DiaCraft's own for those
/// kinds, and otherwise the undo of the change.
fn way_out_after(cause: &str, say: Option<Say>, flat: bool) -> &'static str {
    match (cause.contains(PUT_BACK), cause.contains(STYLE_TAKEN_BACK), flat) {
        (true, _, false) => WAY_OUT_REDO,
        (true, _, true) => FLAT_WAY_OUT_REDO,
        (false, true, false) => WAY_OUT_REDO_STYLE,
        (false, true, true) => FLAT_WAY_OUT_REDO_STYLE,
        (false, false, _) if say == Some(Say::FileForm) => FILE_FORM_WAY_OUT,
        (false, false, _) if say == Some(Say::Own) => OWN_WAY_OUT,
        (false, false, false) => WAY_OUT,
        (false, false, true) => FLAT_WAY_OUT,
    }
}

/// The cause of a refusal, cut to leave room for the way out, which is never cut.
fn with_way_out(cause: &str, way_out: &str) -> String {
    let mut words = crate::shown(&refused(cause.trim_end_matches('.')), MOST_SHOWN.saturating_sub(way_out.len()));
    words.push_str(way_out);
    words
}

/// The words of a refusal to save as another kind of document: the writer's, with the way out ([`KIND_WAY_OUT`]).
fn kind_refused_words(e: &WriteError) -> String {
    with_way_out(&e.to_string(), KIND_WAY_OUT)
}

/// The words of the refusal of a group with no name that has data of DiaCraft's or a link to a master: **which group needs a name, and what a person can do**, and nothing
/// to take back. The file finds a group's data by the group's name (`diacraft_odg`'s `WriteError::Group` says why in its own words, which the command line and the library keep), so a group
/// with no name that has data cannot be saved into the file as it is. The cause is the group's, not the last change: a second save, a save after another shape is moved and an undo of that
/// move all leave it as it is, so the way out of every other refusal, "Undo the change (edit.undo) to save", would send a person to take back what they had not done. The words say what the
/// group is, and three ways out that hold whatever was done last: name it, put its data on a shape beside it, or Save As a `.diacraft` file, which holds it. The first words of the message
/// are what the window shows (it cuts a refusal at 1,000 characters), so the group comes first and the whole is 296 characters for a page called `Page-1`. A flat file has no such words: its writer raises `WriteError::FlatGroup` for a group's data (the arm of [`refusal`]), never `Group`.
fn group_refused_words(page: &str, page_nth: u32, nth: u32) -> String {
    let page = crate::shown(page, MOST_PAGE_NAME);
    if page_nth > 1 {
        return format!(
            said!(
                "the drawing could not be saved: the group with no name numbered {nth} on the page \"{page}\" (the page numbered {place} of that name) has data of its own or a link to a master, which an .odg keeps only under the group's name. Name it, put its data on a shape beside it, or use Save As for a .diacraft file, which holds it. Nothing was written."
            ),
            nth = nth,
            page = page,
            place = page_nth
        );
    }
    format!(
        said!(
            "the drawing could not be saved: the group with no name numbered {nth} on the page \"{page}\" has data of its own or a link to a master, which an .odg keeps only under the group's name. Name it, put its data on a shape beside it, or use Save As for a .diacraft file, which holds it. Nothing was written."
        ),
        nth = nth,
        page = page
    )
}
