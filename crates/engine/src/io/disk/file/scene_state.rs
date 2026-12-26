//! What a drawing whose own file is an Excalidraw scene keeps beside the path. The scene holds one page of it, and no byte of the file is kept.

/// What a drawing whose own file is an Excalidraw scene keeps beside the path. The scene holds one page of it, and no byte of the file is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneState {
    /// The `ID` of the page that the Save As wrote, which every save into the file writes again: the first page when it is gone.
    pub page: u32,
    /// Whether the drawing, as it was saved, had a page that the file does not hold: it then stays unsaved, so that closing it asks.
    pub lacks_pages: bool,
}
