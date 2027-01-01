//! A width formula that reads the page's scale follows a drop, whatever the letter case of `ThePage`.

use diacraft_testkit::package::shape;

use super::{assert_near, at_scale, drop_at, master, world};
use crate::check_session;
use crate::draw::shapes::edit::{doc, id_of, num};
use crate::stencil::store::stencil_open::{LOOK, box_cells};

/// A width formula that reads the page's scale in any letter case is worked out again on a page of another scale.
#[test]
fn a_width_formula_that_names_the_page_in_any_letter_case_follows_the_page_scale() {
    for page in ["ThePage!", "thepage!", "THEPAGE!"] {
        let formula = format!("{page}DrawingScale/{page}PageScale*1 in");
        let inner = box_cells(1.0, 1.0).replacen(r#"<Cell N="Width" V="1"/>"#, &format!(r#"<Cell N="Width" V="1" F="{formula}"/>"#), 1);
        let scaled = master(1, "Scaled", &at_scale(1.0, 1.0), &shape(5, &format!("{LOOK}{inner}")));
        let (mut s, _dir) = world((1.0, 2.0), vec![scaled]);
        let r = drop_at(&mut s, "Scaled", (4.0, 4.0));
        assert_near(&format!("Width with {page}"), num(doc(&s), id_of(&r), "Width"), 2.0);
        assert_eq!(check_session(&s), Ok(()), "{page}");
    }
}
