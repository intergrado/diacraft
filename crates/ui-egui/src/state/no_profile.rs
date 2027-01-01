//! The choices of File, Options that a window with no settings of the person's keeps itself.

/// What a profile keeps in `InterfacePrefs`, for a window that has none. Each is read through the method of `DiacraftApp` that is named with it (`host/prefs_host.rs`).
pub(crate) struct NoProfile {
    /// How near the curve of the Freeform tool stays to the way of the pointer, 0 to 1 (File, Options, Advanced, Freeform precision; `window.freeformPrecision`). A profile keeps
    /// it in `InterfacePrefs::freeform_precision`, on its 0 to 10 scale. Read through `freeform_precision`.
    pub(crate) freeform_precision: f64,
    /// How much a Freeform stroke is smoothed before its curve is fitted, 0 to 1 (File, Options, Advanced, Freeform smoothing; `window.freeformSmoothing`). A profile keeps
    /// it in `InterfacePrefs::freeform_smoothing`, on its 0 to 10 scale. Read through `freeform_smoothing`.
    pub(crate) freeform_smoothing: f64,
    /// Drawing aids (`window.drawingAids`), read through `drawing_aids`.
    pub(crate) drawing_aids: bool,
    /// Zoom with the mouse wheel (File, Options, Advanced; `window.zoomWithWheel`), read through `zoom_with_wheel`.
    pub(crate) zoom_with_wheel: bool,
    /// Show Action Tags on shapes is off (`window.showActionTags`), read through `show_action_tags`.
    pub(crate) action_tags_off: bool,
    /// Enable transitions is off (`window.transitions`), read through `transitions`.
    pub(crate) transitions_off: bool,
    /// Show Mini Toolbar on selection is off (File, Options, General; `window.miniToolbarOnSelection`), read through `mini_on_selection`.
    pub(crate) mini_selection_off: bool,
    /// The most undo steps each drawing keeps (`window.maxUndos`), read through `max_undos`.
    pub(crate) max_undos: u32,
    /// Pressing ENTER commits shape text (File, Options, Advanced; `window.enterEndsText`), read through `enter_ends_text`.
    pub(crate) enter_ends_text: bool,
    /// Run in developer mode (File, Options, Advanced; `window.developerMode`). **Dialogs read it through `developer_mode`**, and it is set through
    /// `set_developer_mode`. Not the Developer tab's box (`developer_tab`): the two are separate settings.
    pub(crate) developer_mode: bool,
    /// Show the Developer tab (File, Options, Customize Ribbon; `window.developer`), read through `developer_tab` and set through `set_developer_tab`. It is separate from
    /// Run in developer mode (`developer_mode`).
    pub(crate) developer_tab: bool,
}

impl Default for NoProfile {
    fn default() -> Self {
        let freeform_smoothing = diacraft_engine::draw::pen::DEFAULT_SMOOTHING;
        Self {
            freeform_precision: 0.5,
            freeform_smoothing,
            drawing_aids: true,
            zoom_with_wheel: false,
            action_tags_off: false,
            transitions_off: false,
            mini_selection_off: false,
            max_undos: crate::host::prefs_host::MOST_UNDOS,
            enter_ends_text: false,
            developer_mode: false,
            developer_tab: false,
        }
    }
}
