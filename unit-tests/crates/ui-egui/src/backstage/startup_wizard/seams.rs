//! What the setup of File > New shows the tests, behind the `test-support` feature.

use std::any::Any;
use std::sync::Arc;

use diacraft_engine::startup_wizard::{Prepared, Progress};
use serde_json::Value;

use super::Body;
use crate::app::DiacraftApp;
use crate::features::org::import::Import;

impl DiacraftApp {
    /// Whether a real File > New operation is running or the setup waits for a file; the user may cancel it before installation.
    pub fn wizard_working(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| setup.job.is_some() || setup.reading.is_some())
    }

    /// Makes the drawing of the open setup with `build` in place of [`Prepared::create`], beside the window's thread as the shipped window does: for a test that holds it back. → whether a
    /// setup is open.
    pub fn set_wizard_builder(
        &mut self,
        build: impl Fn(Value, Arc<Progress>, bool) -> diacraft_engine::Result<Prepared> + Send + Sync + 'static,
    ) -> bool {
        let Some(setup) = &mut self.ui.new_page.wizard else { return false };
        setup.builder = Some(Arc::new(build));
        true
    }

    /// Whether the setup of an organization chart waits for the file chooser of its employee file.
    pub fn choosing_employee_file(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| {
            let body: &dyn Body = setup.body.as_ref();
            let body: &dyn Any = body;
            body.downcast_ref::<Import>().is_some_and(Import::choosing_file)
        })
    }
}
