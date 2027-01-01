//! The law of there and back: a drawing whose save leaves nothing out is the same drawing when its BPMN file is opened, and a second save
//! gives the same bytes. The comparison reads both drawings by the public queries and the cells of their sheets, says by name what differs, and passes over the exceptions of the rule alone,
//! which `exception` has as data.

mod again;
mod bites;
mod cells;
mod elements;
mod exception;
mod files;
mod flows;
mod formats;
pub(super) mod journey;
mod labels;
mod making;
mod on_page;
mod pools;
mod reading;
mod rows;
mod said;
mod settings;
mod starters;
mod thing;
mod told;
mod vectors;
mod walk;
