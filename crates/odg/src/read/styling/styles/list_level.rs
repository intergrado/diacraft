//! A level of a `text:list-style`: what its elements say of the bullet, and how its label is placed.

use crate::ext::names::BULLET_NUMBER_ATTR;
use crate::read::Reader;
use crate::read::values::label_widths::{Mode, Widths, by_widths, mode_of};
use crate::read::values::names::{Names, Ns};
use crate::read::values::units::{self, Length};
use diacraft_container::xml::El;

/// The three attributes of `style:list-level-properties` that place a label by widths, in the order of [`Placing::widths`].
const WIDTHS: [&str; 3] = ["space-before", "min-label-width", "min-label-distance"];

/// A level of a `text:list-style`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ListLevel {
    pub level: u32,
    /// The bullet character, for a bullet level; `None` for a numbered or image level.
    pub bullet: Option<String>,
    pub numbered: bool,
    pub font_name: Option<String>,
    /// The family, cut of white space and quotes at its ends when the level is read, so that no run or list item cuts it again.
    pub font_family: Option<String>,
    pub font_size: Option<String>,
    /// What `font_size` reads as, when it is a length: read once, with the level.
    pub font_size_length: Option<Length>,
    /// What `font_size` reads as, when it is a percentage.
    pub font_size_percent: Option<f64>,
    /// The level states `text:bullet-relative-size`.
    pub relative_size: bool,
    /// DiaCraft says that the mark of the level is a `Bullet` number (`BULLET_NUMBER_ATTR`).
    pub number_said: bool,
    pub placing: Placing,
}

/// What a level says of where its label and its words are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Placing {
    /// The level has a `style:list-level-properties`.
    pub properties: bool,
    pub mode: Mode,
    /// `text:space-before`, `text:min-label-width` and `text:min-label-distance`.
    pub widths: [Option<Length>; 3],
    /// The level holds a `style:list-level-label-alignment`, whose margin and indent are the two that follow.
    pub aligned: bool,
    pub margin_left: Option<Length>,
    pub text_indent: Option<Length>,
    /// Its list style has this level and no other.
    pub alone: bool,
}

impl ListLevel {
    /// The level that the element `el` is, a bullet's or a number's (`numbered`), with what its children say.
    pub(crate) fn read<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, numbered: bool) -> ListLevel {
        let a = names.attrs(el);
        r.saw_attrs(a.len());
        let mut level = ListLevel {
            level: a.peek(Ns::Text, "level").and_then(units::integer).and_then(|n| u32::try_from(n).ok()).unwrap_or(1),
            bullet: (!numbered).then(|| a.peek(Ns::Text, "bullet-char").map(str::to_owned)).flatten(),
            numbered,
            relative_size: a.peek(Ns::Text, "bullet-relative-size").is_some(),
            ..ListLevel::default()
        };
        level.read_children(r, names, el);
        level
    }

    /// The widths that place the level's label, and the unit that the first of them is written in, when the level is placed by widths.
    pub(crate) fn widths(&self) -> Option<(Widths, Option<&'static str>)> {
        let placing = &self.placing;
        let stated = placing.widths.iter().any(Option::is_some);
        if !by_widths(placing.mode, stated, placing.aligned, placing.alone && !placing.properties) {
            return None;
        }
        let [space, width, distance] = placing.widths.map(|length| length.map_or(0.0, |length| length.inches));
        let unit = placing.widths.iter().flatten().next().map_or(Some("CM"), |length| length.unit.word());
        Some((Widths { space, width, distance }, unit))
    }

    /// The level's text properties (face and size) and its place.
    fn read_children<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) {
        for child in el.elements() {
            r.saw_element();
            let mark = names.enter(child);
            match names.element(child) {
                (Ns::Style, "text-properties") => self.read_text(r, names, child),
                (Ns::Style, "list-level-properties") => self.read_place(r, names, child),
                _ => r.keep("list_level_child"),
            }
            names.leave(mark);
        }
    }

    fn read_text<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) {
        let a = names.attrs(el);
        r.saw_attrs(a.len());
        self.number_said = a.peek(Ns::Diacraft, BULLET_NUMBER_ATTR) == Some("true");
        self.font_name = a.peek(Ns::Style, "font-name").map(str::to_owned);
        // The family is cut of white space and quotes here, once, and the size read here, once: a list item shows them cut and read.
        self.font_family = a.peek(Ns::Fo, "font-family").map(|f| f.trim().trim_matches(|c| c == '\'' || c == '"').to_owned());
        self.font_size = a.peek(Ns::Fo, "font-size").map(str::to_owned);
        if let Some(size) = self.font_size.as_deref() {
            r.value_parses(1);
            self.font_size_length = units::length(size);
            self.font_size_percent = units::percent(size);
        }
    }

    fn read_place<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) {
        let a = names.attrs(el);
        r.saw_attrs(a.len());
        self.placing.properties = true;
        self.placing.mode = mode_of(a.peek(Ns::Text, "list-level-position-and-space-mode"));
        self.placing.widths = WIDTHS.map(|local| a.peek(Ns::Text, local).and_then(units::length));
        for inner in el.elements() {
            r.saw_element();
            let mark = names.enter(inner);
            if names.is(inner, Ns::Style, "list-level-label-alignment") {
                let a = names.attrs(inner);
                r.saw_attrs(a.len());
                self.placing.aligned = true;
                self.placing.margin_left = a.peek(Ns::Fo, "margin-left").and_then(units::length);
                self.placing.text_indent = a.peek(Ns::Fo, "text-indent").and_then(units::length);
            }
            names.leave(mark);
        }
    }
}

/// The level numbered `number` in a list style's `levels`, which are sorted by number (`StyleSet::add_list_style`): the first written of
/// that number. A binary search, so that a list style of any number of levels costs a list the logarithm of them and not all of them; the
/// most levels it can visit (`levels.len()` has this many bits) are counted before it searches.
pub(crate) fn list_level<'s>(r: &mut Reader, levels: &'s [ListLevel], number: u32) -> Option<&'s ListLevel> {
    r.list_levels(levels.len().checked_ilog2().map_or(0, |bits| u64::from(bits) + 1));
    let at = levels.partition_point(|l| l.level < number);
    levels.get(at).filter(|l| l.level == number)
}
