//! The color a switch to Pattern fill gives, so that the marks can be seen: for a hatch the color of the marks, told from the color between them, and for a fill pattern
//! master, whose marks are the shape's second color, that color, told from the page.

use diacraft_doc::{CellAddr, Document, SheetRef};

use super::{Reader, eval_ctx};
use crate::draw::Problem;
use crate::formatting::shape_cells::{Paint, ShapeFormat, parse_paint};
use crate::formatting::{Rgb, targets_reached};
use crate::theme::{PICK_PREFIX, ThemePick, pick_colour};

/// The least contrast at which marks can be told from the color between them.
const TELLING_CONTRAST: f64 = 1.5;

const BLACK: Rgb = Rgb(0, 0, 0);
const WHITE: Rgb = Rgb(255, 255, 255);

/// The marks' color of a pattern over `grounds`, as the commands spell a color: `ink`, the color the marks would have, where it can be told from every ground
/// (a contrast of 1.5 to 1); else Accent 1 of the theme (`theme:accent1`, which follows the theme), else the theme's dark color, its text's, else black or white.
/// `colour_of` says what a theme word comes to on the page.
pub fn pattern_ink(ink: Option<Rgb>, grounds: &[Rgb], mut colour_of: impl FnMut(&str) -> Option<Rgb>) -> String {
    let worst = |colour: Rgb| grounds.iter().map(|ground| colour.contrast(*ground)).fold(f64::INFINITY, f64::min);
    let tells = |colour: Rgb| worst(colour) >= TELLING_CONTRAST;
    if let Some(ink) = ink.filter(|ink| tells(*ink)) {
        return ink.hex();
    }
    for word in ["theme:accent1", "theme:dark"] {
        if colour_of(word).is_some_and(tells) {
            return word.to_owned();
        }
    }
    if worst(BLACK) >= worst(WHITE) { BLACK } else { WHITE }.hex()
}

/// What `shape.format` writes beside a switch of the shapes `ids` to Pattern fill, one color for all of them, as [`pattern_ink`] finds it: into `FillForegnd` of a switch
/// to a hatch (`fill_pattern` 2 to 24) that names no fill color, and into `FillBkgnd` of a switch to `fill_pattern_master` that names no second color. Nothing is
/// written where the marks of every shape that switches can be seen already, and where none switches.
pub(crate) fn pattern_fill_ink(doc: &Document, page: u32, ids: &[u32], format: &mut ShapeFormat) -> Result<(), Problem> {
    if format.fill_pattern_master.is_some() {
        if format.fill_background.is_none() {
            format.pattern_ground = second_ink(doc, page, ids)?;
        }
        return Ok(());
    }
    if let Some(ink) = hatch_ink(doc, page, ids, format)? {
        format.fill = Some(ink);
    }
    Ok(())
}

/// The second color for the shapes `ids` that switch to a fill pattern master, where one of theirs cannot be told from the page.
fn second_ink(doc: &Document, page: u32, ids: &[u32]) -> Result<Option<Paint>, Problem> {
    let targets = targets_reached(doc, page, ids)?;
    let ground = page_ground(doc, page);
    let unseen = {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        targets.iter().any(|target| {
            let sheet = SheetRef::Shape(target.at.clone());
            let second = reader.colour(&sheet, &CellAddr::direct("FillBkgnd")).unwrap_or(BLACK);
            !has_master_fill(&reader, &sheet) && second.contrast(ground) < TELLING_CONTRAST
        })
    };
    if !unseen {
        return Ok(None);
    }
    ink_over(doc, page, &[ground]).map(Some)
}

/// The color of the page's ground: its background design's, else that of a plain color page behind it, else white.
fn page_ground(doc: &Document, page: u32) -> Rgb {
    let design = crate::draw::decor::ground_of(doc, page).ok().and_then(|ground| ground.colour);
    design.or_else(|| crate::draw::background_colour(doc, page)).and_then(|colour| Rgb::parse(&colour)).unwrap_or(WHITE)
}

/// [`pattern_ink`] over `grounds`, with the colors of the theme of the page `page`.
fn ink_over(doc: &Document, page: u32, grounds: &[Rgb]) -> Result<Paint, Problem> {
    let theme_colour = |word: &str| -> Option<Rgb> {
        let pick = ThemePick::parse(word.strip_prefix(PICK_PREFIX)?).ok()?;
        pick_colour(doc, page, pick)
    };
    parse_paint(&pattern_ink(None, grounds, theme_colour), "fill", false)
}

/// The color of the marks of the shapes `ids` that switch to a hatch (`fill_pattern` 2 to 24) and names no fill color.
fn hatch_ink(doc: &Document, page: u32, ids: &[u32], format: &ShapeFormat) -> Result<Option<Paint>, Problem> {
    let to_hatch = format.fill_pattern.is_some_and(|n| (2..=24).contains(&n));
    if format.fill.is_some() || !to_hatch {
        return Ok(None);
    }
    let targets = targets_reached(doc, page, ids)?;
    let mut grounds = Vec::with_capacity(targets.len());
    let mut unseen = false;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        for target in &targets {
            let sheet = SheetRef::Shape(target.at.clone());
            let colour = |name: &str| reader.colour(&sheet, &CellAddr::direct(name));
            let ground = format.fill_background.or_else(|| colour("FillBkgnd")).unwrap_or(WHITE);
            grounds.push(ground);
            unseen |= !has_pattern_fill(&reader, &sheet) && colour("FillForegnd").is_none_or(|ink| ink.contrast(ground) < TELLING_CONTRAST);
        }
    }
    if !unseen {
        return Ok(None);
    }
    ink_over(doc, page, &grounds).map(Some)
}

/// Whether the shape paints its fill with a pattern now: a hatch or stipple of 2 to 24, or a master (254), and no gradient.
fn has_pattern_fill(reader: &Reader<'_, '_>, sheet: &SheetRef) -> bool {
    let number = |name: &str| reader.num(sheet, &CellAddr::direct(name), 0.0);
    let pattern = number("FillPattern");
    number("FillGradientEnabled") == 0.0 && ((2.0..=24.0).contains(&pattern) || (253.5..254.5).contains(&pattern))
}

/// Whether the shape paints its fill with a master's tile now.
fn has_master_fill(reader: &Reader<'_, '_>, sheet: &SheetRef) -> bool {
    let pattern = reader.num(sheet, &CellAddr::direct("FillPattern"), 0.0);
    reader.num(sheet, &CellAddr::direct("FillGradientEnabled"), 0.0) == 0.0 && (253.5..254.5).contains(&pattern)
}
