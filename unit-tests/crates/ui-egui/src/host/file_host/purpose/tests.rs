//! The headings of the name card are texts of the lookup.

use super::*;

#[test]
fn the_heading_of_every_name_card_is_looked_up() {
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("pseudo").expect("a debug build has the pseudo language"));
    let all = [Purpose::Save, Purpose::SaveStencil, Purpose::Export, Purpose::PrintPdf, Purpose::SimulationResults];
    for purpose in all {
        assert!(purpose.heading().starts_with('⟦'), "{purpose:?}: {}", purpose.heading());
    }
}
