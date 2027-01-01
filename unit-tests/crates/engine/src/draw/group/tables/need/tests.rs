use std::sync::Arc;

use diacraft_text::{CharFormat, Laid, Line, ParaFormat, Run};
use kurbo::Size;

use super::*;

const PARAGRAPHS: usize = 2_000;

fn line(at: usize) -> Line {
    let start = at.saturating_mul(2);
    Line {
        paragraph: at,
        chars: start..start.saturating_add(1),
        baseline: 0.0,
        top: 0.0,
        bottom: 0.0,
        height: 0.0,
        x: 0.0,
        width: 0.0,
        rtl: false,
        hyphenated: false,
        vertical: false,
        runs: Vec::new(),
        decorations: Vec::new(),
        bullet: None,
    }
}

fn paragraph(at: usize) -> Run {
    let para = ParaFormat { sp_after: at as f64, ..ParaFormat::default() };
    Run::new("a\n", Arc::new(CharFormat::default()), Arc::new(para))
}

#[test]
fn a_cell_of_many_paragraphs_looks_at_each_run_once() {
    let runs: Vec<Run> = (0..PARAGRAPHS).map(paragraph).collect();
    let lines: Vec<Line> = (0..PARAGRAPHS).map(line).collect();
    let laid = Laid {
        lines,
        size: Size::new(0.0, 0.0),
        reach: 0.0,
        behind: 0.0,
        drawn_reach: 0.0,
        overflow: false,
        lack: 0.0,
        background: None,
        notes: Vec::new(),
    };
    crate::tally::draw::reset();
    let formats = paragraph_formats(&runs, &laid);
    assert_eq!(formats.len(), PARAGRAPHS);
    let looked = crate::tally::draw::runs_looked_at();
    assert!(looked <= PARAGRAPHS * 2, "a cell of {PARAGRAPHS} paragraphs looked at {looked} runs");
}
