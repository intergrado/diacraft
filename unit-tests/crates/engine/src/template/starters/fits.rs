//! The room a translation has: each text of each process, in English and in every language the window offers, measured in DejaVu Sans
//! against the column "Room" of the tables, with the breaks of the program's own text layout. A text a catalog lacks is shown in English, and passes with it.

use std::sync::Arc;

use diacraft_fonts::FontDb;
use diacraft_i18n::Catalogs;
use diacraft_text::{BlockFormat, CharFormat, Laid, ParaFormat, Run, lay_out, style};

use super::super::*;
use super::rooms_of;

/// The width of the text of a task, in inches.
const TASK: f64 = 0.86;

/// A third line of a task stays clear of the type marker in its corner when the first line is at most this wide.
const CLEAR_OF_MARKER: f64 = 0.46;

/// The name of a pool or of a lane is this much shorter than the pool or the lane is high.
const STRIP_MARGIN: f64 = 0.15;

/// The room of one text.
enum Room {
    /// Two lines in a task, and a third that clears the marker.
    Task,
    /// A name below a shape: its width and its lines.
    Below(f64, usize),
    /// A flow's text: one line of this width.
    Label(f64),
    /// The name of a pool or a lane: one line of 12 pt bold of this width.
    Strip(f64),
}

/// Each text of `starter` with its room.
fn texts(starter: &Starter) -> Vec<(&'static str, Room)> {
    let rooms = rooms_of(starter);
    let mut texts = Vec::new();
    for pool in starter.pools {
        let height: f64 = pool.lanes.iter().map(|(_, thickness)| thickness).sum();
        texts.push((pool.name, Room::Strip(height - STRIP_MARGIN)));
        let lanes = pool.lanes.iter().filter(|(label, _)| !label.is_empty());
        texts.extend(lanes.map(|(label, thickness)| (*label, Room::Strip(thickness - STRIP_MARGIN))));
    }
    for (element, &(width, lines)) in starter.elements.iter().zip(rooms.names) {
        if !element.text.is_empty() {
            let fit = if lines > 1.0 { 2 } else { 1 };
            let room = if element.master == "bpmn.task" { Room::Task } else { Room::Below(width, fit) };
            texts.push((element.text, room));
        }
    }
    let flows = starter.flows.iter().zip(rooms.texts).filter(|(flow, _)| !flow.text.is_empty());
    texts.extend(flows.map(|(flow, &width)| (flow.text, Room::Label(width))));
    texts
}

/// `text` in DejaVu Sans, 12 pt bold in a strip and else 8 pt, in lines no wider than `width` when one is given.
fn laid(fonts: &FontDb, text: &str, code: &str, strip: bool, width: Option<f64>) -> Laid {
    let (points, style) = if strip { (12.0, style::BOLD) } else { (8.0, 0) };
    let letters = CharFormat { font: "DejaVu Sans".to_owned(), size: points / 72.0, style, lang: code.to_owned(), ..CharFormat::default() };
    let block = BlockFormat { left_margin: 0.0, right_margin: 0.0, ..BlockFormat::default() };
    lay_out(&[Run::new(text, Arc::new(letters), Arc::new(ParaFormat::default()))], &block, width, fonts)
}

/// Whether a line may break inside a run of letters such as `c`: Chinese, Japanese and Korean do not put spaces between words.
fn breaks_inside(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}' | '\u{ff00}'..='\u{ff60}')
}

/// By how much the widest word of `text` is wider than `width`, when one is and a line would cut it in two.
fn cut_word(fonts: &FontDb, text: &str, code: &str, width: f64) -> Option<f64> {
    let words = text.split([' ', '\n', '-']).filter(|word| !word.chars().any(breaks_inside));
    let widest = words.map(|word| laid(fonts, word, code, false, None).size.width).fold(0.0, f64::max);
    (widest > width).then_some(widest - width)
}

/// By how many inches `text` is too long for `room`, `None` when it fits.
fn too_long(fonts: &FontDb, text: &str, code: &str, room: &Room) -> Option<f64> {
    let one_line = |strip: bool, width: f64| {
        let wide = laid(fonts, text, code, strip, None).size.width;
        (wide > width).then_some(wide - width)
    };
    let past = |set: &Laid, fit: usize| -> Option<f64> { (set.lines.len() > fit).then(|| set.lines.iter().skip(fit).map(|line| line.width).sum()) };
    match *room {
        Room::Label(width) => one_line(false, width),
        Room::Strip(width) => one_line(true, width),
        Room::Below(width, fit) => cut_word(fonts, text, code, width).or_else(|| past(&laid(fonts, text, code, false, Some(width)), fit)),
        Room::Task => cut_word(fonts, text, code, TASK).or_else(|| {
            let lines = laid(fonts, text, code, false, Some(TASK));
            let first = lines.lines.first().map_or(0.0, |line| line.width);
            match lines.lines.len() {
                3 => (first > CLEAR_OF_MARKER).then_some(first - CLEAR_OF_MARKER),
                _ => past(&lines, 3),
            }
        }),
    }
}

/// What is too long among the texts of `starter` in the language `code`, `said` giving a text as that language has it, or `None` for one it has no row for.
fn misfits(fonts: &FontDb, starter: &Starter, code: &str, said: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut found = Vec::new();
    for (english, room) in texts(starter) {
        if let Some(text) = said(english)
            && let Some(over) = too_long(fonts, &text, code, &room)
        {
            found.push(format!("{code}: `{text}` for `{english}` of {}: {over:.2} in too long", starter.id));
        }
    }
    found
}

/// The texts of the processes that `catalogs` has in the language `code` and that have no room.
fn catalog_misfits(fonts: &FontDb, catalogs: &Catalogs, code: &str) -> Vec<String> {
    let Some(lang) = catalogs.lang(code) else { return vec![format!("{code}: not a language of the catalogs")] };
    let mut found = Vec::new();
    for starter in STARTERS {
        let context = format!("template.{}", starter.id);
        found.extend(misfits(fonts, starter, code, |english| catalogs.get(lang, &context, english).map(str::to_owned)));
    }
    found
}

#[test]
fn every_english_text_of_the_processes_has_its_room() {
    let fonts = FontDb::bundled();
    let found: Vec<String> = STARTERS.iter().flat_map(|starter| misfits(&fonts, starter, "en", |english| Some(english.to_owned()))).collect();
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(STARTERS.iter().map(|starter| texts(starter).len()).sum::<usize>(), 91);
}

#[test]
fn every_text_of_every_catalog_has_its_room() {
    let (fonts, catalogs) = (FontDb::bundled(), Catalogs::embedded());
    let found: Vec<String> = catalogs.offered().iter().flat_map(|info| catalog_misfits(&fonts, catalogs, info.code)).collect();
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_text_of_forty_letters_in_a_task_is_refused_by_the_rooms_test() {
    let rows = "template.bpmn_purchase_request\tFill in the request\tDer neue Mann holt sich dann die Waren und gibt sie\n";
    let catalogs = Catalogs::from_owned("de", rows);
    let found = catalog_misfits(&FontDb::bundled(), &catalogs, "de");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("de: `Der neue Mann"), "{found:?}");
    assert!(found[0].contains("for `Fill in the request` of bpmn_purchase_request") && found[0].ends_with("in too long"), "{found:?}");
}
