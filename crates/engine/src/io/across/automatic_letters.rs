//! Letters of the automatic colour in a file that cannot say it: their `Color` holds black with a mark beside it, and what is drawn, black or white by the ground, is worked out by
//! the renderer. The copy a writer is given holds the colour that is drawn.
//!
//! * [`for_vsdx`]: a VSDX file has no such colour. No cell keeps its mark, and a run that is drawn white gets `Color` `#FFFFFF` in the shape's own `Character` row (item 5).
//! * [`for_odg`]: an OpenDocument file has it, but a share of transparency belongs to a colour there. A run that a person made see-through gets the colour that is drawn (item 3).

use std::collections::{BTreeSet, HashMap};

use diacraft_color::Rgba;
use diacraft_doc::{
    AUTOMATIC_COLOUR, Cell, CellAddr, CellEdit, CellWrite, Document, MAX_SHAPE_DEPTH, Owner, Page, Resolver, Row, RowKey, SectionKey, Shape,
    ShapeList, ShapeRef, Sheet, SheetRef, TextPart, Value, WriteOrigin,
};
use diacraft_render::with_face_reader;

use super::hold::{put_on_master, put_on_page, rewrite_places};
use super::{MAX_STEPS, TOO_BIG, text_rows};
use crate::draw::stored_parts;

/// How a VSDX file says the white of letters.
const WHITE: &str = "#FFFFFF";

/// How a VSDX file says black letters on an instance whose master has white ones.
const BLACK: &str = "#000000";

/// Cells to be written, each with its sheet.
type Writes = Vec<(SheetRef, CellWrite)>;

/// The drawing as a VSDX file says it, and how many cells that changed; `None` when no letters of the drawing are automatic (and then the count is 0).
pub(crate) fn for_vsdx(doc: &Document, steps: &mut u64) -> Result<(u64, Option<Document>), &'static str> {
    let ended = marks_ended(doc, steps)?;
    if ended.is_empty() {
        return Ok((0, None));
    }
    let mut count = ended.len();
    let mut out = put(doc, ended)?;
    // The masters first: an instance shows the letters of its master where it holds no colour of its own.
    for owners in [masters_of(doc), pages_of(doc)] {
        let drawn = letters_drawn(doc, &out, &owners, steps)?;
        if !drawn.is_empty() {
            count = count.saturating_add(drawn.len());
            out = put(&out, drawn)?;
        }
    }
    Ok((u64::try_from(count).unwrap_or(u64::MAX), Some(with_styles_on_their_rows(doc, out, steps)?)))
}

/// `now`, which is `was` with the colours written, with the styles that the texts of an `.odg` hold standing on the rows as they are in it ([`text_rows::recoloured`]).
fn with_styles_on_their_rows(was: &Document, now: Document, steps: &mut u64) -> Result<Document, &'static str> {
    let mut out: Option<Document> = None;
    let mut looked = Ok(0u64);
    let mut rewrite = |owner: Owner, shapes: &ShapeList, steps: &mut u64| {
        let mut change = |shape: &Shape, place: &[u32]| {
            let mut spent = looked.ok()?;
            let old = was.shape(&ShapeRef { owner, path: place.to_vec() })?;
            let own = text_rows::recoloured(old, shape, &mut spent);
            looked = own.as_ref().map(|_| spent).map_err(|why| *why);
            own.ok().flatten()
        };
        let made = rewrite_places(shapes, &mut change, steps, &mut Vec::new())?;
        looked.map(|_| made)
    };
    for (at, page) in now.pages.iter().enumerate() {
        if let Some(shapes) = rewrite(Owner::Page(page.id), &page.shapes, steps)? {
            put_on_page(&now, &mut out, at, shapes);
        }
    }
    for (at, master) in now.masters.iter().enumerate() {
        if let Some(shapes) = rewrite(Owner::Master(master.id), &master.shapes, steps)? {
            put_on_master(&now, &mut out, at, shapes);
        }
    }
    Ok(out.unwrap_or(now))
}

/// The drawing with the colour that is drawn on each run of automatic letters that is see-through by a cell of its own, or `None` when there is none. `held` gives the page of an `ID` as the file that
/// is saved into has it: a run whose two cells are those of the file is left as the file says it.
pub(crate) fn for_odg<'f>(doc: &Document, held: impl Fn(u32) -> Option<&'f Page>, steps: &mut u64) -> Result<Option<Document>, &'static str> {
    let mut writes = Writes::new();
    for page in doc.pages.iter() {
        let seen = see_through(doc, page, steps)?;
        if seen.is_empty() {
            continue;
        }
        let of_file: HashMap<u32, &Shape> =
            held(page.id).into_iter().flat_map(|page| page.shapes.walk()).map(|(shape, _)| (shape.id, &**shape)).collect();
        with_face_reader(doc, |names| {
            for (at, shape, ix) in seen {
                let is_of_file = of_file.get(&shape.id).and_then(|shape| character_row(&shape.sheet, ix)).is_some_and(|row| {
                    let here = character_row(&shape.sheet, ix);
                    ["Color", "ColorTrans"].iter().all(|name| here.and_then(|here| here.cells.get(*name)) == row.cells.get(*name))
                });
                if let Some(colour) = names.words_colour(&at, ix).filter(|_| !is_of_file) {
                    writes.push(colour_write(SheetRef::Shape(at), ix, Cell::text_constant(&format!("#{}", colour.hex()))));
                }
            }
        });
    }
    if writes.is_empty() { Ok(None) } else { put(doc, writes).map(Some) }
}

/// The runs of the shapes of `page` whose letters are automatic, with a `ColorTrans` above 0 in their own row: the shape and the row.
fn see_through<'d>(doc: &'d Document, page: &'d Page, steps: &mut u64) -> Result<Vec<(ShapeRef, &'d Shape, u32)>, &'static str> {
    let res = Resolver::new(doc);
    let mut found = Vec::new();
    each_shape(Owner::Page(page.id), &page.shapes, steps, &mut |at, shape| {
        for row in character_rows(&shape.sheet) {
            let share = row.cells.get("ColorTrans").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
            if let Some(ix) = row.ix
                && share.is_some_and(|share| share > 0.0)
                && is_automatic(&res, &SheetRef::Shape(at.clone()), ix)
            {
                found.push((at.clone(), shape, ix));
            }
        }
        Ok(())
    })?;
    Ok(found)
}

/// One more step of a walk, refused past [`MAX_STEPS`].
fn step(steps: &mut u64) -> Result<(), &'static str> {
    *steps = steps.saturating_add(1);
    if *steps > MAX_STEPS { Err(TOO_BIG) } else { Ok(()) }
}

/// `doc` with `writes` made.
fn put(doc: &Document, writes: Writes) -> Result<Document, &'static str> {
    let mut out = doc.clone();
    out.write_batch(writes).map_err(|_| TOO_BIG)?;
    Ok(out)
}

/// The address of the colour of the row `ix`.
fn colour_at(ix: u32) -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color")
}

fn colour_write(sheet: SheetRef, ix: u32, cell: Cell) -> (SheetRef, CellWrite) {
    (sheet, CellWrite { addr: colour_at(ix), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing })
}

/// The `Character` rows that a sheet holds.
fn character_rows(sheet: &Sheet) -> impl Iterator<Item = &Row> {
    let section = sheet.section(&SectionKey::new("Character", None)).filter(|section| !section.del);
    section.into_iter().flat_map(|section| section.rows.iter()).filter(|row| !row.del).map(|row| &**row)
}

fn character_row(sheet: &Sheet, ix: u32) -> Option<&Row> {
    character_rows(sheet).find(|row| row.ix == Some(ix))
}

/// Whether the letters of the row `ix` of `sheet` are automatic, by a cell of their own or by what they inherit.
fn is_automatic(res: &Resolver<'_>, sheet: &SheetRef, ix: u32) -> bool {
    res.resolve_or_root(sheet, &colour_at(ix)).and_then(|found| found.value.cell).is_some_and(Cell::is_automatic_colour)
}

fn masters_of(doc: &Document) -> Vec<(Owner, &ShapeList)> {
    doc.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes)).collect()
}

fn pages_of(doc: &Document) -> Vec<(Owner, &ShapeList)> {
    doc.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes)).collect()
}

/// Calls `visit` with every shape of `list`, the shapes of `owner`, and of its groups, a step each.
fn each_shape<'d>(
    owner: Owner,
    list: &'d ShapeList,
    steps: &mut u64,
    visit: &mut dyn FnMut(&ShapeRef, &'d Shape) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let mut lists = vec![(list, Vec::new())];
    while let Some((list, path)) = lists.pop() {
        for (place, shape) in (0_u32..).zip(list.iter()).filter(|(_, shape)| !shape.del) {
            step(steps)?;
            let at = ShapeRef { owner, path: path.iter().copied().chain([place]).collect() };
            visit(&at, shape)?;
            if !shape.children.is_empty() && at.path.len() < MAX_SHAPE_DEPTH {
                lists.push((&shape.children, at.path));
            }
        }
    }
    Ok(())
}

/// The writes that take the mark off every automatic colour of the drawing: of the style sheets, the masters and the pages. The black beside it stays.
fn marks_ended(doc: &Document, steps: &mut u64) -> Result<Writes, &'static str> {
    let mut writes = Writes::new();
    let mut end = |at: &SheetRef, sheet: &Sheet| {
        for row in character_rows(sheet) {
            if let (Some(ix), Some(cell)) = (row.ix, row.cells.get("Color"))
                && cell.raw.get(AUTOMATIC_COLOUR).is_some()
            {
                let mut plain = cell.clone();
                plain.end_automatic_colour();
                writes.push(colour_write(at.clone(), ix, plain));
            }
        }
    };
    for style in doc.styles.iter() {
        step(steps)?;
        end(&SheetRef::Style(style.id), &style.sheet);
    }
    for (owner, list) in masters_of(doc).into_iter().chain(pages_of(doc)) {
        each_shape(owner, list, steps, &mut |at, shape| {
            end(&SheetRef::Shape(at.clone()), &shape.sheet);
            Ok(())
        })?;
    }
    Ok(writes)
}

/// The `Character` rows that the words `parts` are on.
fn rows_shown(parts: &[TextPart]) -> BTreeSet<u32> {
    let (mut on, mut rows) = (0, BTreeSet::new());
    for part in parts {
        match part {
            TextPart::Cp(ix) => on = *ix,
            TextPart::Chars(words) | TextPart::Fld { text: words, .. } if !words.is_empty() => {
                rows.insert(on);
            }
            _ => {}
        }
    }
    rows
}

/// The writes that give the shapes of `owners` the colour their automatic letters are drawn in, where `said`, the same drawing without the marks, says another.
fn letters_drawn(doc: &Document, said: &Document, owners: &[(Owner, &ShapeList)], steps: &mut u64) -> Result<Writes, &'static str> {
    let (res, now) = (Resolver::new(doc), Resolver::new(said));
    let mut writes = Writes::new();
    with_face_reader(doc, |names| {
        for (owner, list) in owners {
            each_shape(*owner, list, steps, &mut |at, _| {
                let sheet = SheetRef::Shape(at.clone());
                for ix in rows_shown(stored_parts(&res, at)) {
                    if !is_automatic(&res, &sheet, ix) {
                        continue;
                    }
                    let is_white = names.words_colour(at, ix) == Some(Rgba::WHITE);
                    let found = now.resolve_or_root(&sheet, &colour_at(ix)).and_then(|found| found.value.cell?.value.as_ref());
                    if is_white != found.is_some_and(|value| value.text() == WHITE) {
                        writes.push(colour_write(sheet.clone(), ix, Cell::text_constant(if is_white { WHITE } else { BLACK })));
                    }
                }
                Ok(())
            })?;
        }
        Ok::<(), &'static str>(())
    })?;
    Ok(writes)
}
