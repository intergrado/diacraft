//! The work of a job to a printer, on its thread: the plan, a PDF for each run of sheets that share a paper, and the service.

use diacraft_engine::doc::Document;
use diacraft_engine::print::{Pages, PrintColor, PrintOptions, PrintOrigin, TextMode, failure_words};

use super::job_end::{Sent, Why};
use super::{PrintCancel, PrintFonts, PrintJob, PrintService, printer_paper};

/// The work of a job to a printer, on its thread: plan, then for each run of sheets that share a paper make the PDF and hand it to the service. `sent` says what has gone to the
/// printer, however the job ends.
#[expect(clippy::too_many_arguments, reason = "what the thread holds of the window, and what it tells of the job")]
pub(super) fn send_to_printer(
    service: &dyn PrintService,
    document: &Document,
    pages: Pages,
    origin: &PrintOrigin,
    job: &PrintJob,
    fonts: PrintFonts,
    cancel: &PrintCancel,
    sent: &mut Sent,
) -> Result<(), Why> {
    let plan = printer_paper::plan(document, pages, origin).map_err(|e| Why::Failed(e.to_string()))?;
    let document = diacraft_engine::print::with_pictures(document, &plan);
    let mut renderer = fonts.renderer();
    let color = if job.grayscale { PrintColor::Grayscale } else { PrintColor::Color };
    let options = PrintOptions { text: TextMode::AsText, title: Some(job.title.clone()), color, ..PrintOptions::default() };
    let runs = plan.runs();
    let split = runs.len() > 1 && job.collate && job.copies > 1;
    let passes = if split { job.copies.max(1) } else { 1 };
    sent.jobs = runs.len().saturating_mul(usize::try_from(passes).unwrap_or(1));
    let mut kinds: Vec<diacraft_render::SkipKind> = Vec::new();
    for pass in 0..passes {
        for run in &runs {
            if cancel.is_cancelled() {
                return Err(Why::Cancelled);
            }
            let printed = diacraft_engine::print::pdf(&mut renderer, &document, &plan, run.first..run.first + run.count, &options)
                .map_err(|e| Why::Failed(failure_words(&e)))?;
            for s in &printed.skipped {
                if s.kind != diacraft_render::SkipKind::Guide && !kinds.contains(&s.kind) {
                    kinds.push(s.kind);
                }
            }
            let piece = PrintJob { paper: Some(run.paper), copies: if split { 1 } else { job.copies }, ..job.clone() };
            let receipt = service.submit(&printed.bytes, &piece, cancel).map_err(Why::Failed)?;
            sent.receipts.push(receipt);
            if pass == 0 {
                sent.sheets += run.count;
            }
        }
    }
    sent.approximated = kinds.len();
    Ok(())
}
