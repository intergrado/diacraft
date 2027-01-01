//! The shared test helpers as shipped: the hooks of the tests do nothing.

#[path = "actions.rs"]
pub mod actions;
#[path = "catalogue_shipped.rs"]
pub mod catalogue_shipped;
#[path = "catalogue_work.rs"]
pub mod catalogue_work;
#[path = "disk_write.rs"]
pub mod disk_write;
#[path = "edit_caps.rs"]
pub mod edit_caps;
#[path = "first_rows.rs"]
pub mod first_rows;
#[path = "follow.rs"]
pub mod follow;
#[path = "former_identities.rs"]
pub mod former_identities;
#[path = "odg_saves.rs"]
pub mod odg_saves;
#[path = "saves.rs"]
pub mod saves;
#[path = "scale.rs"]
pub mod scale;
#[path = "synthetic.rs"]
pub mod synthetic;
#[path = "zone.rs"]
pub mod zone;

#[path = "us_sizes.rs"]
pub(crate) mod us_sizes;
