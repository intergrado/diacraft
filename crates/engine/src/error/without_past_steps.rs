//! What a caller that answers a failed command in its own words reads of an error that has more to say than its words.

use super::EngineError;

impl EngineError {
    /// This error as every caller but a preview and a program answers it: [`EngineError::PastSteps`] and [`EngineError::FlowForbidden`] are the [`EngineError::Failed`] of the same words. A
    /// caller that answers `Failed` in its own words reads the error through this.
    pub fn without_past_steps(self) -> EngineError {
        match self {
            EngineError::PastSteps { cmd, msg } | EngineError::FlowForbidden { cmd, msg, .. } => EngineError::Failed { cmd, msg },
            other => other,
        }
    }
}
