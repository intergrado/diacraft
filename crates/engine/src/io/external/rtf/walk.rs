//! The walk of a document: where it is, the groups open, and what the document has said of its code page.

use super::super::words::Made;
use super::super::{Read, text, words_read};
use super::item::Item;
use super::out::Out;
use super::own_mark::OwnMark;
use super::style::Style;
use super::tables::{Tables, sign_character, symbol_character};
use crate::formatting::{TabAlign, TextFormat};
use std::collections::HashSet;

/// The most groups inside one another.
const MAX_DEPTH: usize = 256;

/// The longest control word read: RTF's own limit is 32 letters.
const MAX_WORD: usize = 32;

/// The most digits of a control word's number.
const MAX_DIGITS: usize = 10;

/// The most fonts of another character set that are noted.
const MAX_FONTS: usize = 4_096;

/// The destinations whose text is not the document's.
const DESTINATIONS: [&str; 31] = [
    "annotation",
    "atnauthor",
    "atnid",
    "author",
    "bkmkend",
    "bkmkstart",
    "colortbl",
    "comment",
    "datastore",
    "falt",
    "fldinst",
    "fonttbl",
    "footer",
    "footerf",
    "footerl",
    "footerr",
    "footnote",
    "header",
    "headerf",
    "headerl",
    "headerr",
    "info",
    "listoverridetable",
    "listtable",
    "object",
    "objdata",
    "pict",
    "revtbl",
    "stylesheet",
    "themedata",
    "xmlnstbl",
];

/// What a group carries to the groups inside it.
#[derive(Clone, Copy)]
struct Group {
    skip: bool,
    /// `\ucN`: how many characters after a `\uN` stand in for it.
    fallback: usize,
    /// The font chosen (`\fN`), if any.
    font: Option<i64>,
    /// Inside the font table, where `\fN` names a font and `\fcharsetN` says its character set.
    fonts: bool,
    /// Inside the color table, where each `;` ends a color.
    colors: bool,
    /// Inside a destination that says nothing of the tables: a `\*` one and an alternative face name.
    starred: bool,
    /// Inside the text of a list's sign (`\listtext`, `\pntext`).
    item: bool,
    /// Inside DiaCraft's own mark of a bulleted paragraph.
    mark: bool,
    /// Inside the instructions of a field.
    field: bool,
    /// The formatting in force.
    style: Style,
}

/// A control word: its letters and its number.
struct Word<'a> {
    name: &'a str,
    number: Option<i64>,
}

/// The walk of a document: where it is, the groups open, and what the document has said of its code page.
struct Walk<'a> {
    bytes: &'a [u8],
    at: usize,
    out: Out,
    stack: Vec<Group>,
    group: Group,
    /// The characters of a `\uN` fallback still to be passed over.
    passing: usize,
    /// Whether the document's code page is Western European, and the fonts whose character set is not.
    western_page: bool,
    other_fonts: HashSet<i64>,
    tables: Tables,
    /// The formatting the words were told of last.
    told: Option<Style>,
    /// The list that the paragraph being read is in, and the mark that was read for the next list sign.
    item: Option<Item>,
    own: Option<OwnMark>,
    /// The alignment that the next `\tx` takes.
    tab: TabAlign,
    /// The document's default face (`\deffN`), which `\plain` and the start of the document take.
    default_font: Option<i64>,
}

impl<'a> Walk<'a> {
    fn new(bytes: &'a [u8], at: usize) -> Walk<'a> {
        Walk {
            bytes,
            at,
            out: Out::default(),
            stack: Vec::new(),
            group: Group {
                skip: false,
                fallback: 1,
                font: None,
                fonts: false,
                colors: false,
                starred: false,
                item: false,
                mark: false,
                field: false,
                style: Style::default(),
            },
            passing: 0,
            western_page: true,
            other_fonts: HashSet::new(),
            tables: Tables::default(),
            told: None,
            item: None,
            own: None,
            tab: TabAlign::Left,
            default_font: None,
        }
    }

    /// Walks to the end of the first group, which is the document: what follows it is not part of it. `None` for a code page this does not read, and
    /// `Some(None)` for words that are all white space.
    fn run(mut self) -> Result<Option<Option<Made>>, String> {
        while let Some(&byte) = self.bytes.get(self.at) {
            match byte {
                b'{' => self.open()?,
                b'}' => {
                    if self.close()? {
                        return Ok((!self.out.unreadable).then(|| self.out.words.finish(false)));
                    }
                }
                b'\\' => self.control()?,
                b'\r' | b'\n' | 0 => self.at = self.at.saturating_add(1),
                _ => {
                    self.at = self.at.saturating_add(1);
                    self.byte(byte)?;
                }
            }
        }
        Err(broken())
    }

    fn open(&mut self) -> Result<(), String> {
        if self.stack.len() >= MAX_DEPTH {
            return Err(format!("the rich text nests more than {MAX_DEPTH} groups deep"));
        }
        self.stack.push(self.group);
        self.passing = 0;
        self.at = self.at.saturating_add(1);
        Ok(())
    }

    /// Ends a group → whether it was the document's.
    fn close(&mut self) -> Result<bool, String> {
        self.group = self.stack.pop().ok_or_else(broken)?;
        self.passing = 0;
        self.at = self.at.saturating_add(1);
        Ok(self.stack.is_empty())
    }

    /// Whether one more character of a `\uN` fallback was passed over.
    fn passed(&mut self) -> bool {
        let passing = self.passing > 0;
        self.passing = self.passing.saturating_sub(1);
        passing
    }

    /// A byte of the document's text, or of a table.
    fn byte(&mut self, byte: u8) -> Result<(), String> {
        if self.passed() {
            return Ok(());
        }
        if self.in_table() {
            self.table_byte(byte);
            return Ok(());
        }
        if self.group.mark {
            self.sign(text::windows_1252(byte));
            return Ok(());
        }
        if self.group.skip {
            // A field that holds an address: its words stand, the address does not.
            if self.group.field && byte == b'H' && self.bytes.get(self.at.saturating_sub(1)..).is_some_and(|rest| rest.starts_with(b"HYPERLINK")) {
                self.out.words.leave_out();
            }
            return Ok(());
        }
        // A symbol face draws its own marks at codes that mean letters elsewhere.
        if byte > b' ' && self.in_symbol_face() {
            return self.emit_symbol(byte);
        }
        if byte.is_ascii() {
            return self.emit(char::from(byte));
        }
        let other_font = self.group.font.is_some_and(|f| self.other_fonts.contains(&f));
        if self.western_page && !other_font {
            self.emit(text::windows_1252(byte))
        } else {
            self.out.unreadable = true;
            Ok(())
        }
    }

    /// Whether the group is the font or the color table and not a destination inside it that says nothing of it.
    fn in_table(&self) -> bool {
        (self.group.fonts || self.group.colors) && !self.group.starred
    }

    /// A byte of the font table (a face's name) or of the color table (the `;` that ends a color).
    fn table_byte(&mut self, byte: u8) {
        if self.group.fonts {
            if let Some(font) = self.group.font {
                self.tables.name_char(font, text::windows_1252(byte));
            }
        } else if byte == b';' {
            self.tables.color_end();
        }
    }

    fn in_symbol_face(&self) -> bool {
        self.group.font.is_some_and(|font| self.tables.is_symbol(font))
    }

    /// A character of the words, with the formatting in force told of first where it changed.
    fn emit(&mut self, c: char) -> Result<(), String> {
        self.emit_as(c, self.group.style)
    }

    /// The character of the code `code` of a symbol face: in a list's sign the mark it draws, with no face of its own.
    fn emit_symbol(&mut self, code: u8) -> Result<(), String> {
        if self.group.item { self.emit_as(sign_character(code), self.group.style.without_face()) } else { self.emit(symbol_character(code)) }
    }

    fn emit_as(&mut self, c: char, style: Style) -> Result<(), String> {
        if !style.shows() {
            return Ok(());
        }
        if self.told != Some(style) {
            self.out.words.run(style.run_format(&self.tables));
            let paragraph = self.paragraph_format(style);
            self.out.words.paragraph(paragraph);
            self.told = Some(style);
        }
        self.out.character(c)?;
        // The next paragraph is in no list until its sign says so.
        if c == '\n' && self.item.take().is_some() {
            self.told = None;
        }
        Ok(())
    }

    /// The paragraph format of `style`, with what the list sign of the paragraph says.
    fn paragraph_format(&self, style: Style) -> TextFormat {
        let mut format = style.paragraph_format();
        if let Some(item) = &self.item {
            item.apply(&mut format);
        }
        format
    }

    /// A character of DiaCraft's own mark: the sign of the person's own.
    fn sign(&mut self, c: char) {
        if let Some(own) = self.own.as_mut() {
            own.push_sign(c);
        }
    }

    /// The paragraph being read is in a list, marked as DiaCraft's own copy said or by the sign that follows.
    fn start_item(&mut self) {
        let item = self.own.take().map_or(Item::Signed, Item::Own);
        // The words of DiaCraft's own sign are the mark itself, not words.
        self.group.skip |= matches!(item, Item::Own(_));
        self.group.item = true;
        self.item = Some(item);
        self.told = None;
    }

    /// A control word or a control symbol, from its backslash.
    fn control(&mut self) -> Result<(), String> {
        let next = *self.bytes.get(self.at.saturating_add(1)).ok_or_else(broken)?;
        if next.is_ascii_alphabetic() {
            let (word, end) = word_at(self.bytes, self.at.saturating_add(1));
            self.at = end;
            return self.word(&word);
        }
        self.at = self.at.saturating_add(2);
        self.symbol(next)
    }

    fn word(&mut self, word: &Word<'_>) -> Result<(), String> {
        if word.name == "bin" {
            // Raw bytes follow: passed over, whatever they hold.
            let n = usize::try_from(word.number.unwrap_or(0).max(0)).unwrap_or(usize::MAX);
            self.at = self.at.saturating_add(n).min(self.bytes.len());
            return Ok(());
        }
        if self.passed() {
            return Ok(());
        }
        self.note(word);
        if self.in_table() {
            self.table_word(word);
            return Ok(());
        }
        if self.group.mark {
            self.mark_word(word);
            return Ok(());
        }
        if self.group.skip {
            return Ok(());
        }
        if word.name == "deff" {
            self.default_font = word.number;
            self.group.font = word.number;
            self.group.style.word("f", word.number);
            return Ok(());
        }
        if word.name == "plain" {
            self.group.font = self.default_font;
            self.group.style.word("plain", None);
            self.group.style.word("f", self.default_font);
            return Ok(());
        }
        if word.name == "u" {
            return self.unicode(word);
        }
        if self.tab_word(word) {
            return Ok(());
        }
        match symbol(word.name) {
            Some(c) => self.emit(c),
            None => {
                self.group.style.word(word.name, word.number);
                Ok(())
            }
        }
    }

    /// A control word of DiaCraft's own mark.
    fn mark_word(&mut self, word: &Word<'_>) {
        if word.name == "u" {
            if let Some(c) = self.unit_of(word) {
                self.sign(c);
            }
        } else if let Some(own) = self.own.as_mut() {
            own.word(word.name, word.number);
        }
    }

    /// Takes a word of the tab stops → whether it was one.
    fn tab_word(&mut self, word: &Word<'_>) -> bool {
        match word.name {
            "tqc" => self.tab = TabAlign::Center,
            "tqr" => self.tab = TabAlign::Right,
            "tqdec" => self.tab = TabAlign::Decimal,
            "tx" => {
                #[expect(clippy::cast_precision_loss, reason = "a number of rich text has at most ten digits, exact in f64")]
                let inches = word.number.unwrap_or(0) as f64 / 1_440.0;
                self.out.words.tab_stop(inches, std::mem::replace(&mut self.tab, TabAlign::Left));
            }
            _ => return false,
        }
        true
    }

    /// The UTF-16 unit of `\uN`, after which its fallback characters pass.
    fn unit_of(&mut self, word: &Word<'_>) -> Option<char> {
        let value = word.number.unwrap_or(0);
        let value = if value < 0 { value.saturating_add(65_536) } else { value };
        self.passing = self.group.fallback;
        self.out.unit(u16::try_from(value).unwrap_or(0xFFFD))
    }

    fn unicode(&mut self, word: &Word<'_>) -> Result<(), String> {
        let Some(c) = self.unit_of(word) else { return Ok(()) };
        // A symbol face's characters stand in the private-use area, at their codes.
        if self.in_symbol_face()
            && let Ok(code) = u8::try_from(u32::from(c).wrapping_sub(0xF000))
        {
            return self.emit_symbol(code);
        }
        // A sign with no character of Unicode is a dot.
        if self.group.item && ('\u{E000}'..='\u{F8FF}').contains(&c) {
            return self.emit_as(sign_character(0), self.group.style.without_face());
        }
        self.emit(c)
    }

    /// A control word of the font or the color table.
    fn table_word(&mut self, word: &Word<'_>) {
        if self.group.colors {
            self.tables.color_part(word.name, word.number.unwrap_or(0));
        } else if word.name == "u"
            && let Some(c) = self.unit_of(word)
            && let Some(font) = self.group.font
        {
            self.tables.name_char(font, c);
        }
    }

    /// Takes in what a word says of destinations, fallbacks, code pages and fonts.
    fn note(&mut self, word: &Word<'_>) {
        // A picture or an object of the document's own, not one inside what is skipped already. `{\*\shppict ...}`, the picture for newer readers, is in a
        // group that this reader skips, so it counts where the group round it is read.
        let newer = word.name == "shppict" && self.group.starred && self.stack.last().is_some_and(|round| !round.skip);
        if newer || (!self.group.skip && matches!(word.name, "pict" | "object")) {
            // One that is hidden with its words draws nothing, and leaves no blank.
            if self.group.style.shows() {
                self.out.words.leave_out_picture();
            } else {
                self.out.words.leave_out();
            }
        }
        if DESTINATIONS.contains(&word.name) {
            self.group.skip = true;
        }
        match word.name {
            "diacraftmark" => {
                self.group.mark = true;
                self.own = Some(OwnMark::default());
            }
            "listtext" | "pntext" if !self.group.skip => self.start_item(),
            "fldinst" => self.group.field = true,
            "pard" => self.tab = TabAlign::Left,
            "colortbl" => self.group.colors = true,
            "falt" => self.group.starred = true,
            "uc" => self.group.fallback = usize::try_from(word.number.unwrap_or(1).clamp(0, 16)).unwrap_or(1),
            "ansicpg" => self.western_page = word.number == Some(1252),
            "fonttbl" => self.group.fonts = true,
            "f" => self.group.font = word.number,
            // The character sets 0 (ANSI) and 1 (the default) are the document's code page.
            "fcharset" if self.group.fonts => {
                if let (Some(font), Some(charset)) = (self.group.font, word.number) {
                    self.tables.charset(font, charset);
                }
                if !matches!(word.number, Some(0 | 1)) && self.other_fonts.len() < MAX_FONTS {
                    self.other_fonts.extend(self.group.font);
                }
            }
            _ => {}
        }
    }

    fn symbol(&mut self, symbol: u8) -> Result<(), String> {
        if symbol == b'*' {
            self.group.skip = true;
            self.group.starred = true;
            return Ok(());
        }
        if symbol == b'\'' {
            let value = hex(self.bytes.get(self.at)).zip(hex(self.bytes.get(self.at.saturating_add(1))));
            let (high, low) = value.ok_or_else(broken)?;
            self.at = self.at.saturating_add(2);
            return self.byte(high << 4 | low);
        }
        if self.passed() {
            return Ok(());
        }
        if self.group.mark {
            if matches!(symbol, b'\\' | b'{' | b'}') {
                self.sign(char::from(symbol));
            }
            return Ok(());
        }
        if self.group.skip {
            return Ok(());
        }
        match symbol {
            b'\\' | b'{' | b'}' => self.emit(char::from(symbol)),
            b'~' => self.emit('\u{00A0}'),
            b'_' => self.emit('\u{2011}'),
            b'\r' | b'\n' => self.emit('\n'),
            _ => Ok(()),
        }
    }
}

/// The characters a control word stands for.
fn symbol(word: &str) -> Option<char> {
    Some(match word {
        "par" | "line" | "sect" | "page" | "row" => '\n',
        "tab" | "cell" => '\t',
        "emdash" => '\u{2014}',
        "endash" => '\u{2013}',
        "lquote" => '\u{2018}',
        "rquote" => '\u{2019}',
        "ldblquote" => '\u{201C}',
        "rdblquote" => '\u{201D}',
        "bullet" => '\u{2022}',
        "emspace" => '\u{2003}',
        "enspace" => '\u{2002}',
        "qmspace" => '\u{2005}',
        _ => return None,
    })
}

/// The word that starts at `from` (the byte after the backslash) and the byte after it and its space.
fn word_at(bytes: &[u8], from: usize) -> (Word<'_>, usize) {
    let len = bytes.get(from..).unwrap_or_default().iter().take(MAX_WORD).take_while(|b| b.is_ascii_alphabetic()).count();
    let name = std::str::from_utf8(bytes.get(from..from.saturating_add(len)).unwrap_or_default()).unwrap_or_default();
    let mut end = from.saturating_add(len);
    let negative = bytes.get(end) == Some(&b'-');
    let digits_from = end.saturating_add(usize::from(negative));
    let digits = bytes.get(digits_from..).unwrap_or_default().iter().take(MAX_DIGITS).take_while(|b| b.is_ascii_digit()).count();
    let number = (digits > 0).then(|| {
        let digits = bytes.get(digits_from..digits_from.saturating_add(digits)).unwrap_or_default();
        let value = std::str::from_utf8(digits).ok().and_then(|d| d.parse::<i64>().ok()).unwrap_or(0);
        if negative { -value } else { value }
    });
    if digits > 0 {
        end = digits_from.saturating_add(digits);
    }
    if bytes.get(end) == Some(&b' ') {
        end = end.saturating_add(1);
    }
    (Word { name, number }, end)
}

fn hex(byte: Option<&u8>) -> Option<u8> {
    byte.and_then(|b| char::from(*b).to_digit(16)).and_then(|d| u8::try_from(d).ok())
}

fn broken() -> String {
    "the rich text on the clipboard is broken".to_owned()
}

pub(in crate::io::external) fn read(bytes: &[u8]) -> Result<Read, String> {
    match plain(bytes)? {
        Some(Some(made)) => Ok(words_read(made)),
        Some(None) => Ok(Read::Nothing(None)),
        None => Ok(Read::Nothing(Some("the rich text is in a code page this build does not read".to_owned()))),
    }
}

/// The words of the RTF document in `bytes`, as [`Walk::run`] gives them.
fn plain(bytes: &[u8]) -> Result<Option<Option<Made>>, String> {
    let start = bytes.iter().position(|b| !b.is_ascii_whitespace() && !matches!(b, 0xEF | 0xBB | 0xBF)).ok_or_else(broken)?;
    if !bytes.get(start..).is_some_and(|b| b.starts_with(b"{\\rtf")) {
        return Err(broken());
    }
    Walk::new(bytes, start).run()
}
