//! note-gui-core: tauri-free backend logic for the GUI (GuiState + handlers).
pub mod handlers;
pub mod state;

pub use handlers::TreeNode;
pub use state::{GuiState, OpenPage};
