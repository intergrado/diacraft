//! The values a shape keeps of its style for a save, in [`VALUES_ROW`](super::VALUES_ROW) (M-KEEP): the keys of each library, and of each outline
//! draw.io draws itself, and which values may stand there.

use super::{ANNOTATIONS, is_arrow_value};
use crate::model::figures::outlines::own_shape;
use crate::read::decode::trim_js;
use crate::style::keys::parse_flag;
use crate::style::{Key, Ty};

/// The libraries whose shapes keep values in [`VALUES_ROW`](super::VALUES_ROW), by how their names begin, and the keys of the style they keep, in the order a save writes them.
const KEPT_KEYS: [(&str, &[&str]); 3] = [
    (
        "mxgraph.bpmn.",
        &[
            "direction",
            "outline",
            "symbol",
            "bpmnShapeType",
            "taskMarker",
            "gwType",
            "isLoopSub",
            "isLoopStandard",
            "isLoopMultiParallel",
            "isLoopMultiSeq",
            "isLoopComp",
            "isAdHoc",
            "bpmnTransferType",
            "isCollection",
        ],
    ),
    ("mxgraph.c4.", &["direction"]),
    (ANNOTATIONS, &["direction"]),
];

/// The outlines draw.io draws itself, by their whole names, and the keys of the style they keep, as [`KEPT_KEYS`] says them of a library.
const OUTLINE_KEYS: [(&str, &[&str]); 21] = [
    ("cloud", &["perimeter"]),
    ("singleArrow", &["arrowWidth", "arrowSize"]),
    ("doubleArrow", &["arrowWidth", "arrowSize"]),
    ("curlyBracket", &["size"]),
    ("module", &["jettyWidth", "jettyHeight"]),
    ("folder", &["tabWidth", "tabHeight", "tabPosition", "folderSymbol", "rounded", "arcSize", "absoluteArcSize", "boundedLbl", "labelInHeader"]),
    ("cube", &["size", "boundedLbl", "darkOpacity", "darkOpacity2"]),
    // `pointerEvents=0` lets a click in draw.io through the frame to what it holds.
    ("umlFrame", &["width", "height", "pointerEvents"]),
    ("callout", &["size", "position", "position2", "base", "rounded", "arcSize", "perimeter"]),
    (
        "umlLifeline",
        &["size", "participant", "lifelineMirror", "lifelineDashed", "lifelineColor", "rounded", "arcSize", "absoluteArcSize", "perimeter"],
    ),
    ("cylinder", &["boundedLbl", "perimeter"]),
    ("mxgraph.floorplan.wall", &["wallThickness"]),
    ("mxgraph.floorplan.window", &["wallThickness"]),
    ("mxgraph.floorplan.room", &["wallThickness"]),
    ("mxgraph.floorplan.wallCorner", &["wallThickness"]),
    ("mxgraph.floorplan.wallU", &["wallThickness"]),
    ("mxgraph.floorplan.doorLeft", &["wallThickness"]),
    ("mxgraph.floorplan.doorRight", &["wallThickness"]),
    ("mxgraph.floorplan.doorDouble", &["wallThickness"]),
    ("mxgraph.floorplan.stairs", &["wallThickness"]),
    ("mxgraph.mockup.forms.rrect", &["rSize"]),
];

/// The most bytes of a kept value: far more than the longest of draw.io's words for these keys.
const MOST_VALUE_BYTES: usize = 40;

/// The most bytes of a kept colour, and of the name of a shape with its library.
const MOST_NAME_BYTES: usize = 120;

/// What the text of a value is held to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// One of the four directions.
    Direction,
    /// A finite number written in digits.
    Number,
    /// `1` or `0`, as the reader takes what the style says.
    Flag,
    /// A word of letters, digits, `_` and `-`.
    Word,
    /// The name of a shape: words joined by dots.
    Name,
    Colour,
}

/// The keys a shape named `shape` keeps, in the order a save writes them; none for a shape of another library. A shape of the table of outlines keeps its line's keys and `perimeter`.
pub(super) fn keys_kept_of(shape: &str) -> impl Iterator<Item = &'static str> + use<> {
    let outline = OUTLINE_KEYS.into_iter().find(|(name, _)| shape == *name);
    let listed: Option<&'static [&'static str]> =
        outline.or_else(|| KEPT_KEYS.into_iter().find(|(begins, _)| shape.starts_with(begins))).map(|(_, keys)| keys);
    let own = own_shape(shape);
    let perimeter: &'static [&'static str] = if own.is_some() { &["perimeter"] } else { &[] };
    listed.unwrap_or_default().iter().chain(own.map(|own| own.keys).unwrap_or_default()).chain(perimeter).copied()
}

/// Whether `value` is one that may stand for a kept key: of the key's [`Form`], and no longer than [`MOST_VALUE_BYTES`], or [`MOST_NAME_BYTES`] for a colour and a name. None can end
/// its pair.
pub(super) fn is_kept_value(key: &str, value: &str) -> bool {
    let (form, short) = (form_of(key), value.len() <= MOST_VALUE_BYTES);
    match form {
        Form::Direction => is_arrow_value(key, value),
        Form::Number => short && is_arrow_value(key, value),
        Form::Flag => matches!(value, "0" | "1"),
        Form::Word => short && is_word(value),
        Form::Name => value.len() <= MOST_NAME_BYTES && value.split('.').all(is_word),
        Form::Colour => value.len() <= MOST_NAME_BYTES && is_colour(value),
    }
}

/// What a shape of the name `shape` keeps of its style, when it is a BPMN or C4 shape or one of the outlines draw.io draws itself: `key=value` for each of its keys that `value`
/// gives a usable value of, joined by `;`. `None` for any other shape, and for one whose style sets none of them.
pub(crate) fn box_values<'s>(shape: &str, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
    // An annotation's `direction=east` is draw.io's own value: it is not kept, and a save does not write it.
    let own = |key: &str, v: &str| shape.starts_with(ANNOTATIONS) && key == "direction" && v == "east";
    let kept: Vec<String> = keys_kept_of(shape)
        .filter_map(|key| {
            value(key)
                .map(|v| as_read(key, v))
                .filter(|v| is_kept_value(key, v) && !own(key, v) && !is_width_of_a_plain_line(key, v))
                .map(|v| format!("{key}={v}"))
        })
        .collect();
    (!kept.is_empty()).then(|| kept.join(";"))
}

/// Whether `value` is draw.io's own width of a line, 1 px. A save writes `strokeWidth` for every shape that has a line, so this one tells nothing and is not kept.
fn is_width_of_a_plain_line(key: &str, value: &str) -> bool {
    key == "strokeWidth" && value.parse::<f64>().is_ok_and(|px| (px - 1.0).abs() < f64::EPSILON)
}

/// The form of the values of the key `name`: what the reader types it as, and for the keys of an outline that the reader does not draw (the two shades of a `cube`, the clicks that a
/// `umlFrame` lets through) what draw.io does.
fn form_of(name: &str) -> Form {
    match name {
        "direction" => Form::Direction,
        "darkOpacity" | "darkOpacity2" => Form::Number,
        "pointerEvents" | "isLoopSub" | "isLoopStandard" | "isLoopMultiParallel" | "isLoopMultiSeq" | "isLoopComp" | "isAdHoc" | "isCollection" => {
            Form::Flag
        }
        "participant" => Form::Name,
        _ => match Key::from_name(name).map(Key::ty) {
            Some(Ty::Num(_)) => Form::Number,
            Some(Ty::Flag(_)) => Form::Flag,
            Some(Ty::Colour) => Form::Colour,
            _ => Form::Word,
        },
    }
}

/// `value`, a style's own for the key `key`, as it is kept: a number without the white space round it, and a flag as the reader takes it (`rounded=1.0` is on).
pub(super) fn as_read<'v>(key: &str, value: &'v str) -> &'v str {
    match form_of(key) {
        Form::Number => trim_js(value),
        Form::Flag => {
            if parse_flag(value) {
                "1"
            } else {
                "0"
            }
        }
        _ => value,
    }
}

/// Whether `value` is a word of letters, digits, `_` and `-`.
fn is_word(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Whether `value` is a colour as draw.io writes one: a word, `#` and hexadecimal digits, `light-dark(…,…)` of two such, or `rgb(…)` or `rgba(…)` of numbers.
fn is_colour(value: &str) -> bool {
    let plain = |value: &str| match value.strip_prefix('#') {
        Some(digits) => matches!(digits.len(), 3 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit()),
        None => is_word(value),
    };
    let numbers = |value: &str| !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit() || b" .,%".contains(&b));
    if let Some(inside) = value.strip_prefix("rgb(").or_else(|| value.strip_prefix("rgba(")).and_then(|rest| rest.strip_suffix(')')) {
        return numbers(inside);
    }
    match value.strip_prefix("light-dark(").and_then(|rest| rest.strip_suffix(')')) {
        Some(pair) => pair.split_once(',').is_some_and(|(light, dark)| plain(light.trim()) && plain(dark.trim())),
        None => plain(value),
    }
}
