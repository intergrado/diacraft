//! What a print job did, and the words that tell how it ended.

use std::sync::mpsc::TryRecvError;

use diacraft_engine::shown;
use diacraft_i18n::{filled, reason, tl, tn};
use egui::Context;
use serde_json::Value;

use super::sentence;
use crate::app::DiacraftApp;

/// What a job did.
#[derive(Debug, Default)]
pub(super) struct Sent {
    pub(super) sheets: usize,
    pub(super) jobs: usize,
    pub(super) receipts: Vec<String>,
    /// How many kinds of thing the pages left out or drew approximately.
    pub(super) approximated: usize,
}

/// A job that ended before its last sheet: why, and what had gone to the printer before it did.
#[derive(Debug)]
pub(super) struct Stopped {
    pub(super) why: Why,
    pub(super) sent: Sent,
}

/// Why a job ended before its last sheet.
#[derive(Debug)]
pub(super) enum Why {
    Cancelled,
    Failed(String),
}

impl DiacraftApp {
    /// Takes the end of the print job under way, and tells it. A failed print calls off a close that waited for it. Runs before every frame.
    pub(crate) fn advance_print_job(&mut self, ctx: &Context) {
        let Some(running) = &self.ui.print.running else { return };
        let outcome = match running.rx.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => {
                Err(Stopped { why: Why::Failed(tl!("the print stopped without an answer").to_owned()), sent: Sent::default() })
            }
        };
        let (to, pdf, name) = (running.to.clone(), running.pdf.clone(), running.drawing.clone());
        self.ui.print.running = None;
        match outcome {
            Ok(sent) => {
                let text = sent_text(&name, &to, &sent);
                self.opening.banner = None;
                self.ui.print.outcome = Some(text.clone());
                self.set_notice(&text);
                // In the browser the engine wrote the PDF in memory: it is handed to the person now.
                if let Some(pdf) = pdf {
                    self.hand_over(ctx, &pdf, &text, "");
                }
            }
            Err(stopped) => {
                let text = stopped_text(&name, &to, &stopped);
                // Before the failure is told: a close that waited for the print is off, so that the window stays and says why.
                self.call_off_close(text.clone());
                if let Some(pdf) = pdf {
                    self.release_file(&pdf);
                }
                self.ui.print.outcome = Some(text.clone());
                self.opening.banner = Some(text);
            }
        }
        ctx.request_repaint();
    }
}

/// "Sent plan.vsdx to Office: 6 sheets." and, when pages left something out, how many kinds.
pub(super) fn sent_text(name: &str, to: &str, sent: &Sent) -> String {
    let form = match (to.to_ascii_lowercase().ends_with(".pdf"), sent.jobs > 1) {
        (true, false) => tl!("Saved the print of {name} as {to}: {sheets}."),
        (true, true) => tl!("Saved the print of {name} as {to}: {sheets} in {jobs}."),
        (false, false) => tl!("Sent {name} to {to}: {sheets}."),
        (false, true) => tl!("Sent {name} to {to}: {sheets} in {jobs}."),
    };
    let mut text = filled(form, &[("name", name), ("to", to), ("sheets", &sheets_of(sent.sheets)), ("jobs", &jobs_of(sent.jobs))]);
    let receipts: Vec<&str> = sent.receipts.iter().map(String::as_str).filter(|r| !r.trim().is_empty()).collect();
    if !receipts.is_empty() {
        text.push_str(&format!(" ({})", shown(&receipts.join("; "), 160)));
    }
    let left_out = match sent.approximated {
        0 => return text,
        1 => tl!("One kind of thing on the pages was left out or drawn approximately.").to_owned(),
        n => tn!(
            u64::try_from(n).unwrap_or(u64::MAX),
            "{n} kind of thing on the pages was left out or drawn approximately.",
            "{n} kinds of things on the pages were left out or drawn approximately."
        ),
    };
    text.push(' ');
    text.push_str(&left_out);
    text
}

/// The words of a job that ended before its last sheet. A job that had gone to the printer when the rest stopped says so, with how many sheets are with it: a person told that
/// nothing went would print it again.
pub(super) fn stopped_text(name: &str, to: &str, stopped: &Stopped) -> String {
    let Stopped { why, sent } = stopped;
    let gone = sent.receipts.len();
    let why = match why {
        Why::Cancelled if gone == 0 => tl!("the print was canceled before anything was sent to the printer").to_owned(),
        Why::Cancelled => tl!("the print was canceled").to_owned(),
        Why::Failed(why) => reason(why).into_owned(),
    };
    let why = sentence(&shown(&why, 300));
    if gone == 0 {
        return filled(tl!("{name} was not printed to {to}. {why}"), &[("name", name), ("to", to), ("why", &why)]);
    }
    // i18n: {sheets} is what went to the printer, {gone} of the {jobs} print jobs.
    let form = tl!("Only part of {name} was printed to {to}: {gone} of {jobs} ({sheets}) went to the printer. {why}");
    let (gone, jobs, sheets) = (gone.to_string(), jobs_of(sent.jobs), sheets_of(sent.sheets));
    filled(form, &[("name", name), ("to", to), ("gone", &gone), ("jobs", &jobs), ("sheets", &sheets), ("why", &why)])
}

/// "6 sheets".
fn sheets_of(n: usize) -> String {
    tn!(u64::try_from(n).unwrap_or(u64::MAX), "{n} sheet", "{n} sheets")
}

/// "2 jobs".
fn jobs_of(n: usize) -> String {
    tn!(u64::try_from(n).unwrap_or(u64::MAX), "{n} job", "{n} jobs")
}

/// What `file.print` answered, as what a job did.
pub(super) fn sent_from_command(done: &Value) -> Sent {
    let kinds = done
        .get("skipped")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter(|s| s.get("kind").and_then(Value::as_str).is_some_and(|k| k != "Guide")).count());
    Sent {
        sheets: done.get("sheet_count").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
        jobs: 1,
        receipts: Vec::new(),
        approximated: kinds,
    }
}
