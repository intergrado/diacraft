//! The language that an `.odg` states for Asian letters along the chain of a run's styles.
//!
//! A `LangID` is one language, and the reader takes it from the triplet of the letters of a run. A style has no letters, so its cell holds the Latin triplet:
//! what the file states for Asian letters is read here, from what the reader kept of the styles.
//!
//! **The work does not grow with labels times styles.** The kept styles are listed once for a command ([`KeptStyles`]), and the runs of a shape's text are walked
//! once for the shape ([`ShapeAsian`]).

mod kept_styles;
mod said;

pub use kept_styles::KeptStyles;
use said::Said;

use std::collections::HashMap;

use crate::held::stamp::stamp_text_row;
use crate::{OdfDoc, Resolver, SectionKey, Shape, SheetRef, Stamp};

/// The most style sheets that one chain is followed through.
const MAX_CHAIN: usize = 64;

/// The families of the automatic styles of a run, of a paragraph and of a shape, those of `content.xml` first.
const TEXT: [&str; 2] = ["auto:text", "auto-styles:text"];
const PARAGRAPH: [&str; 2] = ["auto:paragraph", "auto-styles:paragraph"];
const GRAPHIC: [&str; 2] = ["auto:graphic", "auto-styles:graphic"];

/// The families of the default styles, in the order in which their text properties count.
const DEFAULTS: [&str; 2] = ["common:paragraph", "common:graphic"];

/// What the styles of one shape of an `.odg` say of Asian letters, worked out once for the shape.
#[derive(Clone, Debug, Default)]
pub(super) struct ShapeAsian {
    /// The language of each `Character` row whose run was read from the file.
    rows: HashMap<u32, Option<String>>,
    /// The language of every other row.
    other: Option<String>,
}

impl ShapeAsian {
    /// Reads the styles of the shape `at`: `None` for a drawing that no `.odg` gave.
    pub(super) fn of(res: &Resolver<'_>, at: &SheetRef, kept: &KeptStyles) -> Option<ShapeAsian> {
        let doc = res.document();
        let odf = &doc.ext.get()?.odf;
        let SheetRef::Shape(at) = at else { return None };
        let shape = doc.shape(at)?;
        let rest = rest_of_chain(res, odf, kept, shape);
        // What the automatic style of a run says, else that of its paragraph, else what stands round the runs.
        let of_names = |run: Option<&str>, paragraph: Option<&str>| {
            let said = run
                .and_then(|name| kept.find(odf, &TEXT, name))
                .and_then(Said::of_element)
                .or_else(|| paragraph.and_then(|name| kept.find(odf, &PARAGRAPH, name)).and_then(Said::of_element));
            said.map_or_else(|| rest.clone(), |said| said.language())
        };
        let text = shape.text.as_deref().and_then(|text| text.ext.get()).map(|data| &data.odf);
        // The names of the automatic styles of each run and of its paragraph, by the stamp of the row that the run was read with.
        let mut names: HashMap<Stamp, (Option<&str>, Option<&str>)> = HashMap::new();
        for paragraph in text.iter().flat_map(|text| &text.paragraphs) {
            for run in &paragraph.runs {
                crate::work::asian_style_step();
                if let Some(stamp) = run.style.stamp {
                    names.entry(stamp).or_insert((run.style.name.as_deref(), paragraph.style.name.as_deref()));
                }
            }
        }
        let first = text.and_then(|text| text.paragraphs.first()).and_then(|paragraph| paragraph.style.name.as_deref());
        let mut rows = HashMap::new();
        for row in shape.sheet.section(&SectionKey::new("Character", None)).into_iter().flat_map(|section| section.rows.iter()) {
            if let Some(ix) = row.ix
                && let Some(&(run, paragraph)) = names.get(&stamp_text_row(row))
            {
                rows.insert(ix, of_names(run, paragraph));
            }
        }
        let other = of_names(None, first);
        Some(ShapeAsian { rows, other })
    }

    /// The language that the styles of the run of `Character` row `row` state for Asian letters, the nearest first: `None` where the file states none, or none
    /// that is Japanese, Chinese or Korean.
    pub(super) fn language(&self, row: u32) -> Option<&str> {
        self.rows.get(&row).unwrap_or(&self.other).as_deref()
    }
}

/// What the styles round the runs of `shape` state: its automatic graphic style, its style sheets, and last the default styles.
fn rest_of_chain(res: &Resolver<'_>, odf: &OdfDoc, kept: &KeptStyles, shape: &Shape) -> Option<String> {
    let graphic = shape.ext.get().and_then(|data| data.odf.style_name.as_deref());
    if let Some(said) = graphic.and_then(|name| kept.find(odf, &GRAPHIC, name)).and_then(Said::of_element) {
        return said.language();
    }
    let mut id = shape.sheet.links.text;
    for _ in 0..MAX_CHAIN {
        let Some(style) = id.filter(|&id| id != 0).and_then(|id| res.style(id)) else { break };
        if let Some(said) = style.ext.get().and_then(|data| Said::of(data.odf.unmapped.iter())) {
            return said.language();
        }
        id = style.sheet.links.text;
    }
    DEFAULTS.iter().find_map(|family| kept.find(odf, &[*family], "").and_then(Said::of_element))?.language()
}

/// A name without its prefix, and without the element that holds it.
fn local(name: &str) -> &str {
    let name = name.rsplit('/').next().unwrap_or(name);
    name.rsplit(':').next().unwrap_or(name)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/lang/odf_asian/tests.rs"]
mod tests;
