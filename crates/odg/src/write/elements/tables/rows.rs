//! The heights of the rows that go with the words: a row's height is said by its automatic style, which other rows may name, so a row is given a style of its own.

use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml_scan::{TagKind, scan_tags};

use super::tags::{self, Attr, attributes};
use crate::limits::Limits;
use crate::ns::TABLE;
use crate::read::values::units::length;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{Fam, RowTag, STYLE_URI, StyleDef};
use crate::write::splice::escape_value;
use crate::write::styling::styles::StyleBook;
use crate::write::{WriteError, WriteWork};

/// Where an automatic style of a row lies.
#[derive(Debug)]
struct RowStyle {
    name: String,
    open: (usize, usize),
    end: usize,
    /// The namespaces in force on its start tag.
    scope: u32,
    /// The start tag of its `table-row-properties`, found when the styles of the part are read.
    properties: Option<(usize, usize)>,
}

/// The automatic styles of the rows of a part.
#[derive(Debug, Default)]
pub(crate) struct RowStyles {
    styles: Vec<RowStyle>,
    /// Every name a style of the part has.
    pub(super) names: HashSet<String>,
    /// What each row style that a row can name says, by its name, and the name of a style that says each thing and does not let another program fit the height, the styles this save makes among them.
    /// The part's own are read once, at the first table written, and a common style when a row first names it.
    read: HashMap<String, Read>,
    said: HashMap<Signature, String>,
    indexed: bool,
    /// How many sets of what a style says beside its height have a number ([`Read::rest`]).
    sets: usize,
    /// The number the search for a free name goes on from.
    next: usize,
    /// The styles made for the rows and columns of tables, by family, the style that was named and the size it says.
    pub(super) made: HashMap<(&'static str, Option<String>, i64), String>,
    /// Where the automatic styles of the columns lie, by name.
    columns: HashMap<String, (usize, usize)>,
}

/// What a row style says, and its place among those of the part.
#[derive(Debug)]
struct Read {
    height: Option<i64>,
    /// The number of the set of what it says beside its height: styles that say the same have the same number.
    rest: usize,
    optimal: bool,
    /// `None` for a common style: the part's writer holds its name and not what it says, so a new style stands under it and it is a set of its own.
    at: Option<usize>,
}

/// Where a row style's start tag stands, where the element ends, and where the start tag of its properties stands.
type Spans = ((usize, usize), usize, Option<(usize, usize)>);

/// What a row's style says: its height in hundredths of a millimetre, and the number of the set of all else that it says ([`Read::rest`]), 0 for a row with no style.
type Signature = (i64, usize);

/// What a row style says beside its height: the other attributes of the style and of its properties, and all else that the element holds, before and after the start tag of the properties.
type Rest<'a> = (Vec<(String, String)>, &'a [u8], &'a [u8]);

impl RowStyles {
    pub(in crate::write) fn of(bytes: &[u8], defs: &[StyleDef]) -> RowStyles {
        let styles = of_family(bytes, defs, "table-row").map(|def| RowStyle {
            name: def.name.clone(),
            open: def.open,
            end: def.end,
            scope: def.scope,
            properties: None,
        });
        let columns = of_family(bytes, defs, "table-column").map(|def| (def.name.clone(), def.open));
        RowStyles {
            styles: styles.collect(),
            columns: columns.collect(),
            names: defs.iter().map(|def| def.name.clone()).collect(),
            read: HashMap::new(),
            said: HashMap::new(),
            indexed: false,
            sets: 0,
            next: 1,
            made: HashMap::new(),
        }
    }
}

impl Editor<'_, '_> {
    /// Gives each row whose height in the drawing is not the one its style says a style that says it. `heights` is empty when no height is written; else the height of each row in inches.
    pub(super) fn write_row_heights(&mut self, rows: &[RowTag], heights: &[f64]) -> Result<(), WriteError> {
        if heights.is_empty() {
            return Ok(());
        }
        self.index_row_styles()?;
        let places = tags::rows_of(self.bytes, rows);
        let mut new_styles = String::new();
        for (at, _, row) in places {
            let Some(wanted) = heights.get(at as usize).copied().and_then(hundredths) else { continue };
            self.work.charge_steps(1)?;
            let named = tags::attribute(self.bytes, row.open, "style-name");
            let style = named.as_ref().map(|attr| crate::package::unescape(attr.value.as_bytes()));
            if let Some(name) = style.as_deref() {
                self.read_common_row_style(name);
            }
            let had = style.as_deref().and_then(|name| self.row_styles.read.get(name));
            if had.is_some_and(|had| had.height == Some(wanted) && !had.optimal) {
                continue;
            }
            let (rest, old) = had.map_or((0, None), |had| (had.rest, had.at));
            let parent = style.as_deref().filter(|_| had.is_some_and(|had| had.at.is_none()));
            let says = (wanted, rest);
            let name = match self.row_styles.said.get(&says) {
                Some(name) => name.clone(),
                None => self.make_row_style((old, parent), says, &mut new_styles)?,
            };
            self.count_row_style(old, &name);
            self.name_track_style((row.open, None), named, &name)?;
        }
        if !new_styles.is_empty() {
            self.place_style(new_styles)?;
        }
        Ok(())
    }

    /// Writes into the start tag at `open`, whose `table:style-name` is `named`, that it names the style `name`. An element with no prefix takes a prefix that `scope`, what its tag sees of the declarations
    /// in force, binds to the namespace of tables; with none, or with no `scope`, the element declares one.
    pub(super) fn name_track_style(
        &mut self,
        (open, scope): ((usize, usize), Option<u32>),
        named: Option<Attr<'_>>,
        name: &str,
    ) -> Result<(), WriteError> {
        let value = escape_value(name, b'"');
        // The name is kept for each row or column that takes it, and the file decides its length.
        match named {
            Some(attr) => {
                self.take_room(value.len())?;
                self.splicer.replace(attr.span.value.0, attr.span.value.1, value);
            }
            None => {
                let element = self.name_at(open).into_owned();
                let end = open.0.saturating_add(1).saturating_add(element.len());
                let (prefix, declare) = self.attribute_prefix(&element, scope, (TABLE, "table"));
                let added = format!("{declare} {prefix}:style-name=\"{value}\"");
                self.take_room(added.len())?;
                self.splicer.insert(end, added);
            }
        }
        Ok(())
    }

    /// A column that named the style `had` names another: the book of the part counts it, as [`Editor::count_row_style`] does for a row.
    pub(super) fn drop_column_style(&mut self, had: Option<&str>) {
        let Some(book) = self.book.as_mut() else { return };
        let found = had.and_then(|name| book.def_at(name, *self.row_styles.columns.get(name)?));
        if let Some(i) = found {
            book.drop_reference(i);
        }
    }

    /// A row names `name`: a common style where the part has no automatic style of that name. A new style for the row stands under it, and keeps what it says.
    fn read_common_row_style(&mut self, name: &str) {
        if !self.row_styles.read.contains_key(name) && self.commons.contains(name) {
            self.row_styles.sets = self.row_styles.sets.saturating_add(1);
            let read = Read { height: None, rest: self.row_styles.sets, optimal: false, at: None };
            self.row_styles.read.insert(name.to_owned(), read);
        }
    }

    /// A row names the style `now` where it named the style at `had`: the book of the part counts it, so that a row style that nothing names after the save is taken out.
    fn count_row_style(&mut self, had: Option<usize>, now: &str) {
        let Some(book) = self.book.as_mut() else { return };
        let styles = &self.row_styles;
        let place = |at: usize, book: &StyleBook| styles.styles.get(at).and_then(|style| book.def_at(&style.name, style.open));
        if let Some(i) = had.and_then(|at| place(at, book)) {
            book.drop_reference(i);
        }
        if let Some(i) = styles.read.get(now).and_then(|read| read.at).and_then(|at| place(at, book)) {
            book.add_reference(i);
        }
    }

    /// Reads what each row style of the part says, once.
    pub(super) fn index_row_styles(&mut self) -> Result<(), WriteError> {
        if self.row_styles.indexed {
            return Ok(());
        }
        self.row_styles.indexed = true;
        // Each set is kept once and goes by its number from then on: a file can state one of any size, and each row whose height is written would take a copy of it.
        let mut sets: HashMap<Rest<'_>, usize> = HashMap::new();
        for (at, style) in self.row_styles.styles.iter_mut().enumerate() {
            self.work.charge_steps(1 + style.end.saturating_sub(style.open.0) / 64)?;
            style.properties = properties(self.bytes, style, self.work, self.limits)?;
            let (height, rest, optimal) = signature(self.bytes, style);
            let next = sets.len().saturating_add(1);
            let rest = *sets.entry(rest).or_insert(next);
            if let (Some(height), false) = (height, optimal) {
                self.row_styles.said.entry((height, rest)).or_insert_with(|| style.name.clone());
            }
            self.row_styles.read.entry(style.name.clone()).or_insert(Read { height, rest, optimal, at: Some(at) });
        }
        self.row_styles.sets = sets.len();
        Ok(())
    }

    /// A new style that says the height and whatever else the row's style said, its markup put on `out`: a copy of the style at `had`, one under the common style `parent`, or one with the height alone. → its name.
    fn make_row_style(&mut self, (had, parent): (Option<usize>, Option<&str>), wanted: Signature, out: &mut String) -> Result<String, WriteError> {
        let name = self.free_style_name("ro")?;
        let height = written(wanted.0);
        match had.and_then(|at| self.row_styles.styles.get(at)).map(|style| ((style.open, style.end, style.properties), style.scope)) {
            Some((spans, scope)) => out.push_str(&self.copy_of_style(spans, scope, &name, &height)?),
            None => {
                let scope = self.book.as_ref().and_then(|book| book.auto.as_ref()).map_or(0, |auto| auto.scope);
                let pfx = Pfx::of(&mut self.scopes, scope, self.work);
                let (s, declare) = (&pfx.style, &pfx.declare);
                // Under a common style, the height that is written is kept by every program, whatever that style says of fitting it.
                let (under, fixed) = parent.map_or_else(Default::default, |parent| {
                    let under = format!(" {s}:parent-style-name=\"{}\"", escape_value(parent, b'"'));
                    (under, format!(" {s}:use-optimal-row-height=\"false\""))
                });
                let made = format!(
                    "<{s}:style{declare} {s}:name=\"{name}\" {s}:family=\"table-row\"{under}><{s}:table-row-properties {s}:row-height=\"{height}\"{fixed}/></{s}:style>"
                );
                self.take_room(made.len())?;
                out.push_str(&made);
            }
        }
        self.row_styles.names.insert(name.clone());
        self.row_styles.said.insert(wanted, name.clone());
        Ok(name)
    }

    /// A name that starts with `prefix`, that no style of the part has, and that no style written since has taken.
    pub(super) fn free_style_name(&mut self, prefix: &str) -> Result<String, WriteError> {
        loop {
            self.work.charge_steps(1)?;
            let name = format!("{prefix}{}", self.row_styles.next);
            self.row_styles.next = self.row_styles.next.saturating_add(1);
            let taken = self.book.as_ref().is_some_and(|book| book.names.is_made(&name) || book.is_missing(&name));
            if !taken && !self.row_styles.names.contains(&name) {
                return Ok(name);
            }
        }
    }

    /// The bytes of the style at `open..end` with the name `name` and the height `height`, not fitted by another program: counted before they are made, since the file decides both the length of the
    /// style and how many heights take a copy of it.
    fn copy_of_style(&mut self, (open, end, tag): Spans, scope: u32, name: &str, height: &str) -> Result<String, WriteError> {
        let changes = self.changes_to_style((open, end, tag), scope, name, height);
        let size = changes.iter().fold(end.saturating_sub(open.0), |size, (_, _, text)| size.saturating_add(text.len()));
        self.take_room(size)?;
        let mut out = String::new();
        let mut done = open.0;
        for (from, to, text) in changes {
            out.push_str(&String::from_utf8_lossy(self.bytes.get(done..from).unwrap_or_default()));
            out.push_str(&text);
            done = to;
        }
        out.push_str(&String::from_utf8_lossy(self.bytes.get(done..end).unwrap_or_default()));
        Ok(out)
    }

    /// What a copy of the style at `open..end` puts in place of what, in the order of the bytes.
    fn changes_to_style(&mut self, (open, end, tag): Spans, scope: u32, name: &str, height: &str) -> Vec<(usize, usize, String)> {
        let mut changes: Vec<(usize, usize, String)> = Vec::new();
        for attr in attributes(self.bytes, open) {
            if attr.name.ends_with(":name") {
                changes.push((attr.span.value.0, attr.span.value.1, name.to_owned()));
            }
        }
        if let Some(tag) = tag {
            let mut said = false;
            for attr in &attributes(self.bytes, tag) {
                match attr.name.rsplit(':').next() {
                    Some("row-height") => {
                        said = true;
                        changes.push((attr.span.value.0, attr.span.value.1, height.to_owned()));
                    }
                    Some("use-optimal-row-height") if attr.value == "true" => {
                        changes.push((attr.span.value.0, attr.span.value.1, "false".to_owned()));
                    }
                    _ => {}
                }
            }
            if !said {
                let element = self.name_at(tag).into_owned();
                let (prefix, declare) = self.attribute_prefix(&element, Some(scope), (STYLE_URI, "style"));
                let at = tag.0.saturating_add(1).saturating_add(element.len());
                changes.push((at, at, format!("{declare} {prefix}:row-height=\"{height}\"")));
            }
        } else {
            // A style with no properties is given them, inside the element or in the place of its empty end.
            let element = self.name_at(open).into_owned();
            let (prefix, declare) = self.attribute_prefix(&element, Some(scope), (STYLE_URI, "style"));
            let properties = format!("<{prefix}:table-row-properties{declare} {prefix}:row-height=\"{height}\"/>");
            if end == open.1 {
                changes.push((open.1.saturating_sub(2), open.1, format!(">{properties}</{element}>")));
            } else {
                changes.push((open.1, open.1, properties));
            }
        }
        changes.sort_by_key(|(from, _, _)| *from);
        changes
    }

    /// The prefix that an attribute of the namespace `uri` is written under on an element written `name`, and the declaration it then needs: the element's own prefix, or, as no attribute takes the
    /// default namespace, one that `scope` binds to `uri`, or one of its own, starting with `base`, which the element declares.
    pub(super) fn attribute_prefix(&mut self, name: &str, scope: Option<u32>, (uri, base): (&str, &str)) -> (String, String) {
        if let Some((prefix, _)) = name.split_once(':') {
            return (prefix.to_owned(), String::new());
        }
        if let Some(prefix) = scope.and_then(|scope| self.scopes.prefix_for(scope, uri, self.work)) {
            return (prefix, String::new());
        }
        let prefix = self.scopes.fresh_prefix(base, self.work);
        let declare = format!(" xmlns:{prefix}=\"{uri}\"");
        (prefix, declare)
    }
}

/// The start tag of the `table-row-properties` of the style; `None` for a style with none. The element is what is found: a comment, a CDATA section, a processing instruction or an attribute's value
/// that holds its name is passed over.
fn properties(bytes: &[u8], style: &RowStyle, work: &mut WriteWork, limits: &Limits) -> Result<Option<(usize, usize)>, WriteError> {
    let unreadable = || WriteError::Mismatch("a row style the writer cannot read");
    let (from, end) = (style.open.0, style.end);
    let element = bytes.get(from..end).ok_or_else(unreadable)?;
    work.charge_scan(element.len(), limits)?;
    let mut found = None;
    let mut container = Work::default();
    let scanned = scan_tags::<()>(element, &limits.container.xml, &mut container, |tag| {
        if found.is_none() && tag.depth == 1 && tag.kind != TagKind::Close && tag.name.rsplit(':').next() == Some("table-row-properties") {
            found = Some((from.saturating_add(tag.start), from.saturating_add(tag.end)));
        }
        Ok(())
    });
    work.order_steps = work.order_steps.saturating_add(container.xml_events);
    scanned.map_err(|_| unreadable())?;
    Ok(found)
}

/// The automatic styles of `defs` whose `style:family` is `family`.
fn of_family<'a>(bytes: &'a [u8], defs: &'a [StyleDef], family: &'a str) -> impl Iterator<Item = &'a StyleDef> {
    defs.iter().filter(move |def| def.family == Fam::Other && tags::attribute(bytes, def.open, "family").is_some_and(|attr| attr.value == family))
}

/// Inches as hundredths of a millimetre.
#[expect(clippy::cast_possible_truncation, reason = "a value from 0 to a thousand million is within an i64")]
pub(super) fn hundredths(inches: f64) -> Option<i64> {
    let value = (inches * 2540.0).round();
    (value.is_finite() && (0.0..1.0e9).contains(&value)).then_some(value as i64)
}

/// What a length of hundredths of a millimetre is written as.
pub(super) fn written(height: i64) -> String {
    format!("{}.{:03}cm", height / 1000, height % 1000)
}

/// The height that the style says, all else that it says, and whether another program fits the height.
fn signature<'a>(bytes: &'a [u8], style: &RowStyle) -> (Option<i64>, Rest<'a>, bool) {
    let mut height = None;
    let mut optimal = false;
    let mut rest: Vec<(String, String)> = Vec::new();
    let own = attributes(bytes, style.open).into_iter().filter(|attr| !attr.name.ends_with(":name"));
    let tag = style.properties.unwrap_or((style.open.1, style.open.1));
    let said = style.properties.map(|tag| attributes(bytes, tag)).unwrap_or_default();
    for attr in own.chain(said) {
        match attr.name.rsplit(':').next() {
            Some("row-height") => height = length(attr.value).and_then(|l| hundredths(l.inches)),
            Some("use-optimal-row-height") => optimal = attr.value == "true",
            _ => rest.push((attr.name.to_owned(), attr.value.to_owned())),
        }
    }
    rest.sort();
    let before = bytes.get(style.open.1..tag.0).unwrap_or_default();
    let after = bytes.get(tag.1..style.end).unwrap_or_default();
    (height, (rest, before, after), optimal)
}
