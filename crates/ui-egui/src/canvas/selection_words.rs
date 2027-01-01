//! What a screen reader is told of the shapes selected, as one line of words: what a shape is called and what it is, or how many are selected.

use diacraft_engine::doc::{Document, Owner, Resolver, Shape, ShapeRef, ShapeType, TextPart};
use diacraft_engine::draw::attached::attached_activity;
use diacraft_engine::draw::words_id;
use diacraft_engine::shown;
use diacraft_i18n::{tl, tn};

use crate::edit::scene::{Kind, MAX_CONNECTS, Scene};

/// The most characters of a text or a name that are said.
const MOST_CHARS: usize = 80;
/// The most characters of a text, and the most of its runs and markers, that are looked at for them.
const MOST_READ: usize = 4 * MOST_CHARS;
const MOST_PARTS: usize = 1_024;
/// The most bytes the text a master gives a shape is built to, its fields with the shape's own values among them.
const MOST_BYTES: usize = 4 * MOST_READ;

/// What the shape `id` of `page` is called, then what it is: "Pump, Rectangle". A connector glued at both ends says the two: "Dynamic connector from Pump to Tank". An event attached to an activity
/// says so: "Timer, Intermediate Event, attached to Check the request".
///
/// It is called by the text it shows, else by its name, else `Sheet.<ID>`. It is an instance of its master, else a guide, a connector, a line, a group, a picture or a shape. A name that only
/// repeats what it is ("Rectangle.12") stands alone. `scene` is the page as the pointer sees it, which knows a line that no master names.
pub(crate) fn of_shape(doc: &Document, scene: Option<&Scene>, page: u32, id: u32) -> String {
    let words = named_shape(doc, scene, page, id);
    let Some(activity) = attached_activity(doc, page, id) else { return words };
    // i18n: What a screen reader says of an activity that has no text, after "attached to".
    let name = shape_text(doc, page, activity).unwrap_or_else(|| tl!("the task").to_owned());
    // i18n: An attached event for a screen reader. {shape}: the words of the event; {name}: the text of the activity it is attached to.
    filled(tl!("{shape}, attached to {name}"), &[("{shape}", &words), ("{name}", &name)])
}

/// The words the shape `id` of `page` is known by (its own, else those of the member that its typing goes to): `None` when it shows none.
pub(crate) fn shape_text(doc: &Document, page: u32, id: u32) -> Option<String> {
    let res = Resolver::new(doc);
    shape_of(&res, page, words_id(doc, page, id)).and_then(|(at, shape)| text_of(&res, &at, shape))
}

/// What the shape `id` of `page` is called and what it is, or what it joins.
fn named_shape(doc: &Document, scene: Option<&Scene>, page: u32, id: u32) -> String {
    let res = Resolver::new(doc);
    let Some((at, shape)) = shape_of(&res, page, id) else { return sheet_name(id) };
    let called = called(doc, &res, page, &at, shape);
    let kind = scene.filter(|scene| scene.page == page).and_then(|scene| scene.get(id)).map(|item| item.kind);
    let own = is_own_connector(shape, kind);
    let what = what_it_is(doc, shape, kind, own);
    // The name the Connector tool gave says nothing that `what` does not.
    let named_so = repeats(&called, &what) || (own && repeats(&called, "Connector"));
    let ends = if shape.kind == ShapeType::Guide { None } else { ends_of(doc, &res, page, id) };
    match ends {
        Some((from, to)) => {
            // i18n: A connector for a screen reader. {what}: what it is ("Dynamic connector"); {from} and {to}: the two shapes it joins.
            let joined = filled(tl!("{what} from {from} to {to}"), &[("{what}", &what), ("{from}", &from), ("{to}", &to)]);
            if named_so { joined } else { with_what(&called, &joined) }
        }
        None if own && named_so => what,
        None if named_so => called,
        None => with_what(&called, &what),
    }
}

/// The text the shape `id` of `page` shows, else its name, else its universal name, else `Sheet.<ID>`: what a marker on it is described by.
pub(crate) fn called_of(doc: &Document, page: u32, id: u32) -> String {
    let res = Resolver::new(doc);
    shape_of(&res, page, id).map_or_else(|| sheet_name(id), |(at, shape)| called(doc, &res, page, &at, shape))
}

/// What the selection is: the words of its one shape or guide ([`of_shape`]), or how many are selected and what the first shape is called, or that nothing is.
pub(crate) fn of_selection(doc: &Document, scene: Option<&Scene>, page: u32, shapes: &[u32], guides: &[u32]) -> String {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    match (shapes, guides) {
        ([], []) => tl!("Nothing selected").to_owned(),
        ([one], []) | ([], [one]) => of_shape(doc, scene, page, *one),
        ([], _) => tn!(count(guides.len()), "{n} guide selected", "{n} guides selected"),
        ([first, ..], _) => {
            let selected = if guides.is_empty() {
                tn!(count(shapes.len()), "{n} shape selected", "{n} shapes selected")
            } else {
                let shapes = tn!(count(shapes.len()), "{n} shape", "{n} shapes");
                let guides = tn!(count(guides.len()), "{n} guide", "{n} guides");
                // i18n: {shapes}: "3 shapes"; {guides}: "2 guides".
                filled(tl!("{shapes} and {guides} selected"), &[("{shapes}", &shapes), ("{guides}", &guides)])
            };
            let res = Resolver::new(doc);
            let name = shape_of(&res, page, *first).map_or_else(|| sheet_name(*first), |(at, shape)| called(doc, &res, page, &at, shape));
            // i18n: {selected}: "3 shapes selected"; {name}: the text or the name of the shape that was selected first.
            filled(tl!("{selected}, first {name}"), &[("{selected}", &selected), ("{name}", &name)])
        }
    }
}

fn shape_of<'a>(res: &Resolver<'a>, page: u32, id: u32) -> Option<(ShapeRef, &'a Shape)> {
    let at = res.find_shape(Owner::Page(page), id)?;
    let shape: &'a Shape = res.shape(&at)?;
    Some((at, shape))
}

/// What a shape with neither a text nor a name goes by.
fn sheet_name(id: u32) -> String {
    format!("Sheet.{id}")
}

/// What a shape is called: the words it is known by ([`shape_text`]), else its name, else its universal name, else `Sheet.<ID>`, each cut at [`MOST_CHARS`] characters.
fn called(doc: &Document, res: &Resolver<'_>, page: u32, at: &ShapeRef, shape: &Shape) -> String {
    let words = text_of(res, at, shape).or_else(|| {
        let holder = words_id(doc, page, shape.id);
        (holder != shape.id).then(|| shape_of(res, page, holder)).flatten().and_then(|(at, held)| text_of(res, &at, held))
    });
    words.or_else(|| name_among([shape.name.as_deref(), shape.name_u.as_deref()])).unwrap_or_else(|| sheet_name(shape.id))
}

/// The first of `names` that holds anything to say.
fn name_among(names: [Option<&str>; 2]) -> Option<String> {
    names.into_iter().flatten().find_map(|name| words_of(name.chars()))
}

/// The text a shape shows: its own, or when it has none its master's with the shape's values in its fields.
fn text_of(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> Option<String> {
    if let Some(own) = &shape.text {
        return words_of(chars_of(&own.parts));
    }
    let step = res.master_step(at).ok().flatten()?;
    let master = res.shape(&step.shape)?.text.as_ref()?;
    words_of(chars_of(&diacraft_calc::inherited_text_with(res, at, master, MOST_BYTES, &mut |_, _| None).parts))
}

/// The characters of a text in order, its fields' among them.
fn chars_of(parts: &[TextPart]) -> impl Iterator<Item = char> {
    parts.iter().take(MOST_PARTS).flat_map(|part| match part {
        TextPart::Chars(chars) => chars.chars(),
        TextPart::Fld { text, .. } => text.chars(),
        _ => "".chars(),
    })
}

/// `chars` as words to say: line breaks, tabs and runs of blanks as one blank, cut at [`MOST_CHARS`] characters. `None` when there are none. A text of a million characters costs
/// [`MOST_READ`].
fn words_of(chars: impl Iterator<Item = char>) -> Option<String> {
    let mut words = String::new();
    for ch in chars.take(MOST_READ) {
        if !(ch.is_whitespace() || ch.is_control()) {
            words.push(ch);
        } else if !words.is_empty() && !words.ends_with(' ') {
            words.push(' ');
        }
    }
    let words = words.trim_end();
    (!words.is_empty()).then(|| shown(words, MOST_CHARS))
}

/// Whether `shape` is a connector of the Connector tool, which no master names: a line called `Connector.<ID>` by its universal name.
fn is_own_connector(shape: &Shape, kind: Option<Kind>) -> bool {
    shape.master.is_none() && kind == Some(Kind::Connector) && shape.name_u.as_deref().is_some_and(|name| repeats(name, "Connector"))
}

/// What a shape is: the name of its master, else its kind.
fn what_it_is(doc: &Document, shape: &Shape, kind: Option<Kind>, own_connector: bool) -> String {
    if let Some(name) = shape.master.and_then(|id| doc.master(id)).and_then(|m| name_among([m.name.as_deref(), m.name_u.as_deref()])) {
        return name;
    }
    let word = match (&shape.kind, kind) {
        // i18n: What a selected item is, for a screen reader, after its name: a guide line of the page.
        (ShapeType::Guide, _) => tl!("guide"),
        _ if own_connector => tl!("Dynamic connector"),
        // i18n: What a selected item is, for a screen reader, after its name: a drawn line.
        (_, Some(Kind::Connector)) => tl!("line"),
        // i18n: What a selected item is, for a screen reader, after its name: a group of shapes.
        (ShapeType::Group, _) => tl!("group"),
        // i18n: What a selected item is, for a screen reader, after its name.
        (ShapeType::Foreign, _) => tl!("picture"),
        // i18n: What a selected item is, for a screen reader, after its name.
        _ => tl!("shape"),
    };
    word.to_owned()
}

/// Whether the name `called` says no more than `what`: the same word, or the word with a number the program gave it ("Rectangle.12").
fn repeats(called: &str, what: &str) -> bool {
    let (called, what) = (called.to_lowercase(), what.to_lowercase());
    match called.strip_prefix(what.as_str()) {
        Some("") => true,
        Some(rest) => rest.strip_prefix('.').is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())),
        None => false,
    }
}

/// What the two shapes are called that the ends of the connector `id` are glued to, the begin's first. `None` when an end is free.
fn ends_of(doc: &Document, res: &Resolver<'_>, page: u32, id: u32) -> Option<(String, String)> {
    let (mut begin, mut end) = (None, None);
    for connect in res.page(page)?.connects.iter().take(MAX_CONNECTS).filter(|c| c.from_sheet == id && c.is_an_end()) {
        let at_end = connect.from_cell.as_deref().is_some_and(|cell| cell.starts_with("End"));
        *(if at_end { &mut end } else { &mut begin }) = Some(connect.to_sheet);
    }
    let name = |id: u32| shape_of(res, page, id).map(|(at, shape)| called(doc, res, page, &at, shape));
    Some((name(begin?)?, name(end?)?))
}

/// "Pump, Rectangle".
fn with_what(called: &str, what: &str) -> String {
    // i18n: A selected shape for a screen reader. {name}: its text or its name; {what}: what it is ("Rectangle", "group").
    filled(tl!("{name}, {what}"), &[("{name}", called), ("{what}", what)])
}

/// `form` with each of its marks (`{name}`) replaced by its words. The words go in as they are: what looks like a mark in the text of a shape is none.
fn filled(form: &str, words: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = form;
    while let Some((at, mark, with)) =
        words.iter().filter_map(|(mark, with)| rest.find(*mark).map(|at| (at, *mark, *with))).min_by_key(|(at, ..)| *at)
    {
        let Some((before, after)) = rest.split_at_checked(at).and_then(|(before, on)| Some((before, on.strip_prefix(mark)?))) else { break };
        out.push_str(before);
        out.push_str(with);
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/selection_words/tests.rs"]
mod tests;
