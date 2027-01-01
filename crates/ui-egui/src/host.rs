//! What the platform gives the window: assets, files, pages, preferences, stencils, the system clipboard and bin, Scroll Lock, My Shapes and the control channel.

pub mod control;
pub mod prefs_host;
pub mod system_bin;
pub mod system_clipboard;

pub(crate) mod asset_host;
pub(crate) mod file_host;
pub(crate) mod file_thread;
pub(crate) mod input_split;
pub(crate) mod my_shapes_host;
pub(crate) mod page_host;
pub(crate) mod recovery_host;
pub(crate) mod scroll_lock;
pub(crate) mod stencil_host;
pub(crate) mod store_refusal;
pub(crate) mod typed_keys;
