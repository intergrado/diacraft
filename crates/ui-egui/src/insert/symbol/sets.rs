//! The six sets of the Symbol dialog: a name and the characters.

use diacraft_i18n::nc_;

/// The sets of the dialog: a name, and the characters.
pub const SETS: [(&str, &str); 6] = [
    (nc_!("dialog.symbol", "Common"), "©®™°±×÷µ¶§†‡•…‰′″¿¡«»‹›“”‘’„–—¼½¾¹²³№"),
    (nc_!("dialog.symbol", "Currency"), "$¢£¤¥€₹₩₪₫₴₦"),
    (nc_!("dialog.symbol", "Arrows"), "←↑→↓↔↕⇐⇑⇒⇓⇔↖↗↘↙↩↪↺↻"),
    (nc_!("dialog.symbol", "Math"), "±×÷−∓∞≈≠≡≤≥∑∏√∫∂∆∇∈∉∩∪⊂⊃⊆⊇∧∨¬∀∃∅π"),
    (nc_!("dialog.symbol", "Greek"), "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρστυφχψω"),
    (nc_!("dialog.symbol", "Shapes"), "■□▲△▶▷▼▽◀◁◆◇●○◎"),
];
