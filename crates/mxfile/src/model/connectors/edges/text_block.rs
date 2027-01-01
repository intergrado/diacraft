//! The cells of a connector's text block: the block of its words, the middle of a connector that has no label, and the pins of a label that is not put along the route.

use diacraft_doc::{Cell as DocCell, Cells, Value, round9};

use crate::error::DrawioError;
use crate::model::passes::kit::Forms;
use crate::style::VAlign;

/// The height of a block that is as high as the lines of its words.
const OF_THE_LINES: &str = "TEXTHEIGHT(TheText,TxtWidth)";

/// The block of a connector's words: its pins, its width in inches (0 for the width of the text) and, for a label cell, the height of its box in px.
pub(super) struct Words {
    pub(super) pins: [DocCell; 2],
    pub(super) width: f64,
    pub(super) height: Option<f64>,
    pub(super) align: VAlign,
}

/// The cells of the block of a connector's words, turned by the formula `angle` whose value is the one beside it.
pub(super) fn words(f: &mut Forms<'_>, cells: &mut Cells, words: Words, (angle, value): (&str, f64)) -> Result<(), DrawioError> {
    let [pin_x, pin_y] = words.pins;
    cells.put("TxtPinX", pin_x);
    cells.put("TxtPinY", pin_y);
    let width = words.width;
    cells.put("TxtWidth", if width > 0.0 { DocCell::inches(width) } else { f.length("TEXTWIDTH(TheText)", 0.0)? });
    cells.put("TxtLocPinX", f.length("TxtWidth*0.5", width / 2.0)?);
    // A block with no box of its own is as high as its words: at the top they hang under the line and at the bottom they stand on it, as in a block with no height.
    let centre = match words.align {
        VAlign::Top if words.height.is_none() => "TxtHeight*1",
        VAlign::Bottom if words.height.is_none() => "TxtHeight*0",
        _ => "TxtHeight*0.5",
    };
    cells.put("TxtLocPinY", f.length(centre, words.height.unwrap_or(0.0) / 200.0)?);
    cells.put(
        "TxtHeight",
        match words.height {
            Some(height) => DocCell::inches(height / 100.0),
            None => f.length(OF_THE_LINES, 0.0)?,
        },
    );
    cells.put("TxtAngle", f.formula(angle, value, Some("DEG"))?);
    Ok(())
}

/// The text block of a connector with no label, as `connector.add` makes it: in the middle of the connector, as large as the words that are typed on it, which
/// stand upright on the page. `turn` is that of the connector's group in degrees, and `angle` that of the connector in radians.
pub(super) fn plain(f: &mut Forms<'_>, cells: &mut Cells, width: f64, (turn, angle): (f64, f64)) -> Result<(), DrawioError> {
    for (name, formula, value) in [
        ("TxtPinX", "Width*0.5", width / 2.0),
        ("TxtPinY", "Height*0.5", 0.0),
        ("TxtLocPinX", "TxtWidth*0.5", width / 2.0),
        ("TxtLocPinY", "TxtHeight*0.5", 0.0),
        ("TxtWidth", "TEXTWIDTH(TheText)", width),
        ("TxtHeight", OF_THE_LINES, 0.0),
    ] {
        cells.put(name, f.length(formula, value)?);
    }
    cells.put("TxtAngle", f.formula(&format!("IF(FlipX=FlipY,1,-1)*({turn} deg-Angle)"), turn.to_radians() - angle, Some("DEG"))?);
    Ok(())
}

/// The pins of the label of a connector that stands `off` inches (in the parent's frame, y up) from the middle of the line from its first point to its last: `TxtPinX` and `TxtPinY` as
/// formulas of the connector's size and angle, so that the label follows the ends. `at` is where it stands in the connector's own frame. The formulas are never the creation formulas
/// `Width*0.5` and `Height*0.5`, which the engine takes for a label it may put back on the route.
pub(super) fn midway(f: &mut Forms<'_>, off: (f64, f64), at: (f64, f64)) -> Result<[DocCell; 2], DrawioError> {
    let term = |k: f64, function: &str| {
        let k = round9(k);
        let sign = if k < 0.0 { '-' } else { '+' };
        (k != 0.0).then(|| format!("{sign}{}*{function}(Angle)", Value::number9(k.abs()).text()))
    };
    let (x, y) = (round9(off.0), round9(off.1));
    let (across, up) = if x == 0.0 && y == 0.0 {
        ("Width/2".to_owned(), "Height/2".to_owned())
    } else {
        let across = [term(x, "COS"), term(y, "SIN")].into_iter().flatten().collect::<String>();
        let up = [term(-x, "SIN"), term(y, "COS")].into_iter().flatten().collect::<String>();
        (format!("Width*0.5{across}"), format!("Height*0.5{up}"))
    };
    Ok([f.length(&across, round9(at.0))?, f.length(&up, round9(at.1))?])
}
