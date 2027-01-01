//! The limits a picture is drawn within.

use diacraft_render::Limits;

use super::{INLINE_FRAME_TIME, MAX_REASKS, MOVING_FRAME_TIME, MOVING_TEXT_TIME};

/// The limits a picture is drawn within. The picture at rest has the renderer's defaults; one asked for again (`attempt` above 0) has twice
/// the time for each asking before it, up to [`MAX_REASKS`] of them, for the frame and for its text; one drawn on the window's own thread
/// has [`INLINE_FRAME_TIME`] and is not given more.
pub(super) fn limits_for(rough: bool, on_the_ui_thread: bool, attempt: u8) -> Limits {
    let mut limits = Limits::default();
    if rough {
        limits.frame_time = Some(MOVING_FRAME_TIME);
        limits.text_time = Some(MOVING_TEXT_TIME);
    } else if on_the_ui_thread {
        limits.frame_time = Some(INLINE_FRAME_TIME);
    } else if attempt > 0 {
        let times = 1u32.checked_shl(u32::from(attempt.min(MAX_REASKS))).unwrap_or(u32::MAX);
        limits.frame_time = limits.frame_time.map(|t| t.saturating_mul(times));
        limits.text_time = limits.text_time.map(|t| t.saturating_mul(times));
    }
    limits
}
