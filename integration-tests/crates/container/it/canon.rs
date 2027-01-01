//! The integration tests of `canon`.

pub(crate) mod canon;
pub(crate) mod canon_align;
pub(crate) mod canon_empty;
pub(crate) mod canon_extra;
pub(crate) mod canon_free;
pub(crate) mod canon_free_random;
pub(crate) mod canon_fuzz;
pub(crate) mod canon_ignored;
/// Runs its child under `ulimit -v`, which Windows does not have.
#[cfg(unix)]
pub(crate) mod canon_memory;
pub(crate) mod canon_ns;
pub(crate) mod canon_order_parts;
pub(crate) mod canon_ordered;
pub(crate) mod canon_placed;
pub(crate) mod canon_props;
pub(crate) mod canon_scale;
pub(crate) mod canon_twin;
