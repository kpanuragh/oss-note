//! note-core: the shared document model, storage, and command layer.

pub mod model;
pub mod markdown;
pub mod page_file;
pub use page_file::CoreError;
pub mod storage;
pub mod command;
pub mod history;
pub mod index;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
