//! note-core: the shared document model, storage, and command layer.

pub mod command;
pub mod history;
pub mod index;
pub mod markdown;
pub mod model;
pub mod page_file;
pub mod storage;
pub mod text;
pub mod workspace;

pub use command::{apply, Change, Command};
pub use history::History;
pub use index::SearchHit;
pub use page_file::CoreError;
pub use workspace::Workspace;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
