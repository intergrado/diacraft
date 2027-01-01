//! What of a shape to be drawn anew stays as it is: its size, its connection points, and its data, menu, locks, handles and text block.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Resolved, Resolver, ShapeRef, SheetRef, Text, TextPart};
use diacraft_engine::draw::worked::Worked;

const MM_PER_INCH: f64 = 25.4;

/// The sections whose rows are Shape Data, menu rows and handles.
const ROW_SECTIONS: [(&str, &str); 3] = [("data", "Property"), ("menu", "Actions"), ("handle", "Control")];

const LOCKS: [&str; 27] = [
    "LockAspect",
    "LockBegin",
    "LockCalcWH",
    "LockCrop",
    "LockCustProp",
    "LockDelete",
    "LockEnd",
    "LockFormat",
    "LockFromGroupFormat",
    "LockGroup",
    "LockHeight",
    "LockMoveX",
    "LockMoveY",
    "LockReplace",
    "LockRotate",
    "LockSelect",
    "LockTextEdit",
    "LockThemeColors",
    "LockThemeConnectors",
    "LockThemeEffects",
    "LockThemeFonts",
    "LockThemeIndex",
    "LockVariation",
    "LockVtxEdit",
    "LockWidth",
    "LockNoSelect",
    "LockPreview",
];

const TEXT_BLOCK: [&str; 16] = [
    "TxtPinX",
    "TxtPinY",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtAngle",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
    "TextDirection",
    "TextBkgnd",
    "DefaultTabStop",
    "HideText",
];

/// What stays of a shape. Lengths are millimetres.
pub(super) struct Facts {
    size: (f64, f64),
    points: Vec<(f64, f64)>,
    /// The words behind the hash: one line for each data row, menu row, lock, handle and cell of the text block, and the text.
    words: Vec<String>,
}

impl Facts {
    /// Reads the facts of the shape at `at`, the master's own shape of a drop.
    pub(super) fn read(doc: &Document, at: &ShapeRef) -> Facts {
        let res = Resolver::new(doc);
        let worked = Worked::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        let mm = |addr: CellAddr| worked.number_at(&res, &sheet, &addr).unwrap_or(0.0) * MM_PER_INCH;
        let size = (mm(CellAddr::direct("Width")), mm(CellAddr::direct("Height")));
        let mut points = Vec::new();
        for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
            for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
                let at = |name| mm(CellAddr::in_row("Connection", key.ix, row.key.clone(), name));
                points.push((at("X"), at("Y")));
            }
        }
        let mut words = Vec::new();
        for (word, section) in ROW_SECTIONS {
            for key in res.effective_sections(&sheet, section).unwrap_or_default() {
                for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
                    let cells: Vec<String> = row.cells.iter().map(|(name, found)| format!("{}={}", name.as_str(), written(found))).collect();
                    words.push(format!("{word} {:?} {} {}", row.key, row.row_type.as_deref().unwrap_or("-"), cells.join(" ")));
                }
            }
        }
        for (word, names) in [("lock", LOCKS.as_slice()), ("text", TEXT_BLOCK.as_slice())] {
            for name in names {
                if let Some(found) = res.resolve(&sheet, &CellAddr::direct(name)) {
                    let text = written(&found);
                    if !(word == "lock" && text == "0") && text != "-" {
                        words.push(format!("{word} {name}={text}"));
                    }
                }
            }
        }
        // The instance of a group shows its master's words until some are written on it.
        let of_master = |master: u32| doc.master(master).and_then(|master| master.shapes.get(0)).and_then(|shape| shape.text.as_ref());
        if let Some(text) = res.shape(at).and_then(|shape| shape.text.as_ref().or_else(|| shape.master.and_then(of_master))) {
            words.push(format!("text {:?}", characters(text)));
        }
        Facts { size, points, words }
    }

    /// The line of `facts.tsv` for the master `name` of `stencil`.
    pub(super) fn line(&self, stencil: &str, name: &str) -> String {
        let points: Vec<String> = self.points.iter().map(|(x, y)| format!("{},{}", tidy(*x), tidy(*y))).collect();
        let points = if points.is_empty() { "-".to_owned() } else { points.join(";") };
        format!("{stencil}\t{name}\t{}\t{}\t{points}\t{:08x}", tidy(self.size.0), tidy(self.size.1), hash(self.words.join("\n").as_bytes()))
    }

    pub(super) fn words(&self) -> String {
        self.words.join("\n")
    }
}

/// The characters and field texts of `text`, without the marks of its rows.
fn characters(text: &Text) -> String {
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => Some(chars.as_ref()),
            _ => None,
        })
        .collect()
}

/// FNV-1a of 32 bits.
pub(super) fn hash(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5_u32, |held, byte| (held ^ u32::from(*byte)).wrapping_mul(0x0100_0193))
}

/// A length to a hundredth of a millimetre, with no `-0.00`.
fn tidy(length: f64) -> String {
    let text = format!("{length:.2}");
    if text == "-0.00" { "0.00".to_owned() } else { text }
}

/// The formula of a cell, with the shapes it names left unnumbered (a drawing's members may be numbered anew), else the value.
fn written(found: &Resolved<'_>) -> String {
    match found.formula.cell.map(|c| &c.formula) {
        Some(FormulaSlot::Local(formula)) => unnumbered(&formula.source),
        _ => found.value.cell.and_then(|c| c.value.as_ref()).map_or_else(|| "-".to_owned(), |v| v.text().to_owned()),
    }
}

/// `source` with every `Sheet.N!` written `Sheet.*!`.
fn unnumbered(source: &str) -> String {
    let mut parts = source.split("Sheet.");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str("Sheet.*");
        out.push_str(part.trim_start_matches(|c: char| c.is_ascii_digit()));
    }
    out
}
