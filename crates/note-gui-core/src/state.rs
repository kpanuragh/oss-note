use std::path::PathBuf;
use note_core::model::Page;
use note_core::{History, Workspace};

pub struct OpenPage {
    pub rel_path: PathBuf,
    pub page: Page,
    pub history: History,
}

pub struct GuiState {
    pub ws: Option<Workspace>,
    pub open: Option<OpenPage>,
}

impl GuiState {
    pub fn new() -> Self {
        GuiState { ws: None, open: None }
    }
}

impl Default for GuiState {
    fn default() -> Self { Self::new() }
}
