//! Rich text written by the two copy writers and read back by the two paste readers: the same words and the same formats, a length within half a twip for
//! Rich Text Format and within a hundredth of a point for HTML.

use std::sync::Arc;

use diacraft_doc::splitmix64;
use diacraft_text::{capital_letters, word_starts};

use super::char_look::CharLook;
use super::html;
use super::mark::Mark;
use super::para::Para;
use super::piece::Piece;
use super::rich::Rich;
use super::rtf;
use crate::formatting::{Align, BulletSize, Case, Direction, LineSpacing, Position, Rgb, TabAlign, TabStop, TextFormat, TextPaint};
use crate::io::external::{self, Content, Kind, Read};

/// How many random formats each form goes through.
const CASES: usize = 256;

/// The letters and signs of the text: Latin, Greek, Asian letters and emoji.
const TEXT_CHARS: [char; 12] = ['a', 'b', 'Z', 'é', 'α', 'Ω', '漢', '字', 'か', 'カ', '😀', '🎉'];

/// The letters, digits and signs of a face's name that both forms hold, at its ends.
const FONT_EDGE: [char; 16] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p'];

/// The characters a face's name may hold in the middle.
const FONT_MIDDLE: [char; 22] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', ' ', '-', '_', '.', '0', '1'];

/// The characters of a custom bullet sign.
const BULLET_CHARS: [char; 18] = ['a', 'Z', 'β', 'Ω', '漢', '😀', '!', '-', '.', ';', '<', '>', '&', '\'', '"', '{', '}', '\\'];

/// What a form cannot say, in one place, one sentence each. The list only shrinks: a form that learns one of these fails its round-trip test until its row goes.
const WHAT_A_FORM_CANNOT_SAY: [&str; 7] = [
    "RTF has no initial-capitals style: it writes the capital letters they show, so those come back as stored and the style is gone.",
    "HTML keeps a line height as a share of the largest run's size, clamped from 0.01 to 1000 percent and at 7500 points, so an exact height in points comes back as a percentage.",
    "HTML folds the margins of touching paragraphs like CSS, so a paragraph's space before takes the larger of it and the space after the paragraph above, and the space after is lost except at the end.",
    "HTML has no distributed alignment: a distributed paragraph comes back justified.",
    "HTML places a list item whose start indent is not positive at a quarter inch.",
    "Both forms leave out a tab stop at the 0-inch margin.",
    "No paste reads the default tab distance from either form.",
];

/// The form a text is written in and read back from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Rtf,
    Html,
}

/// What a read gave: the words, the character format at each character, the paragraph format at each character and the tab stops.
struct Found {
    text: String,
    chars: Vec<TextFormat>,
    paras: Vec<TextFormat>,
    tabs: Vec<TabStop>,
}

/// The next number of a fixed random sequence.
fn next(state: &mut u64) -> u64 {
    *state = splitmix64(*state);
    *state
}

/// A whole number from 0 up to, not including, `n`.
fn index(state: &mut u64, n: usize) -> usize {
    usize::try_from(next(state) % u64::try_from(n).unwrap()).unwrap()
}

/// Whether a draw of one in `n` came up.
fn one_in(state: &mut u64, n: u64) -> bool {
    next(state).is_multiple_of(n)
}

/// A random finite number from `least` up to, not including, `most`.
fn number_between(state: &mut u64, least: f64, most: f64) -> f64 {
    let unit = (next(state) >> 11) as f64 / (1_u64 << 53) as f64;
    least + (most - least) * unit
}

/// A face's name of a random length up to the limit, with only the characters both forms hold.
fn make_name(state: &mut u64) -> String {
    let len = if one_in(state, 12) { 128 } else { 1 + index(state, 64) };
    let mut name = String::new();
    name.push(FONT_EDGE[index(state, FONT_EDGE.len())]);
    for _ in 1..len.saturating_sub(1) {
        name.push(FONT_MIDDLE[index(state, FONT_MIDDLE.len())]);
    }
    if len > 1 {
        name.push(FONT_EDGE[index(state, FONT_EDGE.len())]);
    }
    if name.eq_ignore_ascii_case("monospace") {
        name.push('x');
    }
    name
}

/// One piece's words, with single or doubled spaces or a tab between them where the paragraph has no list mark.
fn make_piece_text(state: &mut u64, spaces: bool) -> String {
    let words = 1 + index(state, 3);
    let mut text = String::new();
    for word in 0..words {
        if word > 0 {
            text.push_str(if spaces { [" ", "  ", "\t"][index(state, 3)] } else { " " });
        }
        for _ in 0..1 + index(state, 4) {
            text.push(TEXT_CHARS[index(state, TEXT_CHARS.len())]);
        }
    }
    text
}

/// A random character format, with every field a copy writes.
fn make_look(state: &mut u64) -> CharLook {
    let font = make_name(state);
    let half_points =
        if one_in(state, 12) { [1_i64, 2, 20, 23, 24, 25, 1_999, 2_000][index(state, 8)] } else { 1 + i64::try_from(index(state, 2_000)).unwrap() };
    let size = half_points as f64 / 2.0;
    let red = u8::try_from(next(state) & 255).unwrap();
    let green = u8::try_from(next(state) & 255).unwrap();
    let blue = u8::try_from(next(state) & 255).unwrap();
    let lines_under = index(state, 3);
    let lines_through = index(state, 3);
    let case = index(state, 4);
    let position = match index(state, 3) {
        0 => Position::Normal,
        1 => Position::Superscript,
        _ => Position::Subscript,
    };
    CharLook {
        font,
        size,
        color: Rgb(red, green, blue),
        bold: next(state) & 1 == 1,
        italic: next(state) & 1 == 1,
        underline: lines_under == 1,
        double_underline: lines_under == 2,
        strike: lines_through == 1,
        double_strike: lines_through == 2,
        caps: case == 1,
        small_caps: case == 2,
        initial_caps: case == 3,
        position,
    }
}

/// A random bullet mark, or none, with the face, size and colour of the paragraph's first run.
fn make_mark(state: &mut u64, first: &CharLook) -> Option<Arc<Mark>> {
    if !one_in(state, 2) {
        return None;
    }
    let bullet = 1 + u8::try_from(index(state, 7)).unwrap();
    let sign = if one_in(state, 2) {
        let len = if one_in(state, 10) { 32 } else { 1 + index(state, 8) };
        (0..len).map(|_| BULLET_CHARS[index(state, BULLET_CHARS.len())]).collect()
    } else {
        String::new()
    };
    let row_size =
        if one_in(state, 2) { BulletSize::Percent((1 + index(state, 1_000)) as f64) } else { BulletSize::Points((1 + index(state, 7_200)) as f64) };
    let size = match row_size {
        BulletSize::Percent(percent) => first.size * percent.min(1_000.0) / 100.0,
        BulletSize::Points(points) => points.min(7_200.0),
    };
    let font = if bullet == 2 && sign.is_empty() { "Courier New".to_owned() } else { first.font.clone() };
    Mark::new(bullet, &sign, font, size, first.color, row_size).map(Arc::new)
}

/// The tab stops of a case, sorted by place.
fn make_tabs(state: &mut u64) -> Arc<[TabStop]> {
    let count = index(state, 4);
    let mut stops: Vec<TabStop> = Vec::new();
    for at in 0..count {
        let position = if at == 0 && one_in(state, 5) {
            0.0
        } else if one_in(state, 12) {
            100.0
        } else {
            0.05 + number_between(state, 0.0, 99.95)
        };
        if stops.iter().any(|stop| (stop.position - position).abs() < 0.01) {
            continue;
        }
        let align = match index(state, 4) {
            0 => TabAlign::Left,
            1 => TabAlign::Center,
            2 => TabAlign::Right,
            _ => TabAlign::Decimal,
        };
        stops.push(TabStop { position, align });
    }
    stops.sort_by(|a, b| a.position.total_cmp(&b.position));
    stops.into()
}

/// The letters of a piece as initial capitals show them, as a copy of a shape reads them.
fn show_initial_capitals(rich: &mut Rich) {
    let mut whole = String::new();
    for (at, paragraph) in rich.paragraphs.iter().enumerate() {
        if at > 0 {
            whole.push('\n');
        }
        for piece in &paragraph.pieces {
            whole.push_str(&piece.text);
        }
    }
    let starts = word_starts(&whole);
    let initial: Vec<bool> = rich.looks.iter().map(|look| look.initial_caps).collect();
    let count = rich.paragraphs.len();
    let mut place = 0_usize;
    for (at, paragraph) in rich.paragraphs.iter_mut().enumerate() {
        for piece in &mut paragraph.pieces {
            if initial.get(piece.look).copied().unwrap_or(false) {
                let shown: String = piece
                    .text
                    .chars()
                    .enumerate()
                    .map(|(offset, c)| if starts.get(place + offset).copied().unwrap_or(false) { capital_letters(c, "en-US") } else { c.to_string() })
                    .collect();
                piece.shown = Some(shown);
            }
            place += piece.text.chars().count();
        }
        if at + 1 < count {
            place += 1;
        }
    }
}

/// A random rich text: one to four paragraphs, one to six runs, every field of a character and a paragraph.
fn make_rich(state: &mut u64) -> Rich {
    let paragraphs = 1 + index(state, 4);
    let runs = paragraphs + index(state, 7 - paragraphs);
    let mut extras = runs - paragraphs;
    let mut counts = Vec::with_capacity(paragraphs);
    for at in 0..paragraphs {
        let extra = if at + 1 == paragraphs { extras } else { index(state, extras + 1) };
        counts.push(1 + extra);
        extras -= extra;
    }
    let tabs = make_tabs(state);
    let default_tab = if one_in(state, 3) { 0.5 } else { number_between(state, 0.1, 99.9) };
    let mut looks = Vec::new();
    let mut made = Vec::with_capacity(paragraphs);
    for count in counts {
        let first_look = looks.len();
        looks.push(make_look(state));
        let mark = make_mark(state, &looks[first_look]);
        let mut pieces = Vec::with_capacity(count);
        for at in 0..count {
            let look = if at == 0 {
                first_look
            } else {
                let look = looks.len();
                looks.push(make_look(state));
                look
            };
            let text = make_piece_text(state, mark.is_none());
            pieces.push(Piece { look, text, shown: None });
        }
        let align = match index(state, 5) {
            0 => Align::Left,
            1 => Align::Center,
            2 => Align::Right,
            3 => Align::Justify,
            _ => Align::Distributed,
        };
        let rtl = next(state) & 1 == 1;
        let start = if one_in(state, 10) { [-100.0, -0.25, 0.0, 0.25, 100.0][index(state, 5)] } else { number_between(state, -100.0, 100.0) };
        let end = if one_in(state, 10) { [-100.0, 0.0, 100.0][index(state, 3)] } else { number_between(state, -100.0, 100.0) };
        let first_indent = if one_in(state, 10) { [-100.0, -0.25, 0.0, 100.0][index(state, 4)] } else { number_between(state, -100.0, 100.0) };
        let before = if one_in(state, 10) { [0.0, 100.0][index(state, 2)] } else { number_between(state, 0.0, 100.0) };
        let after = if one_in(state, 10) { [0.0, 100.0][index(state, 2)] } else { number_between(state, 0.0, 100.0) };
        let max_size = pieces.iter().filter_map(|piece| looks.get(piece.look)).map(|look| look.size).fold(0.0_f64, f64::max);
        let line = if next(state) & 1 == 0 {
            let percent =
                if one_in(state, 8) { [1.0, 12.0, 119.0, 120.0, 121.0, 1_000.0][index(state, 6)] } else { (1 + index(state, 1_000)) as f64 };
            LineSpacing::Percent(percent)
        } else {
            let points = if one_in(state, 8) { [0.05, 1.2 * max_size, 7_200.0][index(state, 3)] } else { number_between(state, 0.05, 7_200.0) };
            LineSpacing::Points(points)
        };
        made.push(Para {
            align,
            rtl,
            indent_start: start,
            indent_end: end,
            indent_first: first_indent,
            before,
            after,
            line,
            tabs: Arc::clone(&tabs),
            mark,
            pieces,
        });
    }
    let mut rich = Rich { looks, paragraphs: made, default_tab };
    show_initial_capitals(&mut rich);
    rich
}

/// Whether a format says anything of a character.
fn has_char_fields(format: &TextFormat) -> bool {
    format.font.is_some()
        || format.size.is_some()
        || format.color.is_some()
        || format.bold.is_some()
        || format.italic.is_some()
        || format.underline.is_some()
        || format.double_underline.is_some()
        || format.strike.is_some()
        || format.double_strike.is_some()
        || format.case.is_some()
        || format.position.is_some()
}

/// Whether a format says anything of a paragraph.
fn has_para_fields(format: &TextFormat) -> bool {
    format.align.is_some()
        || format.direction.is_some()
        || format.ind_left.is_some()
        || format.ind_right.is_some()
        || format.ind_first.is_some()
        || format.space_before.is_some()
        || format.space_after.is_some()
        || format.line.is_some()
        || format.bullet.is_some()
        || format.bullet_chars.is_some()
        || format.bullet_size.is_some()
}

/// What a paste of the written form gives back.
fn read_back(form: Form, written: &[u8]) -> Result<Found, String> {
    let kind = match form {
        Form::Rtf => Kind::Rtf,
        Form::Html => Kind::Html,
    };
    let read = external::read(kind, written).map_err(|why| format!("{form:?} refused: {why}"))?;
    let external = match read {
        Read::Content(external) => external,
        other => return Err(format!("{form:?} gave no text: {other:?}")),
    };
    let Content::Text(text) = &external.content else { return Err(format!("{form:?} gave other content")) };
    let text = text.to_string();
    let count = text.chars().count();
    let mut chars = vec![TextFormat::default(); count];
    let mut paras = vec![TextFormat::default(); count];
    let mut tabs = Vec::new();
    for span in &external.formats {
        if has_char_fields(&span.format) {
            for at in span.start..span.end.min(count) {
                if let Some(slot) = chars.get_mut(at) {
                    *slot = span.format.clone();
                }
            }
        }
        if has_para_fields(&span.format) {
            for at in span.start..span.end.min(count) {
                if let Some(slot) = paras.get_mut(at) {
                    *slot = span.format.clone();
                }
            }
        }
        if let Some(stops) = &span.format.tabs {
            tabs.clone_from(stops);
        }
    }
    Ok(Found { text, chars, paras, tabs })
}

/// The words a copy of `rich` writes in `form`.
fn expected_text(rich: &Rich, form: Form) -> String {
    let mut out = String::new();
    for (at, paragraph) in rich.paragraphs.iter().enumerate() {
        if at > 0 {
            out.push('\n');
        }
        for piece in &paragraph.pieces {
            let initial = form == Form::Rtf && rich.looks.get(piece.look).is_some_and(|look| look.initial_caps);
            if initial {
                out.push_str(piece.shown.as_deref().unwrap_or(&piece.text));
            } else {
                out.push_str(&piece.text);
            }
        }
    }
    out
}

/// The case a run comes back with in `form`.
fn expected_case(look: &CharLook, form: Form) -> Case {
    if look.caps {
        Case::AllCaps
    } else if look.initial_caps && form == Form::Html {
        Case::InitialCaps
    } else if look.small_caps {
        Case::SmallCaps
    } else {
        Case::Normal
    }
}

/// What a character's format differs from `look` by, in `form`.
fn char_difference(form: Form, look: &CharLook, got: &TextFormat) -> Vec<String> {
    let mut wrong = Vec::new();
    if got.font.as_deref() != Some(look.font.as_str()) {
        wrong.push(format!("font {:?} not {:?}", got.font, look.font));
    }
    let size_tolerance = match form {
        Form::Rtf => 1.0e-6,
        Form::Html => 0.010_001,
    };
    let size = got.size.unwrap_or(0.0);
    if (size - look.size).abs() > size_tolerance {
        wrong.push(format!("size {size} not {}", look.size));
    }
    let color = match got.color {
        Some(TextPaint::Colour(Rgb(red, green, blue))) => Some((red, green, blue)),
        _ => None,
    };
    if color != Some((look.color.0, look.color.1, look.color.2)) {
        wrong.push(format!("color {:?} not {:?}", got.color, look.color));
    }
    for (name, got_value, want) in [
        ("bold", got.bold.unwrap_or(false), look.bold),
        ("italic", got.italic.unwrap_or(false), look.italic),
        ("underline", got.underline.unwrap_or(false), look.underline),
        ("double_underline", got.double_underline.unwrap_or(false), look.double_underline),
        ("strike", got.strike.unwrap_or(false), look.strike),
        ("double_strike", got.double_strike.unwrap_or(false), look.double_strike),
    ] {
        if got_value != want {
            wrong.push(format!("{name} {got_value} not {want}"));
        }
    }
    if got.case.unwrap_or(Case::Normal) != expected_case(look, form) {
        wrong.push(format!("case {:?} not {:?}", got.case, expected_case(look, form)));
    }
    if got.position.unwrap_or(Position::Normal) != look.position {
        wrong.push(format!("position {:?} not {:?}", got.position, look.position));
    }
    wrong
}

/// The line spacing a paragraph comes back with in `form`, from what its copy wrote.
fn expected_line(form: Form, para: &Para, max_size: f64) -> Option<LineSpacing> {
    match form {
        Form::Rtf => match para.line {
            LineSpacing::Percent(percent) if (percent - 120.0).abs() < 0.01 => None,
            LineSpacing::Points(points) if (points * 20.0).round() == 0.0 => None,
            line => Some(line),
        },
        Form::Html => match para.line {
            LineSpacing::Percent(percent) => {
                // The file says it as a plain number, which is a factor of letters of any size.
                let share = (percent / 100.0 * 1_000_000.0).round() / 1_000_000.0;
                let share = share.max(0.01);
                if (share - 1.2).abs() <= 1.0e-9 { None } else { Some(LineSpacing::Percent((share * 100.0).min(1_000.0))) }
            }
            LineSpacing::Points(points) => {
                let height = (points * 100.0).round() / 100.0;
                let share = ((height / max_size * 1_000_000.0).round() / 1_000_000.0).max(0.01);
                if (share - 1.2).abs() <= 1.0e-9 { None } else { Some(LineSpacing::Percent((share * 100.0).min(1_000.0))) }
            }
        },
    }
}

/// Whether the line spacing `got` is `want`, within the rounding of `form`.
fn same_line(form: Form, want: Option<LineSpacing>, got: Option<LineSpacing>) -> bool {
    match (want, got) {
        (None, None) => true,
        (Some(LineSpacing::Percent(want)), Some(LineSpacing::Percent(got))) => (want - got).abs() <= if form == Form::Rtf { 1.0e-6 } else { 0.002 },
        (Some(LineSpacing::Points(want)), Some(LineSpacing::Points(got))) => (want - got).abs() <= 0.025 + 1.0e-9,
        _ => false,
    }
}

/// What a paragraph's format differs from `para` by, in `form`.
fn para_difference(form: Form, rich: &Rich, at: usize, para: &Para, got: &TextFormat) -> Vec<String> {
    let mut wrong = Vec::new();
    let count = rich.paragraphs.len();
    let align = if form == Form::Html && para.align == Align::Distributed { Align::Justify } else { para.align };
    if got.align != Some(align) {
        wrong.push(format!("align {:?} not {align:?}", got.align));
    }
    let direction = para.rtl.then_some(Direction::RightToLeft);
    if got.direction != direction {
        wrong.push(format!("direction {:?} not {direction:?}", got.direction));
    }
    let tolerance = match form {
        Form::Rtf => 0.025 + 1.0e-9,
        Form::Html => 0.010_001,
    };
    let mut start = para.indent_start;
    if form == Form::Html && para.mark.is_some() && start <= 0.0 {
        start = 0.25;
    }
    for (name, got_value, want) in [
        ("ind_left", got.ind_left.unwrap_or(0.0), start),
        ("ind_right", got.ind_right.unwrap_or(0.0), para.indent_end),
        ("ind_first", got.ind_first.unwrap_or(0.0), para.indent_first),
    ] {
        if (got_value * 72.0 - want * 72.0).abs() > tolerance {
            wrong.push(format!("{name} {got_value} not {want}"));
        }
    }
    let (want_before, want_after) = match form {
        Form::Rtf => (para.before * 72.0, para.after * 72.0),
        Form::Html => {
            let whole = |inches: f64| {
                let points = inches.clamp(-100.0, 100.0) * 72.0;
                (points * 100.0).round() / 100.0
            };
            let before = if at == 0 { whole(para.before) } else { whole(rich.paragraphs[at - 1].after).max(whole(para.before)) };
            let after = if at + 1 == count { whole(para.after) } else { 0.0 };
            (before, after)
        }
    };
    if (got.space_before.unwrap_or(0.0) - want_before).abs() > tolerance {
        wrong.push(format!("space_before {} not {want_before}", got.space_before.unwrap_or(0.0)));
    }
    if (got.space_after.unwrap_or(0.0) - want_after).abs() > tolerance {
        wrong.push(format!("space_after {} not {want_after}", got.space_after.unwrap_or(0.0)));
    }
    let max_size = para.pieces.iter().filter_map(|piece| rich.looks.get(piece.look)).map(|look| look.size).fold(0.0_f64, f64::max);
    let want_line = expected_line(form, para, max_size);
    if !same_line(form, want_line, got.line) {
        wrong.push(format!("line {:?} not {want_line:?}", got.line));
    }
    let want_bullet = para.mark.as_ref().map(|mark| mark.bullet().0);
    if got.bullet != want_bullet {
        wrong.push(format!("bullet {:?} not {want_bullet:?}", got.bullet));
    }
    let want_chars = para.mark.as_ref().and_then(|mark| {
        let (_, own) = mark.bullet();
        (!own.trim().is_empty()).then(|| own.to_owned())
    });
    if got.bullet_chars != want_chars {
        wrong.push(format!("bullet_chars {:?} not {want_chars:?}", got.bullet_chars));
    }
    let want_size = para
        .mark
        .as_ref()
        .and_then(|mark| mark.own_size())
        .map(|(amount, points)| if points { BulletSize::Points(amount as f64) } else { BulletSize::Percent(amount as f64) });
    if got.bullet_size != want_size {
        wrong.push(format!("bullet_size {:?} not {want_size:?}", got.bullet_size));
    }
    wrong
}

/// What reading back `rich` in `form` differs by, a few faults each.
fn differences(form: Form, rich: &Rich) -> Vec<String> {
    let written = match form {
        Form::Rtf => rtf::write(rich, usize::MAX),
        Form::Html => html::write(rich, usize::MAX),
    };
    let Some(written) = written else { return vec![format!("{form:?} writer gave nothing")] };
    let found = match read_back(form, written.as_bytes()) {
        Ok(found) => found,
        Err(problem) => return vec![problem],
    };
    let want_text = expected_text(rich, form);
    if found.text != want_text {
        return vec![format!("{form:?} text {:?} not {want_text:?}", found.text)];
    }
    let mut wrong = Vec::new();
    let mut at = 0_usize;
    for (number, paragraph) in rich.paragraphs.iter().enumerate() {
        for piece in &paragraph.pieces {
            let Some(look) = rich.looks.get(piece.look) else { continue };
            let text = if form == Form::Rtf && look.initial_caps { piece.shown.as_deref().unwrap_or(&piece.text) } else { &piece.text };
            for c in text.chars() {
                if let Some(got) = found.chars.get(at) {
                    let faults = char_difference(form, look, got);
                    if !faults.is_empty() && wrong.len() < 12 {
                        wrong.push(format!("character {at} {c:?}: {}", faults.join(", ")));
                    }
                }
                at += 1;
            }
        }
        let start = at - paragraph.pieces.iter().map(|piece| piece.text.chars().count()).sum::<usize>();
        if let Some(got) = found.paras.get(start) {
            let faults = para_difference(form, rich, number, paragraph, got);
            if !faults.is_empty() && wrong.len() < 12 {
                wrong.push(format!("paragraph {number}: {}", faults.join(", ")));
            }
        }
        if number + 1 < rich.paragraphs.len() {
            at += 1;
        }
    }
    if let Some(first) = rich.paragraphs.first() {
        let want: Vec<TabStop> = first.tabs.iter().copied().filter(|stop| stop.position > 0.0).collect();
        if found.tabs.len() != want.len() {
            wrong.push(format!("tab stops {:?} not {want:?}", found.tabs));
        } else {
            let tolerance = match form {
                Form::Rtf => 0.025 + 1.0e-9,
                Form::Html => 0.010_001,
            };
            for (got, want) in found.tabs.iter().zip(&want) {
                if (got.position * 72.0 - want.position * 72.0).abs() > tolerance || got.align != want.align {
                    wrong.push(format!("tab stop {:?} not {want:?}", got));
                    break;
                }
            }
        }
    }
    wrong
}

/// Runs the random formats of `form`.
fn round_trip(form: Form) -> Vec<String> {
    let mut state = 0x7e57_0a03_u64;
    let mut wrong = Vec::new();
    for round in 0..CASES {
        let rich = make_rich(&mut state);
        for fault in differences(form, &rich) {
            if wrong.len() < 40 {
                wrong.push(format!("case {round}: {fault}"));
            }
        }
    }
    wrong
}

/// One bulleted paragraph of `text` with a plain ten-point face.
fn one_bulleted_paragraph(text: &str) -> Rich {
    let look = CharLook {
        font: "Arial".to_owned(),
        size: 10.0,
        color: Rgb(0, 0, 0),
        bold: false,
        italic: false,
        underline: false,
        double_underline: false,
        strike: false,
        double_strike: false,
        caps: false,
        small_caps: false,
        initial_caps: false,
        position: Position::Normal,
    };
    let mark = Mark::new(1, "", "Arial".to_owned(), 10.0, Rgb(0, 0, 0), BulletSize::Percent(100.0)).map(Arc::new);
    let paragraph = Para {
        align: Align::Left,
        rtl: false,
        indent_start: 0.25,
        indent_end: 0.0,
        indent_first: -0.25,
        before: 0.0,
        after: 0.0,
        line: LineSpacing::Percent(120.0),
        tabs: Arc::from(Vec::<TabStop>::new()),
        mark,
        pieces: vec![Piece { look: 0, text: text.to_owned(), shown: None }],
    };
    Rich { looks: vec![look], paragraphs: vec![paragraph], default_tab: 0.5 }
}

#[test]
fn random_rich_text_comes_back_the_same_in_rtf() {
    let wrong = round_trip(Form::Rtf);
    assert!(wrong.is_empty(), "the RTF round trip differs:\n{}", wrong.join("\n"));
}

#[test]
fn random_rich_text_comes_back_the_same_in_html() {
    let wrong = round_trip(Form::Html);
    assert!(wrong.is_empty(), "the HTML round trip differs:\n{}", wrong.join("\n"));
}

/// The line spacing that a paste of `html` gives its paragraph.
fn pasted_line(html: &str) -> Option<LineSpacing> {
    let found = read_back(Form::Html, html.as_bytes()).unwrap();
    found.paras.first().and_then(|format| format.line)
}

/// A `line-height` without a unit stays a share of the size of the letters, whatever their size.
#[test]
fn a_line_height_without_a_unit_stays_a_share_at_every_size() {
    for size in [10, 12, 24] {
        for percent in [80, 150, 300] {
            let factor = f64::from(percent) / 100.0;
            let html = format!("<p style=\"line-height:{factor}\"><span style=\"font-size:{size}pt\">a</span></p>");
            let want = Some(LineSpacing::Percent(f64::from(percent)));
            let got = pasted_line(&html);
            assert!(same_line(Form::Html, want, got), "{html}: {got:?}");
        }
    }
}

/// A paragraph of two letter sizes keeps the share a `line-height` without a unit gives.
#[test]
fn a_line_height_without_a_unit_stays_a_share_with_two_sizes_in_a_paragraph() {
    let html = "<p style=\"line-height:1.5\"><span style=\"font-size:8pt\">a</span><span style=\"font-size:10pt\">b</span></p>";
    let want = Some(LineSpacing::Percent(150.0));
    let got = pasted_line(html);
    assert!(same_line(Form::Html, want, got), "{html}: {got:?}");
}

/// A `line-height` without a unit on a `div` is inherited as a share.
#[test]
fn a_line_height_without_a_unit_on_a_div_is_inherited_as_a_share() {
    let html = "<div style=\"line-height:1.5\"><p><span style=\"font-size:10pt\">a</span></p></div>";
    let want = Some(LineSpacing::Percent(150.0));
    let got = pasted_line(html);
    assert!(same_line(Form::Html, want, got), "{html}: {got:?}");
}

/// A `line-height` without a unit on a `body` is inherited as a share.
#[test]
fn a_line_height_without_a_unit_on_a_body_is_inherited_as_a_share() {
    let html = "<body style=\"line-height:1.5\"><p><span style=\"font-size:10pt\">a</span></p></body>";
    let want = Some(LineSpacing::Percent(150.0));
    let got = pasted_line(html);
    assert!(same_line(Form::Html, want, got), "{html}: {got:?}");
}

/// A percentage or a length `line-height` is a height of the block, as it was.
#[test]
fn a_percentage_or_length_line_height_is_still_the_blocks_height() {
    for style in ["150%", "18pt", "24px", "1.5em"] {
        let html = format!("<p style=\"line-height:{style}\"><span style=\"font-size:10pt\">a</span></p>");
        let want = Some(LineSpacing::Percent(180.0));
        let got = pasted_line(&html);
        assert!(same_line(Form::Html, want, got), "{html}: {got:?}");
    }
}

#[test]
fn a_bulleted_paragraph_keeps_a_tab_and_repeated_blanks_in_html() {
    let rich = one_bulleted_paragraph("a\tb");
    let written = html::write(&rich, usize::MAX).unwrap();
    let found = read_back(Form::Html, written.as_bytes()).unwrap();
    assert_eq!(found.text, "a\tb");
}

#[test]
fn the_limitations_of_the_forms_are_listed_with_a_sentence_each() {
    for row in WHAT_A_FORM_CANNOT_SAY {
        assert!(row.ends_with('.'), "a sentence: {row}");
        assert!(row.split_whitespace().count() > 4, "a sentence: {row}");
    }
    assert_eq!(WHAT_A_FORM_CANNOT_SAY.len(), 7, "take out a row when a form learns what it could not say");
}
