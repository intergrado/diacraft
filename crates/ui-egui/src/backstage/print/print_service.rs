//! The system's printing, as the desktop app supplies it.

use super::{PrintCancel, PrintJob, PrinterInfo};

/// The system's printing, as the desktop app supplies it. Its calls block, and the window calls them on a thread of its own.
pub trait PrintService: Send + Sync {
    /// The printers the system knows, with the default marked.
    fn printers(&self) -> Vec<PrinterInfo>;

    /// The density of the default printer in pixels to the inch, where its driver says one.
    fn resolution(&self) -> Option<f64> {
        None
    }

    /// Sends `pdf` (a page for each sheet, all of one paper) as `job`. Gives the spooler's message, or the words of why it did not.
    fn submit(&self, pdf: &[u8], job: &PrintJob, cancel: &PrintCancel) -> Result<String, String>;
}
