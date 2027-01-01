//! The integration tests of `io::disk`.

pub(crate) mod automation_roots;
pub(crate) mod del_markers;
pub(crate) mod formats;
pub(crate) mod memfs_files;
pub(crate) mod model_guard;
pub(crate) mod open;
pub(crate) mod places_guard;
pub(crate) mod prop_empty_prompt;
pub(crate) mod rebuilt_places;
pub(crate) mod recovery_active_document;
pub(crate) mod recovery_side_documents;
pub(crate) mod resave_sweep;
pub(crate) mod save;
pub(crate) mod save_disk;
pub(crate) mod unshown_objects;
#[cfg(unix)]
pub(crate) mod vsdx_embedded_peak;
pub(crate) mod vsdx_held_parts;
pub(crate) mod vsdx_many_tasks;
pub(crate) mod vsdx_master_numbers;
pub(crate) mod vsdx_master_pictures;
pub(crate) mod vsdx_member_pins;
pub(crate) mod vsdx_memory;
pub(crate) mod vsdx_save_peak;
pub(crate) mod vsdx_words;
pub(crate) mod written;
