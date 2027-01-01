//! The styles of a read, each distinct text of each [`CellKind`] parsed once.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_sort::SharedSort as _;

use super::{CellKind, FillMarks, Ignored, Key, Resolver, Span, Style, Val, defaults, grammar, named, warn};
use crate::error::{DrawioError, shown};
use crate::report::{Reading, Unit};

/// How many ignored key names the report names (S-R6).
pub const TOP_IGNORED: usize = 20;

/// The longest an ignored key's name is in a case of the report, in characters, escaped and cut.
const CASE_NAME_CHARS: usize = 120;

/// One distinct style text of one kind: its style, the unknown keys it names and how many cells use it.
#[derive(Debug)]
struct Entry {
    pub(super) style: Arc<Style>,
    /// The ignored key names of the text, each with how many times the text names it, by name; the names past [`MAX_IGNORED_NAMES`](crate::style::MAX_IGNORED_NAMES) are in `other_ignored`.
    ignored: Box<[(Box<str>, u32)]>,
    other_ignored: u32,
    /// How many times the cache gave this style out.
    uses: u64,
    kept: Kept,
}

/// The ignored keys of one style text that the shapes with it keep for a save ([`StyleCache::keep`]).
#[derive(Clone, Copy, Debug, Default)]
struct Kept {
    /// The shapes that keep them.
    shapes: u64,
    /// A bit for each of the entry's `ignored` names, in their order.
    names: u64,
    /// How many of the keys past [`MAX_IGNORED_NAMES`](crate::style::MAX_IGNORED_NAMES) they keep.
    others: u32,
}

/// The styles of a read, each distinct text of each [`CellKind`] parsed once. Keep one for the whole read, and call [`StyleCache::finish`] when the last cell has been resolved.
#[derive(Debug, Default)]
pub struct StyleCache {
    maps: [HashMap<Arc<str>, usize>; 2],
    entries: Vec<Entry>,
    /// The keys a bad value has been noted for.
    noted_bad: Vec<Key>,
}

/// What reading one style text gave.
struct Parsed {
    vals: Vec<(Key, Val)>,
    /// The keys that had a bad value, each once.
    bad: Vec<Key>,
    ignored: Box<[(Box<str>, u32)]>,
    other_ignored: u32,
}

impl StyleCache {
    /// An empty cache.
    pub fn new() -> StyleCache {
        StyleCache::default()
    }

    /// How many distinct styles the cache has parsed.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the cache has parsed none.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The style of a cell of `kind` whose `style` attribute is `text` (`None` and an empty text are the kind's defaults alone, S-R2).
    ///
    /// A text the cache has parsed is found by hashing it (its bytes are charged as [`Unit::StyleBytes`]) and costs nothing more; a new one is walked once (its bytes again, and each
    /// piece and each key of a named style as [`Unit::StylePieces`]). A charge past the read's budget is refused as `drawio_too_complex` and nothing is kept.
    pub fn resolve(&mut self, text: Option<&str>, kind: CellKind, reading: &mut Reading<'_>) -> Result<Arc<Style>, DrawioError> {
        let text = text.unwrap_or("");
        let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
        reading.charge(Unit::StyleBytes, bytes)?;
        if let Some(&i) = self.maps.get(kind.slot()).and_then(|map| map.get(text))
            && let Some(entry) = self.entries.get_mut(i)
        {
            entry.uses = entry.uses.saturating_add(1);
            return Ok(entry.style.clone());
        }
        if u32::try_from(text.len()).is_err() {
            return Err(DrawioError::too_large("A style is longer than 4 GiB."));
        }
        reading.charge(Unit::StyleBytes, bytes)?;
        let source: Arc<str> = Arc::from(text);
        let parsed = parse_style(&source, kind, reading)?;
        for key in &parsed.bad {
            if !self.noted_bad.contains(key) {
                self.noted_bad.push(*key);
                let known = reading.report.warnings.get(warn::STYLE_BAD_VALUE).is_some_and(|noted| noted.cases.iter().any(|case| case == key.name()));
                if !known {
                    reading.note(warn::STYLE_BAD_VALUE, key.name());
                }
            }
        }
        let style = Arc::new(Style { source: source.clone(), vals: parsed.vals.into_boxed_slice() });
        let entry = Entry { style: style.clone(), ignored: parsed.ignored, other_ignored: parsed.other_ignored, uses: 1, kept: Kept::default() };
        if let Some(map) = self.maps.get_mut(kind.slot()) {
            map.insert(source, self.entries.len());
            self.entries.push(entry);
        }
        Ok(style)
    }

    /// Takes the keys `names` of one shape of the style `style` out of the count of the keys that are not read: the shape keeps them for a save (M-KEEP). They are the same for every shape
    /// of the style.
    pub(crate) fn keep<'n>(&mut self, style: &Style, names: impl Iterator<Item = &'n str>) {
        let Some(at) = self.maps.get(CellKind::Shape.slot()).and_then(|map| map.get(&*style.source)) else { return };
        let Some(entry) = self.entries.get_mut(*at) else { return };
        if entry.kept.shapes == 0 {
            for name in names {
                match entry.ignored.binary_search_by(|(held, _)| (**held).cmp(name)) {
                    Ok(place) => entry.kept.names |= bit_of(place),
                    // A key that is no ignored one here was never counted.
                    Err(_) if Key::from_name(name).is_none_or(|key| key.shapes().is_some()) => {
                        entry.kept.others = entry.kept.others.saturating_add(1)
                    }
                    Err(_) => {}
                }
            }
        }
        entry.kept.shapes = entry.kept.shapes.saturating_add(1);
    }

    /// Notes the keys the importer does not read: `drawio_style_keys_ignored` with the number of times they were named (once for each cell that has them, but for a shape that
    /// keeps them) and the [`TOP_IGNORED`] most frequent as its cases, each "name count" (S-R6). Call it once, after the last cell.
    pub fn finish(self, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
        // The names each style kept are visited once, which is charged before they are.
        let visited: u64 = self.entries.iter().map(|entry| entry.ignored.len() as u64).sum();
        reading.charge(Unit::StylePieces, visited)?;
        let mut totals: BTreeMap<&str, u64> = BTreeMap::new();
        let mut count = 0u64;
        for entry in &self.entries {
            let kept = entry.kept;
            for (place, (name, n)) in entry.ignored.iter().enumerate() {
                let cells = if kept.names & bit_of(place) == 0 { entry.uses } else { entry.uses.saturating_sub(kept.shapes) };
                let uses = u64::from(*n).saturating_mul(cells);
                if uses == 0 {
                    continue;
                }
                let total = totals.entry(name).or_insert(0);
                *total = total.saturating_add(uses);
                count = count.saturating_add(uses);
            }
            let others = u64::from(entry.other_ignored).saturating_mul(entry.uses);
            count = count.saturating_add(others.saturating_sub(u64::from(kept.others).saturating_mul(kept.shapes)));
        }
        if count == 0 {
            return Ok(());
        }
        let mut ranked: Vec<(&str, u64)> = totals.into_iter().collect();
        ranked.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        let room = TOP_IGNORED.min(reading.limits.max_cases);
        let max_cases = reading.limits.max_cases;
        let noted = reading.report.warnings.entry(warn::STYLE_KEYS_IGNORED).or_default();
        noted.count = noted.count.saturating_add(count);
        for (name, n) in ranked.into_iter().take(room) {
            if noted.cases.len() < max_cases {
                noted.cases.push(format!("{} {n}", shown(name, CASE_NAME_CHARS)));
            }
        }
        Ok(())
    }
}

/// Reads the style text `source` of a cell of `kind`: the defaults of the kind unless it starts with `;`, then its pieces in order (S-R1, S-R2). Each piece is charged to the read
/// before it is applied, and a named style's keys before they are.
fn parse_style(source: &str, kind: CellKind, reading: &mut Reading<'_>) -> Result<Parsed, DrawioError> {
    let mut resolver = Resolver { vals: Vec::new(), bad: Vec::new(), seen_bad: [false; Key::COUNT], max_number: reading.limits.max_coord_px };
    let mut ignored = Ignored::default();
    if !source.starts_with(';') {
        let defaults = defaults::pairs(kind);
        reading.charge(Unit::StylePieces, defaults.len() as u64)?;
        for (key, value) in defaults {
            resolver.set_static(key, value);
        }
    }
    // Whether a key was met that only some shapes read, or one of a fill of marks: which shape this is, and whether it draws marks, is known at the end.
    let (mut of_some_shapes, mut of_fill_marks) = (false, false);
    for piece in grammar::pieces(source) {
        reading.charge(Unit::StylePieces, 1)?;
        if piece.text.is_empty() {
            continue;
        }
        match piece.pair() {
            Some((name, value)) => match Key::from_name(name) {
                Some(key) if key.shapes().is_some() => of_some_shapes = true,
                Some(key) => {
                    of_fill_marks |= key.of_fill_marks();
                    resolver.set(key, value, place_of(&piece, value));
                }
                None => ignored.add(name),
            },
            None => {
                if let Some(style) = named::find(piece.text) {
                    reading.charge(Unit::StylePieces, style.len() as u64)?;
                    resolver.apply_named(style);
                }
            }
        }
    }
    if of_fill_marks {
        note_tuning_keys(source, &resolver, &mut ignored, reading)?;
    }
    if of_some_shapes {
        let shape = text_of(source, &resolver, Key::Shape);
        for piece in grammar::pieces(source) {
            reading.charge(Unit::StylePieces, 1)?;
            let Some((name, value)) = piece.pair() else { continue };
            let Some(key) = Key::from_name(name).filter(|key| key.shapes().is_some()) else { continue };
            if shape.is_some_and(|shape| key.read_by(shape)) {
                resolver.set(key, value, place_of(&piece, value));
            } else {
                ignored.add(name);
            }
        }
    }
    let other_ignored = ignored.other;
    Ok(Parsed { vals: resolver.vals, bad: resolver.bad, ignored: ignored.into_sorted(), other_ignored })
}

/// The text that the style sets for `key`, a key that holds text.
fn text_of<'a>(source: &'a str, resolver: &Resolver, key: Key) -> Option<&'a str> {
    let (_, val) = resolver.vals.iter().find(|(held, _)| *held == key)?;
    match val {
        Val::Text(span) => source.get(span.start as usize..span.end as usize),
        Val::Static(text) => Some(*text),
        _ => None,
    }
}

/// Names the keys of a fill of marks that draw nothing (S-R6, S-R38): all four with `sketch=1`, whose look they tune, and the three beside `fillStyle` without one that draws marks.
fn note_tuning_keys<'a>(source: &'a str, resolver: &Resolver, ignored: &mut Ignored<'a>, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    let sketched = resolver.vals.iter().any(|(key, val)| *key == Key::Sketch && matches!(val, Val::Flag(true)));
    let hatched = FillMarks::new(text_of(source, resolver, Key::FillStyle), None, None, None).is_some();
    for piece in grammar::pieces(source) {
        reading.charge(Unit::StylePieces, 1)?;
        let Some((name, _)) = piece.pair() else { continue };
        let Some(key) = Key::from_name(name).filter(|key| key.of_fill_marks()) else { continue };
        if sketched || (key != Key::FillStyle && !hatched) {
            ignored.add(name);
        }
    }
    Ok(())
}

/// The bit of [`Kept::names`] for the ignored name at `place`: none past the last, of which there are at most as many as bits.
fn bit_of(place: usize) -> u64 {
    u32::try_from(place).ok().and_then(|place| 1u64.checked_shl(place)).unwrap_or(0)
}

/// The value of the pair `piece` as a place in the style's text: the rest of the piece after the first `=`, and not a copy.
fn place_of(piece: &grammar::Piece<'_>, value: &str) -> Val {
    let end = piece.offset.saturating_add(piece.text.len());
    Val::Text(Span { start: as_u32(end.saturating_sub(value.len())), end: as_u32(end) })
}

/// A place in a text as a `u32`: a text that has one longer than that is refused before it is read, so that this never saturates.
fn as_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
