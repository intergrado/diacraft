//! The print job as a close sees it: its name, and letting it go before it writes a PDF or reaches the spooler.

use crate::app::DiacraftApp;

/// The name of the work of a print to a PDF on the page's thread, and of its thread on the desktop.
pub(super) const PRINT_PDF_WORK: &str = "diacraft-print-pdf";

impl DiacraftApp {
    /// The name of the print under way, for the words that wait for its end: the PDF's file, or the drawing sent to a printer.
    pub(crate) fn printing_name(&self) -> Option<&str> {
        let running = self.ui.print.running.as_ref()?;
        Some(if running.pdf.is_some() { running.to.as_str() } else { running.drawing.as_str() })
    }

    /// Ends the print under way before it writes a PDF, and stops a job with a printer, with the hand-over of what was written. → whether it is ended: a write that has begun is not cut off, so it ends by itself.
    pub(crate) fn drop_print(&mut self) -> bool {
        if self.ui.print.running.as_ref().is_some_and(|running| !running.gate.shut()) {
            return false;
        }
        if let Some(running) = &self.ui.print.running {
            running.cancel.cancel();
        }
        // Work that the page's thread has not begun (the browser's) is never begun.
        self.cancel_background(PRINT_PDF_WORK);
        if let Some(running) = self.ui.print.running.take()
            && let Some(pdf) = &running.pdf
        {
            self.release_file(pdf);
        }
        self.forget_deliveries();
        true
    }
}
