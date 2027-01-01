//! Kani proofs of what is counted for the text of a share ([`ShareTexts::items`]) against what a read charges for it ([`bytes_of_a_formula`]).
//!
//! **Not proved here:** that no text of a share is longer than [`LONGEST`], that its parse has no more than four nodes, five below 0, and how many texts a read keeps. The property tests of the
//! budget hold them with the reader itself.

use super::*;

/// **What a read charges for the formulas of a point is never more than what is counted for them**, whatever the lengths and the nodes of the two texts, kept or not, and either below 0 or not. A
/// read pays for both at once.
#[kani::proof]
fn the_texts_of_a_point_cost_a_read_no_more_than_is_counted() {
    let mut bytes = 0;
    let mut counted = 0;
    let mut longest = true;
    for _ in 0..2 {
        let (length, nodes, kept, below_zero): (usize, usize, bool, bool) = (kani::any(), kani::any(), kani::any(), kani::any());
        // The longest text there is, and the nodes of `-Width*0.25`: a sign, a product, a name and a number, and one over.
        kani::assume(length <= LONGEST);
        kani::assume(nodes <= if below_zero { 5 } else { 4 });
        bytes += bytes_of_a_formula(length, nodes, kept);
        counted += if below_zero { NEW_BELOW_ZERO } else { NEW };
        longest &= (length == LONGEST) & kept & below_zero & (nodes == 5);
    }
    let charged = bytes.div_ceil(ITEM_BYTES);
    assert!(charged <= counted);
    kani::cover!(longest & (charged + 1 >= counted), "two of the longest texts, and next to nothing over");
    kani::cover!(charged == 0, "two texts of nothing");
}
