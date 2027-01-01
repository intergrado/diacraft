//! The tab stops and the default distance that a paragraph's style says: the stops of the `Tabs` row that the paragraph uses, each place counted from the paragraph's
//! indent, as ODF counts it where nothing says otherwise (`text:relative-tab-stop-position`, ODF 1.4 Part 3).

use std::collections::HashMap;

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};
use diacraft_doc::{CellAddr, Lookup, Resolver, RowKey, Sheet, SheetRef, Value};

use crate::read::values::label_widths::DEFAULT_TAB;
use crate::read::values::units::LenUnit;
use crate::write::markup::lengths::length_text;

/// The most stops of a row (the number of a stop is at most 59).
const MOST_STOPS: u32 = 60;

/// The id of the group of the default distance, which a row that changes writes again or takes out as any group.
pub(crate) const DISTANCE: &str = "TabDistance";

/// A stop as a style says it: its place from the paragraph's indent in inches, and its `Alignment`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stop {
    pub place: f64,
    pub alignment: u8,
}

/// What the style of one paragraph says of its tabs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Said {
    pub(super) stops: Vec<Stop>,
    pub(super) distance: Option<f64>,
}

/// The tabs of the words of one shape: its sheet, and the resolver for what the style of its text gives.
pub(crate) struct Tabs<'s, 'r, 'd> {
    sheet: &'s Sheet,
    styles: Option<(&'r Resolver<'d>, u32)>,
    /// The stops of each `Tabs` row read, their places from the edge of the text.
    rows: HashMap<u32, Vec<Stop>>,
    /// The distance between the default stops that a cell holds.
    distance: Option<f64>,
    /// Whether a style of the drawing holds stops, and so whether the rows of the words are asked of their style.
    rows_of_styles: bool,
    /// Whether any sheet the words take from can hold a stop.
    any_stops: bool,
}

impl<'s, 'r, 'd> Tabs<'s, 'r, 'd> {
    /// The tabs of the words that `sheet` formats. With no `resolver` the sheet alone is read; `rows_of_styles` says whether a style of the drawing holds stops at all, so that no style is asked for the
    /// cells of a row where none does.
    pub(crate) fn of(sheet: &'s Sheet, resolver: Option<&'r Resolver<'d>>, rows_of_styles: bool) -> Tabs<'s, 'r, 'd> {
        let styles = resolver.zip(sheet.links.text.filter(|style| *style != 0));
        let rows_of_styles = rows_of_styles && styles.is_some();
        let any_stops = rows_of_styles || sheet.sections.iter().any(|section| section.name.as_str() == "Tabs");
        let mut tabs = Tabs { sheet, styles, rows: HashMap::new(), distance: None, rows_of_styles, any_stops };
        tabs.distance = tabs.number(&CellAddr::direct("DefaultTabStop")).filter(|distance| *distance > 0.0);
        tabs
    }

    /// The number of the cell at `addr`: the sheet's own, else what the style of the text gives.
    fn number(&self, addr: &CellAddr) -> Option<f64> {
        let number = |value: Option<&Value>| value.and_then(Value::number).filter(|number| number.is_finite());
        match self.sheet.lookup(addr) {
            Lookup::Found(cell) => number(cell.value.as_ref()),
            Lookup::Deleted => None,
            Lookup::Missing => {
                let (resolver, style) = self.styles?;
                let found = resolver.resolve(&SheetRef::Style(style), addr)?;
                number(found.value.cell?.value.as_ref())
            }
        }
    }

    /// The stops of the `Tabs` row `ix`, in the order of their places.
    fn row(&mut self, ix: u32, steps: &mut u64) -> &[Stop] {
        if !self.rows.contains_key(&ix) {
            let mut stops = Vec::new();
            *steps = steps.saturating_add(u64::from(MOST_STOPS));
            for j in 0..MOST_STOPS {
                let cell = |name: &str| {
                    let addr = CellAddr::in_row("Tabs", None, RowKey::Ix(ix), &format!("{name}{j}"));
                    match self.rows_of_styles || matches!(self.sheet.lookup(&addr), Lookup::Found(_)) {
                        true => self.number(&addr),
                        false => None,
                    }
                };
                let Some(place) = cell("Position") else { continue };
                let alignment = match cell("Alignment").unwrap_or(0.0) {
                    a if a < 0.5 => 0,
                    a if a < 1.5 => 1,
                    a if a < 2.5 => 2,
                    _ => 3,
                };
                stops.push(Stop { place, alignment });
            }
            stops.sort_by(|a, b| a.place.total_cmp(&b.place));
            self.rows.insert(ix, stops);
        }
        self.rows.get(&ix).map_or(&[], Vec::as_slice)
    }

    /// Whether any paragraph of these words can say anything of its tabs.
    pub(crate) fn can_say(&self) -> bool {
        self.any_stops || self.distance.is_some()
    }

    /// What a paragraph on the `Paragraph` row `pp` and the `Tabs` row `tp` says, `has_tab` when it holds a tab character. `None` for one that says nothing. The default distance is said where a
    /// cell holds one that is not DiaCraft's own, and beside the tabs of a paragraph.
    pub(crate) fn said(&mut self, (pp, tp): (u32, u32), has_tab: bool, steps: &mut u64) -> Option<Said> {
        let distance = self.distance.filter(|distance| has_tab || (distance - DEFAULT_TAB).abs() > 1e-6);
        let mut stops = Vec::new();
        if self.any_stops {
            let indent = self.number(&CellAddr::in_row("Paragraph", None, RowKey::Ix(pp), "IndLeft")).unwrap_or(0.0);
            stops = self.row(tp, steps).iter().map(|stop| Stop { place: stop.place - indent, ..*stop }).collect();
        }
        (distance.is_some() || !stops.is_empty()).then_some(Said { stops, distance })
    }
}

/// The `style:tab-stops` element of `stops` under the prefix `style`, each place in `unit`; nothing for no stop. A place past what a file holds is left out.
pub(crate) fn element(stops: &[Stop], style: &str, unit: LenUnit) -> String {
    let each: String = stops
        .iter()
        .filter_map(|stop| {
            let place = length_text(stop.place, unit)?;
            let kind = match stop.alignment {
                0 => String::new(),
                1 => format!(" {style}:type=\"center\""),
                2 => format!(" {style}:type=\"right\""),
                _ => format!(" {style}:type=\"char\" {style}:char=\".\""),
            };
            Some(format!("<{style}:tab-stop {style}:position=\"{place}\"{kind}/>"))
        })
        .collect();
    if each.is_empty() { each } else { format!("<{style}:tab-stops>{each}</{style}:tab-stops>") }
}

/// `style`, the text of a style or of its paragraph properties or nothing, with `stops` (a `style:tab-stops`, or nothing) as what the element `name` holds of tab stops: what it held of them
/// goes, and an element that is not there is made, before the text properties. `None` for a text that is not the markup of an element.
pub(crate) fn placed(style: &str, name: &str, stops: &str) -> Option<String> {
    let opens = |at: &usize| {
        style.get(at + name.len() + 1..).and_then(|rest| rest.chars().next()).is_some_and(|c| c.is_whitespace() || matches!(c, '/' | '>'))
    };
    let Some(at) = style.match_indices(&format!("<{name}")).map(|(at, _)| at).find(opens) else { return made(style, name, stops) };
    let end = tag_end(style, at)?;
    if style.get(..end)?.ends_with('/') {
        return Some(match stops.is_empty() {
            true => style.to_owned(),
            false => format!("{}>{stops}</{name}>{}", style.get(..end - 1)?, style.get(end + 1..)?),
        });
    }
    let close = end + 1 + style.get(end + 1..)?.find(&format!("</{name}>"))?;
    let body = without_stops(style.get(end + 1..close)?)?;
    Some(format!("{}{stops}{body}{}", style.get(..=end)?, style.get(close..)?))
}

/// [`placed`] in a `style` that has no element `name`.
fn made(style: &str, name: &str, stops: &str) -> Option<String> {
    if stops.is_empty() {
        return Some(style.to_owned());
    }
    let element = format!("<{name}>{stops}</{name}>");
    if style.is_empty() {
        return Some(element);
    }
    if let Some(head) = style.strip_suffix("/>") {
        let root = head.get(head.find('<')? + 1..)?.split_whitespace().next()?;
        return Some(format!("{head}>{element}</{root}>"));
    }
    let prefix = name.split_once(':')?.0;
    let at = style.find(&format!("<{prefix}:text-properties")).or_else(|| style.rfind("</"))?;
    Some(format!("{}{element}{}", style.get(..at)?, style.get(at..)?))
}

/// Whether `style` holds tab stops that say more than this writer says of one: an attribute or an element beside the places, the types and the full stop of a decimal stop, such as a leader or
/// what another program put there. Such stops are a file's own and are not written over.
pub(crate) fn says_more(style: &str) -> bool {
    let Some(found) = style.find(":tab-stops") else { return false };
    let Some(mut at) = style.get(..found).and_then(|before| before.rfind('<')) else { return false };
    while let Some(end) = tag_end(style, at) {
        let tag = style.get(at + 1..end).unwrap_or_default();
        let name = tag.split(|c: char| c.is_whitespace() || c == '/').find(|part| !part.is_empty()).unwrap_or_default();
        let local = name.rsplit(':').next().unwrap_or_default();
        let closes = tag.starts_with('/');
        if !matches!(local, "tab-stops" | "tab-stop") || !closes && more_attributes(style, (at, end + 1), local == "tab-stop") {
            return true;
        }
        if local == "tab-stops" && (closes || tag.ends_with('/')) {
            break;
        }
        let Some(next) = style.get(end + 1..).and_then(|rest| rest.find('<')) else { break };
        if style.get(end + 1..end + 1 + next).is_some_and(|between| !between.trim().is_empty()) {
            return true;
        }
        at = end + 1 + next;
    }
    false
}

/// Whether the start tag at `at..end` of `style`, of a stop (`stop`) or of the stops, has an attribute that this writer does not write on it.
fn more_attributes(style: &str, (at, end): (usize, usize), stop: bool) -> bool {
    let mut spans: Vec<AttrSpan> = Vec::new();
    if tag_attributes(style.as_bytes(), at, end, &mut spans).is_none() {
        return true;
    }
    let said = |span: (usize, usize)| style.get(span.0..span.1).unwrap_or_default();
    spans.iter().any(|attribute| {
        let name = said(attribute.name);
        match name.rsplit(':').next().unwrap_or_default() {
            "position" | "type" => !stop,
            "char" => !stop || said(attribute.value) != ".",
            _ => name != "xmlns" && !name.starts_with("xmlns:"),
        }
    })
}

/// The place of the `>` that ends the tag that starts at `at`, outside its quoted values.
fn tag_end(text: &str, at: usize) -> Option<usize> {
    let mut quote = None;
    for (place, c) in text.get(at..)?.char_indices() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => {}
            None if matches!(c, '"' | '\'') => quote = Some(c),
            None if c == '>' => return Some(at + place),
            None => {}
        }
    }
    None
}

/// What the paragraph properties hold beside their `tab-stops`.
fn without_stops(body: &str) -> Option<String> {
    let Some(found) = body.find(":tab-stops") else { return Some(body.to_owned()) };
    let start = body.get(..found)?.rfind('<')?;
    let name = body.get(start + 1..found + ":tab-stops".len())?;
    let mut end = tag_end(body, start)? + 1;
    if !body.get(..end)?.ends_with("/>") {
        let close = format!("</{name}>");
        end += body.get(end..)?.find(&close)? + close.len();
    }
    Some(format!("{}{}", body.get(..start)?, body.get(end..)?))
}
