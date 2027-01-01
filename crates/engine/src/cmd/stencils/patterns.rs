//! `pattern.new`, `pattern.properties`, `pattern.duplicate`, `pattern.delete`, `pattern.uses` and `pattern.list`: the fill patterns, line patterns and line ends of the drawing.
//!
//! A pattern is a master whose `PatternFlags` say what it covers and how, so it is edited with `master.edit`, updated with `master.close` and renamed with
//! `master.rename`. These commands do what only a pattern has. All but the list act on the drawing's own masters. A shape names its pattern by `USE`, so a pattern that is changed changes on
//! every shape, and one in use keeps its type. One that shapes use is deleted all the same: their cells stay, and they are drawn plainly until a pattern of that name is there again.

use std::sync::Arc;

use diacraft_doc::{Document, Master, SharedVec};
use serde_json::{Value, json};

use crate::cmd::master_add::{add_blank, room};
use crate::cmd::master_delete;
use crate::cmd::masters::{self, Target};
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, optional_text, required_text};
use crate::error::{Result, bad, failed, shown};
use crate::session::DocId;
use crate::stencil::document_stencil::{self, Uses};
use crate::stencil::store::master_follow::follow_rename;
use crate::stencil::{Pattern, master_add};
use crate::{Session, undo_label};

/// The most patterns `pattern.list` gives.
pub(crate) const MAX_LISTED_PATTERNS: usize = 1_000;

/// The name of a new pattern that is given none, which gets a number where it is taken.
const NEW_NAME: &str = "Pattern";

/// What a call says of the type of a pattern: each is `None` where the call leaves it out.
struct Asked<'a> {
    kind: Option<&'a str>,
    mode: Option<&'a str>,
    scaled: Option<bool>,
}

impl Asked<'_> {
    fn read<'a>(p: &'a Value, cmd: &str) -> Result<Asked<'a>> {
        Ok(Asked { kind: optional_text(p, "kind", cmd)?, mode: optional_text(p, "mode", cmd)?, scaled: optional_bool(p, "scaled", cmd)? })
    }

    fn is_empty(&self) -> bool {
        self.kind.is_none() && self.mode.is_none() && self.scaled.is_none()
    }

    /// The pattern the call makes of `held`: what it leaves out stays, but the mode of another kind, which is then the kind's first.
    fn over(&self, held: Option<Pattern>, cmd: &str) -> Result<Pattern> {
        let kind = match self.kind {
            Some(word) => kind_word(word, cmd)?,
            None => held.map(Pattern::word).ok_or_else(|| bad(cmd, "missing `kind`"))?,
        };
        let of_kind = || Pattern::MODES.iter().filter(move |pattern| pattern.word() == kind);
        let wanted = self.mode.or_else(|| held.filter(|held| held.word() == kind).map(Pattern::mode_word));
        let found = match wanted {
            Some(mode) => of_kind().find(|pattern| pattern.mode_word().eq_ignore_ascii_case(mode)),
            None => of_kind().next(),
        };
        let pattern = found.ok_or_else(|| {
            let modes: Vec<&str> = of_kind().map(|pattern| pattern.mode_word()).collect();
            bad(cmd, format!("`mode` of a {kind} pattern is one of {}; not `{}`", modes.join(", "), shown(wanted.unwrap_or_default())))
        })?;
        Ok(pattern.with_scaled(self.scaled.unwrap_or_else(|| held.is_some_and(Pattern::is_scaled))))
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "pattern.new",
            "New Pattern",
            [],
            None,
            "kind: text, fill, line or line_end. What the pattern is for; name: text, optional, 1 to 255 characters with no control character. No other master of the \
             drawing holds it in any case (default: Pattern, with .1, .2 and so on where it is taken); mode: text, optional. How it covers. For a fill repeated (the \
             default), centered for one copy in the middle or stretched for one copy as big as the shape. For a line bent (the default) for copies that follow the line, \
             straight for copies that are turned and not bent, once for one copy over the whole line or on_top for copies on a line that is drawn too. For a line end turned \
             (the default) with the line or upright; scaled: true or false, optional, whether it grows and shrinks with the drawing scale of the page (default: false). \
             The pattern has nothing in it until something is drawn in its window (master.edit), and shapes take it with shape.format and pattern_stencil. One undo step \
             named New Custom Pattern. The answer is {id, name, kind, mode, scaled}",
            has_document,
            new
        ),
        cmd!(
            "pattern.properties",
            "Pattern Properties",
            [],
            None,
            "pattern: the pattern's id (a whole number or its text) or its name; name: text, optional, 1 to 255 characters with no control character. One that another master holds gets a point and a \
             number, as with master.rename. Shapes that have the pattern keep it; \
             kind: text, optional, as pattern.new takes it. It is refused while something uses the pattern; mode: text, optional, as pattern.new takes it for the kind; \
             scaled: true or false, optional, as pattern.new takes it. At least one of them is given. Every shape that has the pattern is drawn anew. A pattern that is open \
             in a window is refused. One undo step named Master Properties. The answer is {id, name, kind, mode, scaled, taken, changed}: taken is true when another master held the name asked for",
            has_document,
            properties
        ),
        cmd!(
            "pattern.duplicate",
            "Duplicate Pattern",
            [],
            None,
            "pattern: the pattern's id (a whole number or its text) or its name; name: text, optional, the copy's name, as pattern.new takes it (default: the pattern's name \
             with .1, .2 and so on). The copy is a pattern of its own: a change of one does not change the other. One undo step named Duplicate. The answer is {id, name}",
            has_document,
            duplicate
        ),
        cmd!(
            "pattern.delete",
            "Delete Pattern",
            [],
            None,
            "pattern: the pattern's id (a whole number or its text) or its name. The shapes that use it are not changed: their cells go on naming it, their fills and lines are drawn \
             solid and their line ends are none, until the drawing has a pattern of that name again. It is refused while it is open in a window, and when a style, a page, \
             another master or a data graphic uses it. One undo step named Clear. The answer is {id, name, shapes}: shapes is how many shapes used it",
            has_document,
            delete
        ),
        cmd!(
            query "pattern.uses",
            "Pattern Uses",
            [],
            None,
            "pattern: the pattern's id (a whole number or its text) or its name. The answer is {id, name, kind, mode, scaled, used, shapes}: used says whether anything \
             uses it, and shapes how many shapes do, which pattern.delete leaves with no pattern to draw. It changes nothing",
            has_document,
            uses
        ),
        cmd!(
            query "pattern.list",
            "List Patterns",
            [],
            None,
            "stencil: text, optional, the id of an open stencil file whose patterns are listed (default: `document`, the drawing's own); \
             kind: text, optional, fill, line or line_end (default: all three). The answer is {stencil, patterns, total}: at most 1000 patterns in their order, each as stencil.list gives a master, with \
             kind and mode, scaled, name_u (the name shapes know it by), unique_id (another one after every change), empty (true while it has no shape) and built_in (the id of the built-in master it is a copy of, or null). \
             Hidden masters are left out",
            has_document,
            list
        ),
    ]
}

/// The kind `word` names.
fn kind_word(word: &str, cmd: &str) -> Result<&'static str> {
    let found = Pattern::MODES.iter().map(|pattern| pattern.word()).find(|kind| kind.eq_ignore_ascii_case(word));
    found.ok_or_else(|| bad(cmd, format!("`kind` must be fill, line or line_end; not `{}`", shown(word))))
}

/// The name a call gives, which keeps the rule of a master's name.
fn given_name(p: &Value, cmd: &str) -> Result<Option<String>> {
    let name = optional_text(p, "name", cmd)?;
    if let Some(name) = name {
        masters::check_name(name).map_err(|rule| bad(cmd, rule))?;
    }
    Ok(name.map(str::to_owned))
}

/// Refuses `name` where a master holds it.
fn refuse_taken(doc: &Document, name: &str, cmd: &str) -> Result<()> {
    if masters::taken(doc, usize::MAX, name) { Err(bad(cmd, format!("another master of the drawing is called {}", shown(name)))) } else { Ok(()) }
}

/// What the call names as `pattern`: an `ID` or a name.
fn pattern_key(p: &Value, cmd: &str) -> Result<String> {
    match p.get("pattern") {
        None | Some(Value::Null) => Err(bad(cmd, "missing `pattern`")),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(Value::Number(n)) if n.is_u64() => Ok(n.to_string()),
        Some(_) => Err(bad(cmd, "`pattern` must be text (an id or a name) or a whole number (an id)")),
    }
}

/// The pattern `key` names in `doc`, as its place among the masters and what it is.
fn pattern_at(doc: &Document, key: &str, cmd: &str) -> Result<(usize, Arc<Master>, Pattern)> {
    let at = masters::position(&document_stencil::opened(doc), key, cmd, &Target::Drawing)?;
    let master = doc.masters.get(at).cloned().ok_or_else(|| failed(cmd, "the pattern is no longer there"))?;
    match master.pattern_flags.and_then(Pattern::of_flags) {
        Some(pattern) => Ok((at, master, pattern)),
        None => Err(bad(cmd, format!("{} is a master and no pattern", masters::named(&master)))),
    }
}

/// Who uses each master of `doc`, or the words of a drawing that is too large to say.
fn scanned(doc: &Document, cmd: &str) -> Result<Uses> {
    let uses = Uses::scan(doc);
    if uses.is_cut() { Err(failed(cmd, "This drawing is too large to check whether the pattern is used: nothing was changed.")) } else { Ok(uses) }
}

/// Who uses the master `id`, in words, or `None` where nothing does.
fn users_of(doc: &Document, id: u32, cmd: &str) -> Result<Option<String>> {
    Ok(scanned(doc, cmd)?.of(id).map(master_delete::users))
}

fn answer(id: u32, name: &str, pattern: Pattern) -> Value {
    json!({ "id": id, "name": name, "kind": pattern.word(), "mode": pattern.mode_word(), "scaled": pattern.is_scaled() })
}

/// Adds an empty pattern → `{id, name, kind, mode, scaled}`.
fn new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "pattern.new";
    required_text(p, "kind", ID)?;
    let pattern = Asked::read(p, ID)?.over(None, ID)?;
    let given = given_name(p, ID)?;
    s.in_document(ID, &DocId::Drawing, |s| {
        let doc = s.document_or(ID)?;
        room(s, doc, &Target::Drawing, 1, ID)?;
        let name = match given {
            Some(name) => refuse_taken(doc, &name, ID).map(|()| name)?,
            None => masters::apart(doc, NEW_NAME),
        };
        let id = add_blank(s, &name, (ID, undo_label::NEW_PATTERN), |master| {
            master.pattern_flags = Some(pattern.flags());
            Ok(())
        })?;
        Ok(answer(id, &name, pattern))
    })
}

/// Changes the name of a pattern, what it is for and how it covers → `{id, name, kind, mode, scaled, taken, changed}`.
fn properties(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "pattern.properties";
    let key = pattern_key(p, ID)?;
    let (asked, name) = (Asked::read(p, ID)?, given_name(p, ID)?);
    if asked.is_empty() && name.is_none() {
        return Err(bad(ID, "Give at least one of name, kind, mode and scaled."));
    }
    s.in_document(ID, &DocId::Drawing, |s| {
        let doc = s.document_or(ID)?;
        let (at, master, held) = pattern_at(doc, &key, ID)?;
        masters::refuse_if_open(s, doc, at, &Target::Drawing, ID)?;
        let next = asked.over(Some(held), ID)?;
        if next.word() != held.word()
            && let Some(users) = users_of(doc, master.id, ID)?
        {
            return Err(failed(ID, format!("{} is used by {users} in this drawing: its type stays", masters::named(&master))));
        }
        // A name is written as `master.rename` writes it: apart from the other masters' names.
        let given = name.as_deref().map(|name| masters::apart_except(doc, at, name));
        if let Some(given) = &given {
            masters::check_name(given).map_err(|rule| bad(ID, rule))?;
        }
        let universal = if given.is_some() { masters::universal_for(doc, at, ID)? } else { masters::Universal::Keep };
        s.edit_if(undo_label::MASTER_PROPERTIES, |doc| {
            masters::changing(doc, &[master.id], ID, |doc| {
                let slot = doc.masters.get_mut(at).ok_or_else(|| failed(ID, "the pattern is no longer there"))?;
                let slot = Arc::make_mut(slot);
                let flags = Some(next.flags_over(slot.pattern_flags.unwrap_or(0)));
                let mut changed = slot.pattern_flags != flags;
                slot.pattern_flags = flags;
                let old = masters::instance_name(slot);
                changed |= given.as_deref().is_some_and(|given| masters::write_name(slot, given, &universal));
                let mut out = answer(master.id, &masters::named(slot), next);
                if let (Some(old), Some(given)) = (old, &given) {
                    changed |= follow_rename(doc, master.id, &old, given);
                }
                out["taken"] = json!(given != name);
                out["changed"] = json!(changed);
                Ok((out, changed))
            })
        })
    })
}

/// Adds a copy of a pattern → `{id, name}`.
fn duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "pattern.duplicate";
    let (key, given) = (pattern_key(p, ID)?, given_name(p, ID)?);
    s.in_document(ID, &DocId::Drawing, |s| {
        let doc = s.document_or(ID)?;
        room(s, doc, &Target::Drawing, 1, ID)?;
        let (_, master, _) = pattern_at(doc, &key, ID)?;
        let name = match given {
            Some(name) => refuse_taken(doc, &name, ID).map(|()| name)?,
            None => masters::apart(doc, masters::first_name(&master).unwrap_or(NEW_NAME)),
        };
        let id = s.edit(undo_label::DUPLICATE, |doc| {
            let copy = master_add::copy_beside(doc, master.id, &name).map_err(|problem| problem.into_engine(ID))?;
            master_add::add(doc, copy, None).map_err(|problem| problem.into_engine(ID))
        })?;
        Ok(json!({ "id": id, "name": name }))
    })
}

/// Deletes a pattern, as `master.delete` does, and leaves the cells of the shapes that name it → `{id, name, shapes}`.
fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "pattern.delete";
    let key = pattern_key(p, ID)?;
    s.in_document(ID, &DocId::Drawing, |s| {
        let doc = s.document_or(ID)?;
        let (_, master, _) = pattern_at(doc, &key, ID)?;
        let shapes = scanned(doc, ID)?.of(master.id).map_or(0, |used| used.shapes);
        master_delete::delete_in_active(s, &[master.id.to_string()], &Target::Drawing, undo_label::CLEAR)?;
        Ok(json!({ "id": master.id, "name": masters::named(&master), "shapes": shapes }))
    })
}

/// Says what a pattern is and what uses it → `{id, name, kind, mode, scaled, used, shapes}`.
fn uses(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "pattern.uses";
    let key = pattern_key(p, ID)?;
    let doc = s.document_of(&DocId::Drawing).ok_or_else(|| failed(ID, "no document open"))?;
    let (_, master, pattern) = pattern_at(&doc, &key, ID)?;
    let used = scanned(&doc, ID)?.of(master.id);
    let mut out = answer(master.id, &masters::named(&master), pattern);
    out["used"] = json!(used.is_some());
    out["shapes"] = json!(used.map_or(0, |used| used.shapes));
    Ok(out)
}

/// Lists the patterns of the drawing, or of an open stencil file → `{stencil, patterns, total}`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "pattern.list";
    let kind = optional_text(p, "kind", ID)?.map(|word| kind_word(word, ID)).transpose()?;
    let stencil = optional_text(p, "stencil", ID)?.unwrap_or(document_stencil::ID).to_owned();
    let is_listed = |master: &Master| {
        !master.hidden() && master.pattern_flags.and_then(Pattern::of_flags).is_some_and(|pattern| kind.is_none_or(|kind| pattern.word() == kind))
    };
    if stencil == document_stencil::ID {
        let doc = s.document_of(&DocId::Drawing).ok_or_else(|| failed(ID, "no document open"))?;
        // The entries of the patterns alone are made: a drawing may hold thousands of other masters.
        let patterns: Vec<Arc<Master>> = doc.masters.iter().filter(|m| is_listed(m)).cloned().collect();
        let total = patterns.len();
        let mut only = Document::clone(&doc);
        only.masters = SharedVec::from_vec(patterns.into_iter().take(MAX_LISTED_PATTERNS).collect());
        let opened = document_stencil::opened(&only);
        let rows: Vec<Value> =
            opened.entries().iter().map(|entry| row(entry.to_json(), entry.top_shapes, only.masters.get(entry.position))).collect();
        return Ok(json!({ "stencil": stencil, "patterns": rows, "total": total }));
    }
    let opened = crate::cmd::stencils::stencil_for_use(s, &stencil, ID)?
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        .ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(&stencil))))?;
    let of_kind: Vec<_> = opened
        .entries()
        .iter()
        .filter(|entry| !entry.hidden && entry.pattern.is_some_and(|pattern| kind.is_none_or(|kind| pattern.word() == kind)))
        .collect();
    let rows: Vec<Value> = of_kind.iter().take(MAX_LISTED_PATTERNS).map(|entry| row(entry.to_json(), entry.top_shapes, None)).collect();
    Ok(json!({ "stencil": stencil, "patterns": rows, "total": of_kind.len() }))
}

/// The row of a pattern: what `stencil.list` says of a master, and what a list of patterns needs beside it.
fn row(mut listed: Value, shapes: usize, master: Option<&Arc<Master>>) -> Value {
    if let Some(map) = listed.as_object_mut() {
        // `stencil.list` calls the kind `pattern`: a row here has both names.
        let kind = map.get("pattern").cloned().unwrap_or(Value::Null);
        map.insert("kind".to_owned(), kind);
        map.insert("empty".to_owned(), json!(shapes == 0));
        map.insert("name_u".to_owned(), json!(master.and_then(|m| m.name_u.as_deref())));
        map.insert("unique_id".to_owned(), json!(master.and_then(|m| m.unique_id.as_deref())));
        map.insert("built_in".to_owned(), json!(master.and_then(|m| crate::stencil::builtin_of_master(m)).map(|spec| spec.id)));
    }
    listed
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/patterns/tests.rs"]
mod tests;
