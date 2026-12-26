//! What a text keeps of its OpenDocument markup, as a strategy: its paragraphs with their runs and lists, and where its links stand.

use std::sync::Arc;

use diacraft_doc::{OdfLinkPlace, OdfLinks, OdfListLevel, OdfParagraph, OdfRun, OdfText};
use proptest::prelude::*;

use super::{any_u32, kept, odf_text_style, opt_element, opt_stamp, stamp};

pub(super) fn odf_text() -> BoxedStrategy<OdfText> {
    let run = (any_u32(), any_u32(), odf_text_style(), opt_element()).prop_map(|(from, to, style, element)| OdfRun { from, to, style, element });
    let level = (opt_element(), opt_element()).prop_map(|(list, item)| OdfListLevel { list, item });
    let paragraph = (odf_text_style(), opt_stamp(), prop::collection::vec(run, 0..3), opt_element(), prop::collection::vec(level, 0..3))
        .prop_map(|(style, characters, runs, element, levels)| OdfParagraph { style, characters, runs, element, levels });
    (kept(), prop::collection::vec(paragraph, 0..3), links()).prop_map(|(kept, paragraphs, links)| OdfText { kept, paragraphs, links }).boxed()
}

/// A list of places, as often as not none: each names a run or no run, as a file may say.
fn links() -> BoxedStrategy<Option<Arc<OdfLinks>>> {
    let place = (any_u32(), any_u32(), any_u32(), any_u32(), any_u32()).prop_map(|(paragraph, run, at, from, to)| OdfLinkPlace {
        paragraph,
        run,
        at,
        from,
        to,
    });
    let list = (stamp(), any_u32(), prop::collection::vec(place, 0..3))
        .prop_map(|(characters, lost, places)| Some(Arc::new(OdfLinks { characters, lost, places })));
    prop_oneof![1 => Just(None), 1 => list].boxed()
}
