//! AutoCorrect as commands: the person's switches, replacement lists and exceptions, and the correction of a text as a step of its own.
//!
//! The first five are settings of the person: nothing is written into a drawing and there is no undo step. `text.autocorrect` applies what it is given as one step named
//! AutoCorrect; no command corrects a text by itself.

use diacraft_doc::lang::{self, Tag};
use diacraft_prefs::{AutoCorrectPrefs, MAX_EXCEPTION_CHARS, MAX_EXCEPTIONS};
use diacraft_proof::autocorrect::{Exceptions, Replacements};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::dictionary::saved;
use crate::cmd::format::{entry_of, range_list_of};
use crate::cmd::params::{known_keys, optional_bool, target_page};
use crate::cmd::{CommandSpec, always, has_document, optional_text, refuse_in_group, required_text, required_u32};
use crate::draw::{self, RangeFormat, TextEdit};
use crate::error::{Result, bad, failed, shown};
use crate::formatting::{Position, TextFormat};
use crate::language::autocorrect::ListEdit;
use crate::undo_label;

/// The switches, in the order the answer lists them.
const SWITCHES: [&str; 10] = [
    "two_initial_capitals",
    "sentence_capitals",
    "day_names",
    "caps_lock",
    "replace_text",
    "smart_quotes",
    "fractions",
    "ordinals",
    "dashes",
    "arrows_and_faces",
];

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut specs = settings_specs();
    specs.push(cmd!(
        "text.autocorrect",
        "AutoCorrect",
        ["Insert", "Text"],
        None,
        "id: whole number, the shape; changes: array. Entries of {start, end, text}, at most 256, counted in the characters of the text before the change, in order and \
         apart (two may touch); superscript: array, optional. Entries [start, end] of the characters to raise, counted in the text as it is after the changes; page: whole \
         number, optional, the id of the page (default: the first page with the shape)",
        has_document,
        apply_command
    ));
    specs
}

/// The commands that read and change the person's AutoCorrect settings.
fn settings_specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "autocorrect.options",
            "AutoCorrect Options",
            ["Review", "Proofing"],
            None,
            "two_initial_capitals: boolean, optional, correct two initial capitals; sentence_capitals: boolean, optional, capitalize the first letter of a sentence; \
             day_names: boolean, optional, capitalize the names of days; caps_lock: boolean, optional, correct accidental use of the Caps Lock key; replace_text: boolean, \
             optional, replace text as you type; smart_quotes: boolean, optional, straight quotation marks become curly ones; fractions: boolean, optional, one character \
             for 1/4, 1/2 and 3/4; ordinals: boolean, optional, raise the letters of ordinals such as 1st; dashes: boolean, optional, a dash for two hyphens between \
             spaces; arrows_and_faces: boolean, optional, symbols for arrows and faces",
            always,
            options_command
        ),
        cmd!(
            query "autocorrect.entries",
            "Show AutoCorrect Entries",
            ["Review", "Proofing"],
            None,
            "language: text, optional, the language whose list is shown, as a tag such as en-US (default: the drawing's language)",
            always,
            entries_command
        ),
        cmd!(
            "autocorrect.set_entry",
            "Add AutoCorrect Entry",
            ["Review", "Proofing"],
            None,
            "language: text, the language of the list, as a tag such as en-US; typed: text, what is typed, at most 64 characters; replacement: text, what it becomes, at \
             most 1,024 characters",
            always,
            set_entry_command
        ),
        cmd!(
            "autocorrect.remove_entry",
            "Delete AutoCorrect Entry",
            ["Review", "Proofing"],
            None,
            "language: text, the language of the list, as a tag such as en-US; typed: text, the typed text of the entry to delete",
            always,
            remove_entry_command
        ),
        cmd!(
            "autocorrect.exceptions",
            "AutoCorrect Exceptions",
            ["Review", "Proofing"],
            None,
            "list: initial_caps or first_letter, the list to change; add: text, optional, a word to add, of at most 64 characters with no space; remove: text, optional, a \
             word of your own to take out",
            always,
            exceptions_command
        ),
    ]
}

/// The switches of `prefs` in the order of [`SWITCHES`].
fn switches(prefs: &mut AutoCorrectPrefs) -> [&mut bool; 10] {
    [
        &mut prefs.two_initial_capitals,
        &mut prefs.sentence_capitals,
        &mut prefs.day_names,
        &mut prefs.caps_lock,
        &mut prefs.replace_text,
        &mut prefs.smart_quotes,
        &mut prefs.fractions,
        &mut prefs.ordinals,
        &mut prefs.dashes,
        &mut prefs.arrows_and_faces,
    ]
}

fn options_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "autocorrect.options";
    refuse_in_group(s, ID)?;
    let mut wanted = [None; SWITCHES.len()];
    for (slot, key) in wanted.iter_mut().zip(SWITCHES) {
        *slot = optional_bool(p, key, ID)?;
    }
    let mut next = s.proofing_mut().autocorrect_prefs().clone();
    let mut changed = Vec::new();
    for ((target, value), key) in switches(&mut next).into_iter().zip(wanted).zip(SWITCHES) {
        if let Some(value) = value
            && *target != value
        {
            *target = value;
            changed.push(key);
        }
    }
    let mut answer = json!({ "changed": changed });
    for (key, value) in SWITCHES.iter().zip(switches(&mut next)) {
        answer[*key] = json!(*value);
    }
    let done = s.proofing_mut().change_autocorrect_prefs(next);
    Ok(saved(answer, done.unsaved))
}

/// The primary subtag of the language `given` names, which names its list.
fn primary_of(given: &str, cmd: &str) -> Result<String> {
    let tag = lang::parse(given.trim()).map_err(|problem| bad(cmd, format!("`language` must be a language tag such as de-DE: {problem}")))?;
    if lang::is_no_language(tag.as_str()) {
        return Err(bad(cmd, "`language` must be a language"));
    }
    Ok(tag.primary().to_owned())
}

/// The language a run with none of its own is in, in the open drawing; with none open the person's.
fn drawing_language(s: &mut Session) -> Tag {
    s.with_proofing(|_, document, _| document.clone()).unwrap_or_else(|| s.preferred_language().cloned().unwrap_or_else(lang::fallback_language))
}

/// The English name of the language of the primary subtag `tag`, or the subtag where it names no language.
fn name_of(tag: &str) -> String {
    lang::parse(tag).map_or_else(|_| tag.to_owned(), |parsed| lang::english_name(&parsed))
}

fn entries_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "autocorrect.entries";
    let language = match optional_text(p, "language", ID)? {
        Some(given) => primary_of(given, ID)?,
        None => drawing_language(s).primary().to_owned(),
    };
    let listed = s.proofing_mut().autocorrect_list(&language);
    let standing = Replacements::default_for(&language);
    let entries: Vec<Value> = listed
        .list
        .rows()
        .map(|(typed, replacement)| json!({ "typed": typed, "replacement": replacement, "own": standing.get(typed) != Some(replacement) }))
        .collect();
    let mut with_a_list = s.proofing_mut().autocorrect_languages();
    with_a_list.insert(drawing_language(s).primary().to_owned());
    let languages: Vec<Value> = with_a_list.iter().map(|tag| json!({ "tag": tag, "name": name_of(tag) })).collect();
    let mut answer = json!({ "language": language, "entries": entries, "count": listed.list.len(), "languages": languages });
    if let Some(why) = listed.problem {
        answer["list_error"] = json!(why);
    }
    Ok(answer)
}

fn set_entry_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "autocorrect.set_entry";
    refuse_in_group(s, ID)?;
    let language = primary_of(required_text(p, "language", ID)?, ID)?;
    let typed = required_text(p, "typed", ID)?;
    let replacement = required_text(p, "replacement", ID)?;
    // A row past a limit is a fault of the call, whatever the list holds.
    Replacements::default().set(typed, replacement).map_err(|why| bad(ID, why.to_string()))?;
    let edit = ListEdit { language: language.clone(), typed: typed.to_owned(), replacement: Some(replacement.to_owned()) };
    let done = s.proofing_mut().change_autocorrect_list(edit).map_err(|why| failed(ID, why))?;
    let answer = json!({ "language": language, "typed": typed, "replacement": replacement, "changed": done.changed });
    Ok(saved(answer, done.unsaved))
}

fn remove_entry_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "autocorrect.remove_entry";
    refuse_in_group(s, ID)?;
    let language = primary_of(required_text(p, "language", ID)?, ID)?;
    let typed = required_text(p, "typed", ID)?;
    let edit = ListEdit { language: language.clone(), typed: typed.to_owned(), replacement: None };
    let done = s.proofing_mut().change_autocorrect_list(edit).map_err(|why| failed(ID, why))?;
    Ok(saved(json!({ "language": language, "typed": typed, "changed": done.changed }), done.unsaved))
}

fn exceptions_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "autocorrect.exceptions";
    refuse_in_group(s, ID)?;
    let first_letter = match required_text(p, "list", ID)? {
        "initial_caps" => false,
        "first_letter" => true,
        other => return Err(bad(ID, format!("`list` must be initial_caps or first_letter, not `{}`", shown(other)))),
    };
    let (add, remove) = (optional_text(p, "add", ID)?, optional_text(p, "remove", ID)?);
    let mut next = s.proofing_mut().autocorrect_prefs().clone();
    let carried = Exceptions::default();
    let (own, standing): (&mut Vec<String>, Vec<&str>) = if first_letter {
        (&mut next.exceptions.first_letter, carried.first_letter().collect())
    } else {
        (&mut next.exceptions.initial_caps, carried.initial_caps().collect())
    };
    if let Some(word) = remove {
        take_exception_out(own, &standing, first_letter, word, ID)?;
    }
    if let Some(word) = add {
        put_exception_in(own, &standing, first_letter, word, ID)?;
    }
    let effective = Exceptions::with(&next.exceptions.initial_caps, &next.exceptions.first_letter);
    let own = json!({ "initial_caps": next.exceptions.initial_caps, "first_letter": next.exceptions.first_letter });
    let done = s.proofing_mut().change_autocorrect_prefs(next);
    let answer = json!({
        "initial_caps": effective.initial_caps().collect::<Vec<_>>(),
        "first_letter": effective.first_letter().collect::<Vec<_>>(),
        "own": own,
        "changed": done.changed,
    });
    Ok(saved(answer, done.unsaved))
}

/// Whether `a` and `b` are one entry: the abbreviations are compared in small letters.
fn same_entry(first_letter: bool, a: &str, b: &str) -> bool {
    if first_letter { a.to_lowercase() == b.to_lowercase() } else { a == b }
}

/// Takes `word` out of the person's own entries; an entry DiaCraft carries stays.
fn take_exception_out(own: &mut Vec<String>, standing: &[&str], first_letter: bool, word: &str, cmd: &str) -> Result<()> {
    let before = own.len();
    own.retain(|entry| !same_entry(first_letter, entry, word));
    if own.len() == before && standing.iter().any(|entry| same_entry(first_letter, entry, word)) {
        return Err(bad(cmd, format!("`{}` is on the list DiaCraft carries and cannot be removed", shown(word))));
    }
    Ok(())
}

/// Adds `word` to the person's own entries, unless it is on the list already.
fn put_exception_in(own: &mut Vec<String>, standing: &[&str], first_letter: bool, word: &str, cmd: &str) -> Result<()> {
    if word.is_empty() || word.chars().nth(MAX_EXCEPTION_CHARS).is_some() || word.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(bad(cmd, format!("`add` is one word of at most {MAX_EXCEPTION_CHARS} characters, with no space")));
    }
    if own.iter().map(String::as_str).chain(standing.iter().copied()).any(|entry| same_entry(first_letter, entry, word)) {
        return Ok(());
    }
    if own.len() >= MAX_EXCEPTIONS {
        return Err(failed(cmd, format!("a list takes at most {MAX_EXCEPTIONS} entries of your own")));
    }
    own.push(word.to_owned());
    Ok(())
}

/// The ranges `changes` gives, which stand in order and apart.
fn changes_of(p: &Value, cmd: &str) -> Result<Vec<TextEdit>> {
    let list = range_list_of(p, "changes", cmd)?.ok_or_else(|| bad(cmd, "missing `changes`"))?;
    let mut edits: Vec<TextEdit> = Vec::with_capacity(list.len());
    for entry in list {
        let (map, start, end) = entry_of(entry, "changes", cmd)?;
        known_keys(map, &["start", "end", "text"], "an entry of `changes`", "it takes start, end and text", cmd)?;
        if start > end {
            return Err(bad(cmd, format!("`changes` has a range that ends before it starts: {start} to {end}")));
        }
        // Two points at one place have no order between them.
        if let Some(last) = edits.last()
            && (start < last.end || (start == end && last.start == start && last.end == end))
        {
            return Err(bad(cmd, format!("`changes` must stand in order and must not overlap: the range {start} to {end} starts too early")));
        }
        edits.push(TextEdit { start, end, text: required_text(entry, "text", cmd)?.to_owned() });
    }
    Ok(edits)
}

/// The formats that raise the ranges of `superscript`.
fn superscript_of(p: &Value, cmd: &str) -> Result<Vec<RangeFormat>> {
    let Some(list) = range_list_of(p, "superscript", cmd)? else { return Ok(Vec::new()) };
    list.iter().map(|entry| raised(entry, cmd)).collect()
}

/// The format that raises the characters `[start, end]` of `entry`.
fn raised(entry: &Value, cmd: &str) -> Result<RangeFormat> {
    let offset = |value: &Value| value.as_u64().and_then(|n| usize::try_from(n).ok());
    let range = match entry.as_array().map(Vec::as_slice) {
        Some([start, end]) => offset(start).zip(offset(end)),
        _ => None,
    };
    let Some((start, end)) = range.filter(|(start, end)| start < end) else {
        return Err(bad(cmd, "each entry of `superscript` is [start, end], with the start before the end"));
    };
    let format = TextFormat { position: Some(Position::Superscript), ..TextFormat::default() };
    Ok(RangeFormat { start, end, format })
}

/// `text.autocorrect`: the changes and the raised letters as one step named AutoCorrect.
fn apply_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.autocorrect";
    let id = required_u32(p, "id", ID)?;
    let edits = changes_of(p, ID)?;
    let formats = superscript_of(p, ID)?;
    let page = target_page(s, p, &[id], ID)?;
    let holder = crate::cmd::container::text_shape(s, page, id);
    // A program obeys the text's lock as a person does.
    if !edits.is_empty()
        && let Some(why) = s.document().and_then(|doc| draw::text_edit::text_lock_refusal(doc, page, holder))
    {
        return Err(failed(ID, why));
    }
    s.edit_if(undo_label::AUTOCORRECT, |doc| {
        draw::note_typing();
        let changed = draw::apply_text_edits(doc, page, holder, &edits, &formats).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "id": id }), changed))
    })
}
