//! The margin of a side of a shape's words that no style of its chain names: LibreOffice's.

/// The margin in inches: none where the chain of the shape `reached` a common graphic style, else 0.25 cm at the left and right (`across`) and
/// 0.125 cm at the top and bottom.
pub(crate) fn unstated_margin(across: bool, reached: bool) -> f64 {
    let centimetres = match (reached, across) {
        (true, _) => 0.0,
        (false, true) => 0.25,
        (false, false) => 0.125,
    };
    centimetres / 2.54
}
